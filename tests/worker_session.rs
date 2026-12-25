//! The worker session: one stream per worker process, over which the engine
//! pushes work against the credits the worker grants, and the worker reports
//! outcomes with the same messages the polling calls take.

use orcher_proto::orcher::v1 as api;
use orcher_proto::prost::Message;

fn roundtrip<M: Message + Default + PartialEq + std::fmt::Debug>(message: &M) {
    assert_eq!(
        &M::decode(message.encode_to_vec().as_slice()).unwrap(),
        message
    );
}

/// A session opens with a hello that carries what polls and registration
/// carry today, then grants credits per kind of work and queue.
#[test]
fn hello_then_credits() {
    let hello = api::WorkerMessage {
        request_id: 0,
        message: Some(api::worker_message::Message::Hello(api::SessionHello {
            session_version: 1,
            namespace: "default".into(),
            identity: "worker-1@host".into(),
            worker_instance_id: "instance-1".into(),
            version_id: "release-7".into(),
            capabilities: Some(api::WorkerCapabilities {
                workflow_types: vec!["Order".into()],
                task_types: vec!["charge".into()],
                max_concurrent_workflows: 100,
                max_concurrent_tasks: 50,
                protocol_version: 2,
            }),
            history_cached: true,
            renews_claims: true,
            resume_session_id: "session-0".into(),
            ..Default::default()
        })),
    };
    roundtrip(&hello);

    let credits = api::WorkerMessage {
        request_id: 0,
        message: Some(api::worker_message::Message::Credits(api::GrantCredits {
            credits: vec![
                api::Credit {
                    kind: api::WorkKind::WorkflowActivation.into(),
                    task_queue: "orders".into(),
                    grant: 10,
                    held_runs_only: true,
                    or_journal_up_to: 50,
                    ..Default::default()
                },
                api::Credit {
                    kind: api::WorkKind::Task.into(),
                    task_queue: "orders".into(),
                    grant: 5,
                    withdraw: 2,
                    ..Default::default()
                },
                api::Credit {
                    kind: api::WorkKind::ActorOperation.into(),
                    grant: 8,
                    ..Default::default()
                },
            ],
        })),
    };
    roundtrip(&credits);
}

/// Work is pushed as the poll responses carry it today, and outcomes travel
/// as the polling calls' requests, answered by request id.
#[test]
fn work_and_outcomes_reuse_the_polling_messages() {
    let task = api::EngineMessage {
        message: Some(api::engine_message::Message::Task(
            api::PollTaskExecutionResponse {
                task_token: b"token".to_vec(),
                ..Default::default()
            },
        )),
    };
    roundtrip(&task);

    let complete = api::WorkerMessage {
        request_id: 7,
        message: Some(api::worker_message::Message::CompleteTask(
            api::CompleteTaskExecutionRequest {
                task_token: b"token".to_vec(),
                result: b"{}".to_vec(),
                ..Default::default()
            },
        )),
    };
    roundtrip(&complete);

    let reply = api::EngineMessage {
        message: Some(api::engine_message::Message::Reply(api::SessionReply {
            request_id: 7,
            error: None,
            answer: Some(api::session_reply::Answer::CompleteTask(
                api::CompleteTaskExecutionResponse::default(),
            )),
        })),
    };
    roundtrip(&reply);

    let refused = api::SessionReply {
        request_id: 8,
        error: Some(api::SessionError {
            code: 9,
            message: "task attempt is no longer current".into(),
        }),
        answer: None,
    };
    roundtrip(&refused);
}

/// Live runs and actor instances are reported as changes, and the engine
/// tells the worker when it routes them elsewhere.
#[test]
fn held_work_and_evictions() {
    let held = api::HeldWork {
        runs_held: vec!["run-1".into()],
        runs_dropped: vec!["run-0".into()],
        instances_held: vec![api::ActorInstanceRef {
            actor_name: "Cart".into(),
            key: "user-1".into(),
        }],
        replace: true,
        ..Default::default()
    };
    roundtrip(&held);

    let evict = api::EngineMessage {
        message: Some(api::engine_message::Message::Evict(api::Evict {
            runs: vec!["run-1".into()],
            instances: vec![],
        })),
    };
    roundtrip(&evict);
}

/// Cancels, wakes, drains and pings arrive at once on the stream.
#[test]
fn engine_signals() {
    for message in [
        api::engine_message::Message::Cancel(api::CancelRequested {
            target: Some(api::cancel_requested::Target::TaskToken(b"token".to_vec())),
            reason: "user asked".into(),
        }),
        api::engine_message::Message::Wake(api::Wake {
            kind: api::WorkKind::Task.into(),
            task_queue: "orders".into(),
        }),
        api::engine_message::Message::Drain(api::DrainRequested {
            deadline: Some(orcher_proto::prost_types::Duration {
                seconds: 30,
                nanos: 0,
            }),
            reason: "engine shutdown".into(),
        }),
        api::engine_message::Message::Pong(api::Pong { nonce: 3 }),
    ] {
        roundtrip(&api::EngineMessage {
            message: Some(message),
        });
    }
}

/// The service is generated for both sides, and an engine that predates it
/// answers UNIMPLEMENTED, which is what tells sdk-core to poll instead.
#[test]
fn service_is_generated() {
    fn _client(
        client: &mut api::worker_session_client::WorkerSessionClient<
            orcher_proto::tonic::transport::Channel,
        >,
    ) {
        let _ = client;
    }
    fn _server<S: api::worker_session_server::WorkerSession>() {}
}

/// A resumed session names the tasks the worker still holds, so one lost on
/// the way is offered again; a completion names the process its eager tasks
/// start under, so they are retried as soon as it dies.
#[test]
fn held_tasks_and_a_completions_worker_instance_round_trip() {
    roundtrip(&api::HeldWork {
        tasks_held: Some(api::HeldTasks {
            task_tokens: vec![b"task-1".to_vec(), b"task-2".to_vec()],
        }),
        replace: true,
        ..Default::default()
    });
    // A worker that lists no task says so, apart from one that says nothing.
    roundtrip(&api::HeldWork {
        tasks_held: Some(api::HeldTasks::default()),
        replace: true,
        ..Default::default()
    });
    assert!(api::HeldWork::default().tasks_held.is_none());
    // And the activations it holds, apart from a run it keeps cached.
    roundtrip(&api::HeldWork {
        activations_held: Some(api::HeldActivations {
            execution_ids: vec!["run-1".into()],
        }),
        replace: true,
        ..Default::default()
    });
    roundtrip(&api::HeldWork {
        activations_held: Some(api::HeldActivations::default()),
        replace: true,
        ..Default::default()
    });
    assert!(api::HeldWork::default().activations_held.is_none());
    let completion = api::CompleteWorkflowExecutionRequest {
        workflow_id: "w".into(),
        execution_id: "e".into(),
        worker_instance_id: "instance-7".into(),
        ..Default::default()
    };
    roundtrip(&completion);
    assert_eq!(
        api::CompleteWorkflowExecutionRequest::decode(completion.encode_to_vec().as_slice())
            .unwrap()
            .worker_instance_id,
        "instance-7"
    );
}
