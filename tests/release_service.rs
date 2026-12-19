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
