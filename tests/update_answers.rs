//! Update answers: a refused update is told apart from a failed one, and the
//! error's type travels from the worker to the caller.

use orcher_proto::orcher::v1 as api;
use orcher_proto::prost::Message;

/// A worker's refusal keeps its error type, and the caller's answer says it
/// was refused; an older answer decodes as neither.
#[test]
fn a_refused_update_is_told_apart_and_keeps_its_error_type() {
    let answer = api::UpdateResult {
        update_id: "u-1".into(),
        result_type: api::UpdateResultType::Rejected as i32,
        result: Some(api::update_result::Result::ErrorMessage(
            "amount must be positive".into(),
        )),
        error_type: "ValidationError".into(),
    };
    let decoded = api::UpdateResult::decode(answer.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.error_type, "ValidationError");

    let response = api::UpdateWorkflowResponse {
        update_id: "u-1".into(),
        outcome: Some(api::update_workflow_response::Outcome::Failure(
            api::Failure {
                message: "amount must be positive".into(),
                failure_type: decoded.error_type,
                ..Default::default()
            },
        )),
        rejected: true,
    };
    let decoded = api::UpdateWorkflowResponse::decode(response.encode_to_vec().as_slice()).unwrap();
    assert!(decoded.rejected);
    assert!(!api::UpdateWorkflowResponse::default().rejected);
    assert!(api::UpdateResult::default().error_type.is_empty());
}
