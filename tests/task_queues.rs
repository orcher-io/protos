//! A client asks who serves a task queue before warning that nothing does.

use orcher_proto::orcher::v1 as api;
use orcher_proto::prost::Message;

/// A description with its pollers, last-poll times and backlog survives
/// encoding and decoding unchanged.
#[test]
fn a_task_queue_description_round_trips() {
    let request = api::DescribeTaskQueueRequest {
        namespace: "payments".into(),
        task_queue: "orders".into(),
        include_backlog: true,
    };
    let decoded =
        api::DescribeTaskQueueRequest::decode(request.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, request);

    let seen = orcher_proto::prost_types::Timestamp {
        seconds: 1_767_225_600,
        nanos: 0,
    };
    let response = api::DescribeTaskQueueResponse {
        pollers: vec![api::TaskQueuePoller {
            kind: api::TaskQueuePollerKind::Workflow as i32,
            worker_instance_id: "host-1/4242".into(),
            identity: "orders-worker".into(),
            last_seen: Some(seen),
        }],
        pollers_seen_within: Some(orcher_proto::prost_types::Duration {
            seconds: 60,
            nanos: 0,
        }),
        workflow_last_polled_at: Some(seen),
        task_last_polled_at: None,
        scaled_on_demand: false,
        backlog: Some(api::TaskQueueBacklog {
            workflow_activations: 3,
            tasks: 0,
            capped: false,
            oldest_ready_at: Some(seen),
        }),
    };
    let decoded =
        api::DescribeTaskQueueResponse::decode(response.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, response);
}

/// An answer from an engine that saw no poller decodes as empty, with no
/// last-poll time and no backlog, and never as scaled on demand.
#[test]
fn an_unpolled_queue_reads_as_empty() {
    let decoded = api::DescribeTaskQueueResponse::decode(&[][..]).unwrap();
    assert!(decoded.pollers.is_empty());
    assert!(decoded.workflow_last_polled_at.is_none());
    assert!(decoded.task_last_polled_at.is_none());
    assert!(decoded.backlog.is_none());
    assert!(!decoded.scaled_on_demand);
}
