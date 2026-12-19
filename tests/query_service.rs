//! The query service's replay activation round-trips as protobuf, and carries
//! a poll's activation unchanged.

use orcher_proto::orcher::v1 as api;
use orcher_proto::prost::Message;

/// An activation fetched for replay decodes to the same poll response a worker
/// would take, so the kernel's replay tools read it as a recorded activation.
#[test]
fn a_replay_activation_carries_a_poll_response() {
    let activation = api::PollWorkflowExecutionResponse {
        workflow_id: "5b1c0f3e".into(),
        execution_id: "exec_1".into(),
        workflow_type: "checkout".into(),
        task_queue: "orders".into(),
        attempt: 1,
        journal: vec![api::JournalEntry {
            entry_id: 1,
            ..Default::default()
        }],
        step_ids: api::StepIdScheme::Kernel as i32,
        history_lineage: "lin_1".into(),
        client_workflow_id: "order-7".into(),
        ..Default::default()
    };
    let response = api::GetReplayActivationResponse {
        activation: Some(activation.clone()),
    };

    let decoded =
        api::GetReplayActivationResponse::decode(response.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, response);

    let bytes = decoded.activation.unwrap().encode_to_vec();
    assert_eq!(
        api::PollWorkflowExecutionResponse::decode(bytes.as_slice()).unwrap(),
        activation
    );
}

/// The request names a run the way the journal query does.
#[test]
fn a_replay_activation_request_round_trips() {
    let request = api::GetReplayActivationRequest {
        namespace: "default".into(),
        workflow_id: "order-7".into(),
        execution_id: String::new(),
    };
    assert_eq!(
        api::GetReplayActivationRequest::decode(request.encode_to_vec().as_slice()).unwrap(),
        request
    );
}
