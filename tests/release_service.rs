//! The release service's messages: a check's report round-trips, and a run
//! not judged yet reads as such.

use orcher_proto::orcher::v1::{
    release_service_client::ReleaseServiceClient, DivergenceGroup, GetReleaseCheckResponse,
    ReleaseCheck, ReleaseCheckCounts, ReleaseCheckRun, ReleaseRunVerdict, ReplayDiverged,
};
use prost::Message;

#[test]
fn a_run_not_judged_yet_has_no_verdict() {
    let run = ReleaseCheckRun::default();
    assert_eq!(run.verdict(), ReleaseRunVerdict::Unspecified);
}

#[test]
fn a_check_report_round_trips() {
    let response = GetReleaseCheckResponse {
        check: Some(ReleaseCheck {
            check_id: "c".into(),
            version_id: "release-2".into(),
            complete: true,
            counts: Some(ReleaseCheckCounts {
                diverged: 1,
                ..Default::default()
            }),
            divergences: vec![DivergenceGroup {
                workflow_type: "order".into(),
                divergence: Some(ReplayDiverged {
                    kind: "task type".into(),
                    step_id: "3".into(),
                    ..Default::default()
                }),
                runs: 1,
                example_execution_ids: vec!["e".into()],
            }],
            runs: vec![ReleaseCheckRun {
                execution_id: "e".into(),
                verdict: ReleaseRunVerdict::Diverged as i32,
                ..Default::default()
            }],
            ..Default::default()
        }),
    };
    let decoded = GetReleaseCheckResponse::decode(response.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, response);
    let check = decoded.check.unwrap();
    assert!(!check.safe);
    assert_eq!(check.runs[0].verdict(), ReleaseRunVerdict::Diverged);
}

#[allow(dead_code)]
fn the_service_has_a_client(
    channel: tonic::transport::Channel,
) -> ReleaseServiceClient<tonic::transport::Channel> {
    ReleaseServiceClient::new(channel)
}

#[test]
fn a_queue_with_no_policy_set_reads_as_unspecified_and_types_override_it() {
    use orcher_proto::orcher::v1::{GetMovePolicyResponse, MovePolicy, SetMovePolicyRequest};
    assert_eq!(
        GetMovePolicyResponse::default().policy(),
        MovePolicy::Unspecified
    );

    let mut response = GetMovePolicyResponse {
        policy: MovePolicy::Checked as i32,
        ..Default::default()
    };
    response
        .workflow_types
        .insert("payroll".into(), MovePolicy::Pinned as i32);
    let decoded = GetMovePolicyResponse::decode(response.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.policy(), MovePolicy::Checked);
    assert_eq!(decoded.workflow_types["payroll"], MovePolicy::Pinned as i32);

    let set = SetMovePolicyRequest {
        task_queue: "orders".into(),
        workflow_type: "payroll".into(),
        policy: MovePolicy::Manual as i32,
        ..Default::default()
    };
    assert_eq!(
        SetMovePolicyRequest::decode(set.encode_to_vec().as_slice())
            .unwrap()
            .policy(),
        MovePolicy::Manual
    );
}

#[test]
fn a_poll_from_before_candidates_asks_for_none_and_an_ordinary_activation_names_no_release() {
    use orcher_proto::orcher::v1::{PollWorkflowExecutionRequest, PollWorkflowExecutionResponse};
    assert!(!PollWorkflowExecutionRequest::default().candidate_activations);
    assert!(PollWorkflowExecutionResponse::default()
        .candidate_from
        .is_empty());

    let response = PollWorkflowExecutionResponse {
        candidate_from: "release-1".into(),
        ..Default::default()
    };
    let decoded =
        PollWorkflowExecutionResponse::decode(response.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.candidate_from, "release-1");
}
