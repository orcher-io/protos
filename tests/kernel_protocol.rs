//! The kernel protocol's messages are generated and round-trip as protobuf.

use orcher_proto::kernel::v1 as kernel;
use orcher_proto::prost::Message;

/// An activation with a resolution and a result with a satisfied and a new
/// command survive encoding and decoding unchanged.
#[test]
fn an_activation_and_its_result_round_trip() {
    let activation = kernel::RunActivation {
        activation_id: b"act-1".to_vec(),
        run: Some(kernel::RunRef {
            workflow_id: "order-7".into(),
            run_id: "run-1".into(),
            workflow_type: "checkout".into(),
            task_queue: "orders".into(),
            namespace: "default".into(),
        }),
        resolutions: vec![kernel::Resolution {
            step_id: "task_0".into(),
            at: None,
            replaying: true,
            sequence: 2,
            what: Some(kernel::resolution::What::Step(kernel::StepSettled {
                outcome: Some(kernel::Outcome {
                    result: Some(kernel::outcome::Result::Value(kernel::Payload {
                        data: b"42".to_vec(),
                        metadata: Default::default(),
                    })),
                    end: kernel::End::Completed as i32,
                    attempts: 1,
                }),
            })),
        }],
        queries: vec![],
        recorded_patches: vec![],
        recorded_steps: vec![],
        continues: false,
        resumes_after: 0,
        mode: kernel::ActivationMode::Normal as i32,
        hold: false,
        release_runs: vec![],
    };
    let decoded = kernel::RunActivation::decode(activation.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, activation);

    let result = kernel::RunActivationResult {
        activation_id: b"act-1".to_vec(),
        outcome: Some(kernel::run_activation_result::Outcome::Commands(
            kernel::Commands {
                commands: vec![
                    kernel::Command {
                        seq: 0,
                        satisfied: true,
                        what: Some(kernel::command::What::RunTask(kernel::RunTask {
                            task_type: "charge".into(),
                            ..Default::default()
                        })),
                        ..Default::default()
                    },
                    kernel::Command {
                        seq: 1,
                        satisfied: false,
                        what: Some(kernel::command::What::StartTimer(kernel::StartTimer {
                            duration: Some(orcher_proto::prost_types::Duration {
                                seconds: 30,
                                nanos: 0,
                            }),
                        })),
                        ..Default::default()
                    },
                ],
            },
        )),
        queries: vec![],
        updates: vec![],
        calls_before_failure: None,
    };
    let decoded = kernel::RunActivationResult::decode(result.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, result);
}

/// A failure answer carries the calls the code made before it failed, beside
/// the failure; one that made no call says so with an empty list, which stays
/// apart from an answer that says nothing about its calls.
#[test]
fn a_failure_answer_carries_the_calls_made_before_it() {
    let failed = |calls_before_failure| kernel::RunActivationResult {
        activation_id: b"act-2".to_vec(),
        outcome: Some(kernel::run_activation_result::Outcome::WorkflowFailed(
            kernel::Failure {
                message: "out of stock".into(),
                ..Default::default()
            },
        )),
        calls_before_failure,
        ..Default::default()
    };
    let with_calls = failed(Some(kernel::Commands {
        commands: vec![kernel::Command {
            seq: 0,
            satisfied: true,
            step_id: "charge_0".into(),
            what: Some(kernel::command::What::RunTask(Default::default())),
        }],
    }));
    let made_none = failed(Some(kernel::Commands::default()));
    let unsaid = failed(None);
    for answer in [with_calls, made_none, unsaid] {
        let decoded =
            kernel::RunActivationResult::decode(answer.encode_to_vec().as_slice()).unwrap();
        assert_eq!(decoded, answer);
    }
}

/// The kernel protocol is its own package: the engine API's types stay at the
/// crate root, unshadowed.
#[test]
fn the_engine_api_is_unchanged_at_the_root() {
    let _engine_payload = orcher_proto::Payload::default();
    let _engine_retry = orcher_proto::RetryPolicy::default();
    let _kernel_retry = kernel::RetryPolicy::default();
}

/// The host protocol's messages round-trip and reuse the kernel's types.
#[test]
fn a_task_assignment_and_its_outcome_round_trip() {
    use orcher_proto::host::v1 as host;
    let assignment = host::TaskAssignment {
        token: b"task-token".to_vec(),
        task_id: "task-0".into(),
        task_type: "charge".into(),
        run: Some(kernel::RunRef {
            workflow_id: "order-7".into(),
            run_id: "run-1".into(),
            ..Default::default()
        }),
        input: vec![kernel::Payload {
            data: br#"{"amount":7}"#.to_vec(),
            metadata: Default::default(),
        }],
        attempt: 1,
        ..Default::default()
    };
    let decoded = host::TaskAssignment::decode(assignment.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, assignment);

    let outcome = host::TaskOutcome {
        token: b"task-token".to_vec(),
        result: Some(host::task_outcome::Result::Failure(kernel::Failure {
            message: "card declined".into(),
            error_type: "Declined".into(),
            non_retryable: true,
            ..Default::default()
        })),
        ..Default::default()
    };
    let decoded = host::TaskOutcome::decode(outcome.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, outcome);
}

/// A worker lists every step-id scheme it can replay, and a run carries its
/// history lineage.
#[test]
fn schemes_and_lineage_round_trip() {
    let hello = kernel::WorkerHello {
        supported_step_ids: vec![
            kernel::StepIdScheme::Kernel as i32,
            kernel::StepIdScheme::RustV0 as i32,
        ],
        ..Default::default()
    };
    let decoded = kernel::WorkerHello::decode(hello.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.supported_step_ids.len(), 2);

    let started = kernel::RunStarted {
        history_lineage: "3f2a9c1e-7b4d-4e8a-9c2f-1d6b5a4e3c21".into(),
        step_ids: kernel::StepIdScheme::Kernel as i32,
        ..Default::default()
    };
    let decoded = kernel::RunStarted::decode(started.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, started);
}

/// A command for a run under a legacy scheme carries the step id its SDK
/// made.
#[test]
fn a_legacy_command_carries_its_step_id() {
    let command = kernel::Command {
        seq: 0,
        satisfied: true,
        step_id: "charge_0".into(),
        what: Some(kernel::command::What::RunTask(kernel::RunTask {
            task_type: "charge".into(),
            ..Default::default()
        })),
    };
    let decoded = kernel::Command::decode(command.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, command);
}

/// A run's recorded patches and steps reach the SDK, and its answer to a
/// `patched` call comes back as a command that is not a step.
#[test]
fn patch_markers_round_trip() {
    let activation = kernel::RunActivation {
        recorded_patches: vec!["charge-before-validate".into()],
        recorded_steps: vec!["task-0".into(), "timer-1".into(), "order-7-child".into()],
        ..Default::default()
    };
    let decoded = kernel::RunActivation::decode(activation.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, activation);

    let answer = kernel::Command {
        seq: 2,
        satisfied: false,
        step_id: String::new(),
        what: Some(kernel::command::What::Patch(kernel::Patch {
            patch_id: "charge-before-validate".into(),
            taken: true,
        })),
    };
    let decoded = kernel::Command::decode(answer.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, answer);
}

/// The engine is asked to record a marker as a command of its own, and
/// journals it as an entry of its own.
#[test]
fn a_patch_marker_is_an_engine_command_and_a_journal_entry() {
    use orcher_proto::orcher::v1 as engine;

    let command = engine::Command {
        command_type: engine::CommandType::RecordPatch as i32,
        attributes: Some(engine::command::Attributes::RecordPatch(
            engine::RecordPatchCommandAttributes {
                patch_id: "charge-before-validate".into(),
            },
        )),
    };
    let decoded = engine::Command::decode(command.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, command);

    let entry = engine::JournalEntry {
        entry_id: 7,
        entry_type: engine::EntryType::PatchRecorded as i32,
        attributes: Some(engine::journal_entry::Attributes::PatchRecorded(
            engine::PatchRecordedEventAttributes {
                patch_id: "charge-before-validate".into(),
            },
        )),
        ..Default::default()
    };
    let decoded = engine::JournalEntry::decode(entry.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, entry);
}

/// A continuation of a live run carries its flag and the sequence it resumes
/// after, and a refusal to continue is a failure code of its own.
#[test]
fn a_continuation_round_trips() {
    let activation = kernel::RunActivation {
        continues: true,
        resumes_after: 41,
        ..Default::default()
    };
    let decoded = kernel::RunActivation::decode(activation.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, activation);
    assert_eq!(kernel::ProtocolErrorKind::RunNotHeld as i32, 4);
    let granted = kernel::Capabilities {
        max_live_runs: 1000,
        ..Default::default()
    };
    assert_eq!(
        kernel::Capabilities::decode(granted.encode_to_vec().as_slice()).unwrap(),
        granted
    );
}

/// The kernel tells an SDK that follows it which runs to hold and which to
/// drop, on the activations it sends.
#[test]
fn the_kernels_hold_and_release_round_trip() {
    let activation = kernel::RunActivation {
        hold: true,
        release_runs: vec!["run-7".into(), "run-9".into()],
        ..Default::default()
    };
    let decoded = kernel::RunActivation::decode(activation.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, activation);
    let granted = kernel::Capabilities {
        max_live_runs: 20,
        kernel_holds_live_runs: true,
        ..Default::default()
    };
    assert_eq!(
        kernel::Capabilities::decode(granted.encode_to_vec().as_slice()).unwrap(),
        granted
    );
}

/// A verify activation is marked by its mode, sent only to an SDK granted the
/// capability, and its verdict reaches the engine on its own call.
#[test]
fn a_verify_activation_and_its_verdict_round_trip() {
    use orcher_proto::orcher::v1 as engine;

    let activation = kernel::RunActivation {
        mode: kernel::ActivationMode::Verify as i32,
        ..Default::default()
    };
    let decoded = kernel::RunActivation::decode(activation.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.mode(), kernel::ActivationMode::Verify);
    let granted = kernel::Capabilities {
        verify_activations: true,
        ..Default::default()
    };
    assert_eq!(
        kernel::Capabilities::decode(granted.encode_to_vec().as_slice()).unwrap(),
        granted
    );

    let answer = engine::RecordReplayVerdictRequest {
        namespace: "default".into(),
        identity: "worker-b".into(),
        verify_token: "check-1/run-1".into(),
        workflow_id: "wf-1".into(),
        execution_id: "run-1".into(),
        verdict: Some(engine::ReplayVerdict {
            outcome: Some(engine::replay_verdict::Outcome::Diverged(
                engine::ReplayDiverged {
                    kind: "command_mismatch".into(),
                    step_id: "task-2".into(),
                    entry_id: 7,
                    description: "task_type differs".into(),
                    expected: "charge".into(),
                    actual: "validate".into(),
                },
            )),
        }),
    };
    let decoded =
        engine::RecordReplayVerdictRequest::decode(answer.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, answer);
    let poll = engine::PollWorkflowExecutionRequest {
        verify_activations: true,
        version_id: "release-b".into(),
        ..Default::default()
    };
    assert_eq!(
        engine::PollWorkflowExecutionRequest::decode(poll.encode_to_vec().as_slice()).unwrap(),
        poll
    );
}

/// A task's rate limit travels with its schedule and its assignment, and its
/// outcome reports what it used and a provider's refusal.
#[test]
fn a_tasks_rate_limit_round_trips() {
    use orcher_proto::host::v1 as host;
    let limit = kernel::RateLimit {
        key: "openai/gpt-4o".into(),
        cost: 1200,
    };
    let run = kernel::RunTask {
        task_type: "call_model".into(),
        rate_limit: Some(limit.clone()),
        ..Default::default()
    };
    assert_eq!(
        kernel::RunTask::decode(run.encode_to_vec().as_slice()).unwrap(),
        run
    );
    let assignment = host::TaskAssignment {
        token: b"t".to_vec(),
        rate_limit: Some(limit),
        ..Default::default()
    };
    assert_eq!(
        host::TaskAssignment::decode(assignment.encode_to_vec().as_slice()).unwrap(),
        assignment
    );
    let refused = host::TaskOutcome {
        token: b"t".to_vec(),
        result: Some(host::task_outcome::Result::Failure(kernel::Failure {
            message: "429 Too Many Requests".into(),
            error_type: "RateLimited".into(),
            ..Default::default()
        })),
        rate_limit_used_cost: 0,
        rate_limited_for: Some(orcher_proto::prost_types::Duration {
            seconds: 20,
            nanos: 0,
        }),
        usage: None,
    };
    assert_eq!(
        host::TaskOutcome::decode(refused.encode_to_vec().as_slice()).unwrap(),
        refused
    );
}
