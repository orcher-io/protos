//! Actor service requests: a service that shuts down ends its handler
//! registration, polls name their registration, and every request names its
//! namespace.

use orcher_proto::orcher::v1 as api;
use orcher_proto::prost::Message;

/// A poll names its registration, and a deregistration names the one it ends.
#[test]
fn polls_and_deregistrations_name_a_registration() {
    let poll = api::PollActorOperationRequest {
        service_id: "billing".into(),
        max_operations: 4,
        timeout_ms: 30_000,
        registration_id: "reg-1".into(),
        namespace: "staging".into(),
    };
    assert_eq!(
        api::PollActorOperationRequest::decode(poll.encode_to_vec().as_slice()).unwrap(),
        poll
    );

    let deregister = api::DeregisterHandlersRequest {
        service_id: "billing".into(),
        registration_id: "reg-1".into(),
        namespace: "staging".into(),
    };
    assert_eq!(
        api::DeregisterHandlersRequest::decode(deregister.encode_to_vec().as_slice()).unwrap(),
        deregister
    );
    let ended = api::DeregisterHandlersResponse { ended: true };
    assert!(
        api::DeregisterHandlersResponse::decode(ended.encode_to_vec().as_slice())
            .unwrap()
            .ended
    );
}

/// A poll from a service that predates registration ids names none.
#[test]
fn an_older_poll_names_no_registration() {
    let older = api::PollActorOperationRequest {
        service_id: "billing".into(),
        max_operations: 1,
        timeout_ms: 1_000,
        ..Default::default()
    };
    let decoded = api::PollActorOperationRequest::decode(older.encode_to_vec().as_slice()).unwrap();
    assert!(decoded.registration_id.is_empty());
}

/// Every actor request names the namespace its instance or worker is in; an
/// older one names none, which means "default".
#[test]
fn actor_requests_name_a_namespace() {
    let invoke = api::InvokeOperationRequest {
        actor_name: "Ledger".into(),
        key: "account-1".into(),
        operation: "post".into(),
        namespace: "staging".into(),
        ..Default::default()
    };
    assert_eq!(
        api::InvokeOperationRequest::decode(invoke.encode_to_vec().as_slice()).unwrap(),
        invoke
    );
    let register = api::RegisterHandlersRequest {
        service_id: "billing".into(),
        namespace: "staging".into(),
        ..Default::default()
    };
    assert_eq!(
        api::RegisterHandlersRequest::decode(register.encode_to_vec().as_slice())
            .unwrap()
            .namespace,
        "staging"
    );
    let older = api::GetStateRequest {
        actor_name: "Ledger".into(),
        key: "account-1".into(),
        state_key: "balance".into(),
        ..Default::default()
    };
    assert!(
        api::GetStateRequest::decode(older.encode_to_vec().as_slice())
            .unwrap()
            .namespace
            .is_empty()
    );
}

#[test]
fn a_registration_can_name_its_heartbeat_interval() {
    let register = api::RegisterHandlersRequest {
        service_id: "worker".to_string(),
        heartbeat_interval: Some(prost_types::Duration {
            seconds: 30,
            nanos: 0,
        }),
        ..Default::default()
    };
    let decoded =
        api::RegisterHandlersRequest::decode(register.encode_to_vec().as_slice()).expect("decode");
    assert_eq!(decoded.heartbeat_interval.map(|d| d.seconds), Some(30));
    // An older worker names none: the engine assumes the 10 s default.
    let older = api::RegisterHandlersRequest {
        service_id: "worker".to_string(),
        ..Default::default()
    };
    assert_eq!(
        api::RegisterHandlersRequest::decode(older.encode_to_vec().as_slice())
            .expect("decode")
            .heartbeat_interval,
        None
    );
}

/// A registration's answer, and a session's, carry the warnings the engine
/// accepted it with; an older engine's answer decodes with none.
#[test]
fn a_registration_answer_carries_its_warnings() {
    let warning = api::RegistrationWarning {
        code: "ACTOR_NAME_SHARED".into(),
        message: "another live service serves \"account\" with none of the same operations".into(),
        actor_name: "account".into(),
        other_service_id: "ledger".into(),
    };
    let answer = api::RegisterHandlersResponse {
        success: true,
        registration_id: "reg-1".into(),
        handlers_registered: 2,
        warnings: vec![warning.clone()],
        ..Default::default()
    };
    assert_eq!(
        api::RegisterHandlersResponse::decode(answer.encode_to_vec().as_slice()).unwrap(),
        answer
    );
    let accepted = api::SessionAccepted {
        session_id: "s-1".into(),
        actor_warnings: vec![warning],
        ..Default::default()
    };
    assert_eq!(
        api::SessionAccepted::decode(accepted.encode_to_vec().as_slice()).unwrap(),
        accepted
    );

    let older = api::RegisterHandlersResponse {
        success: true,
        registration_id: "reg-1".into(),
        ..Default::default()
    };
    assert!(
        api::RegisterHandlersResponse::decode(older.encode_to_vec().as_slice())
            .unwrap()
            .warnings
            .is_empty()
    );
}

/// A failed operation's error type survives from the worker's completion to
/// the caller's answer, and an older message decodes with none.
#[test]
fn a_failed_operation_carries_its_error_type() {
    let completion = api::CompleteActorOperationRequest {
        operation_id: "op-1".into(),
        status: api::ExecutionStatus::Error as i32,
        error_message: "not enough funds".into(),
        error_code: "INSUFFICIENT".into(),
        error_type: "InsufficientFunds".into(),
        ..Default::default()
    };
    let decoded =
        api::CompleteActorOperationRequest::decode(completion.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.error_type, "InsufficientFunds");

    let answer = api::InvokeOperationResponse {
        status: api::ExecutionStatus::Error as i32,
        error_message: decoded.error_message,
        error_code: decoded.error_code,
        error_type: decoded.error_type,
        ..Default::default()
    };
    let decoded = api::InvokeOperationResponse::decode(answer.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.error_type, "InsufficientFunds");
    assert!(api::InvokeOperationResponse::default()
        .error_type
        .is_empty());
}
