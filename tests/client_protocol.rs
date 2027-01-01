//! The client protocol's messages are generated and round-trip as protobuf.

use orcher_proto::client::v1 as client;
use orcher_proto::prost::Message;

/// A start, with its options, and its answer survive encoding and decoding
/// unchanged; so does a failed call's answer.
#[test]
fn a_call_and_its_answers_round_trip() {
    let call = client::ClientCall {
        call: Some(client::client_call::Call::StartWorkflow(
            client::StartWorkflow {
                workflow_id: "order-7".into(),
                workflow_type: "checkout".into(),
                task_queue: "orders".into(),
                input: br#"{"n":1}"#.to_vec(),
                retry_policy: Some(client::RetryPolicy {
                    max_attempts: 3,
                    ..Default::default()
                }),
                id_reuse_policy: client::IdReusePolicy::RejectDuplicate as i32,
                ..Default::default()
            },
        )),
        namespace: "payments".into(),
        timeout: Some(orcher_proto::prost_types::Duration {
            seconds: 5,
            nanos: 0,
        }),
    };
    assert_eq!(
        client::ClientCall::decode(call.encode_to_vec().as_slice()).unwrap(),
        call
    );

    for answer in [
        client::ClientAnswer {
            answer: Some(client::client_answer::Answer::Started(client::Started {
                workflow: Some(client::WorkflowRef {
                    workflow_id: "order-7".into(),
                    run_id: "run-1".into(),
                }),
            })),
        },
        client::ClientAnswer {
            answer: Some(client::client_answer::Answer::Error(client::ClientError {
                code: client::ErrorCode::WorkflowAlreadyExists as i32,
                message: "in use".into(),
                retryable: false,
                run_id: "run-1".into(),
                status: client::WorkflowStatus::Unspecified as i32,
                error_type: String::new(),
            })),
        },
    ] {
        assert_eq!(
            client::ClientAnswer::decode(answer.encode_to_vec().as_slice()).unwrap(),
            answer
        );
    }
}

/// A reset, a pending and an unknown status each have their own name and
/// number, kept apart from UNSPECIFIED.
#[test]
fn a_reset_pending_or_unknown_status_is_named() {
    for (status, name) in [
        (client::WorkflowStatus::Reset, "WORKFLOW_STATUS_RESET"),
        (client::WorkflowStatus::Pending, "WORKFLOW_STATUS_PENDING"),
        (client::WorkflowStatus::Unknown, "WORKFLOW_STATUS_UNKNOWN"),
    ] {
        assert_eq!(status.as_str_name(), name);
        assert_eq!(client::WorkflowStatus::try_from(status as i32), Ok(status));
        assert_ne!(status, client::WorkflowStatus::Unspecified);
    }
}

/// A namespace update merges settings by key: set_data adds or changes
/// them, remove_data removes them.
#[test]
fn namespace_settings_merge_by_key() {
    use orcher_proto::orcher::v1 as api;

    let update = api::UpdateNamespaceRequest {
        name: "orders".into(),
        set_data: [("rate_limit.openai/gpt-4o.max_in_flight".into(), "3".into())].into(),
        remove_data: vec!["rate_limit.openai/gpt-4o.tokens_per_minute".into()],
        ..Default::default()
    };
    let decoded = api::UpdateNamespaceRequest::decode(update.encode_to_vec().as_slice()).unwrap();
    assert!(decoded.data.is_empty());
    assert_eq!(
        decoded
            .set_data
            .get("rate_limit.openai/gpt-4o.max_in_flight")
            .map(String::as_str),
        Some("3")
    );
    assert_eq!(
        decoded.remove_data,
        ["rate_limit.openai/gpt-4o.tokens_per_minute"]
    );
}

/// A namespace's own retention period is an optional field, so an unset
/// period (follow the engine's) differs from one set to a number.
#[test]
fn namespace_retention_days_is_optional() {
    use orcher_proto::orcher::v1 as api;

    let unset = api::CreateNamespaceRequest {
        name: "orders".into(),
        retention_period_days: 7,
        ..Default::default()
    };
    let decoded = api::CreateNamespaceRequest::decode(unset.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.retention_days, None);
    assert_eq!(decoded.retention_period_days, 7);

    let reset = api::UpdateNamespaceRequest {
        name: "orders".into(),
        retention_days: Some(0),
        ..Default::default()
    };
    let decoded = api::UpdateNamespaceRequest::decode(reset.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.retention_days, Some(0));

    let info = api::NamespaceInfo {
        name: "orders".into(),
        retention_days: Some(30),
        ..Default::default()
    };
    let decoded = api::NamespaceInfo::decode(info.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.retention_days, Some(30));

    let call = client::CreateNamespace {
        name: "orders".into(),
        retention_days: Some(14),
        ..Default::default()
    };
    let decoded = client::CreateNamespace::decode(call.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.retention_days, Some(14));
}

/// An update's own id survives encoding, and an update that names none
/// decodes with an empty id, for sdk-core to choose one.
#[test]
fn an_update_carries_its_id() {
    let update = client::Update {
        update_name: "add_item".into(),
        update_id: "order-7-add-1".into(),
        ..Default::default()
    };
    let decoded = client::Update::decode(update.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.update_id, "order-7-add-1");
    let unnamed = client::Update {
        update_name: "add_item".into(),
        ..Default::default()
    };
    let decoded = client::Update::decode(unnamed.encode_to_vec().as_slice()).unwrap();
    assert!(decoded.update_id.is_empty());
}

/// A refused or failed update and a failed actor operation each have their own code,
/// and carry the type of error the application raised.
#[test]
fn a_refused_update_or_failed_actor_operation_is_named() {
    for (code, name, number) in [
        (
            client::ErrorCode::UpdateRejected,
            "ERROR_CODE_UPDATE_REJECTED",
            23,
        ),
        (
            client::ErrorCode::UpdateFailed,
            "ERROR_CODE_UPDATE_FAILED",
            24,
        ),
        (
            client::ErrorCode::ActorOperationFailed,
            "ERROR_CODE_ACTOR_OPERATION_FAILED",
            25,
        ),
    ] {
        assert_eq!(code.as_str_name(), name);
        assert_eq!(code as i32, number);
        let error = client::ClientError {
            code: code as i32,
            error_type: "OutOfStock".into(),
            ..Default::default()
        };
        let decoded = client::ClientError::decode(error.encode_to_vec().as_slice()).unwrap();
        assert_eq!(decoded.error_type, "OutOfStock");
    }
}
