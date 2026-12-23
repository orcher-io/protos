//! A service that shuts down ends its handler registration, and its polls
//! name the registration they are made under.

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
    };
    assert_eq!(
        api::PollActorOperationRequest::decode(poll.encode_to_vec().as_slice()).unwrap(),
        poll
    );

    let deregister = api::DeregisterHandlersRequest {
        service_id: "billing".into(),
        registration_id: "reg-1".into(),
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
