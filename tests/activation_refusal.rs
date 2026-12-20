//! A worker's refusal of an activation travels on the release, and what the
//! engine records of it on the run's status and description.

use orcher_proto::orcher::v1 as api;
use orcher_proto::prost::Message;

fn divergence() -> api::ReplayDiverged {
    api::ReplayDiverged {
        kind: "task type".into(),
        step_id: "task-0".into(),
        entry_id: 4,
        description: "the code schedules `validate` where the history has `charge`".into(),
        expected: "charge".into(),
        actual: "validate".into(),
    }
}

/// A release that says why the worker refused round-trips, and one from an
/// older worker, which sends no reason, decodes with none.
#[test]
fn a_release_carries_what_the_code_disagrees_with() {
    let release = api::ReleaseWorkflowExecutionRequest {
        workflow_id: "wf".into(),
        execution_id: "exec_1".into(),
        namespace: "default".into(),
        identity: "worker-1".into(),
        refused: Some(divergence()),
        version_id: "v3".into(),
        ..Default::default()
    };
    let decoded =
        api::ReleaseWorkflowExecutionRequest::decode(release.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, release);

    let older = api::ReleaseWorkflowExecutionRequest {
        refused: None,
        version_id: String::new(),
        ..release
    };
    let decoded =
        api::ReleaseWorkflowExecutionRequest::decode(older.encode_to_vec().as_slice()).unwrap();
    assert!(decoded.refused.is_none());
}

/// The refusal the engine records reads back the same on a run's status and
/// on its description.
#[test]
fn a_run_shows_its_refusal() {
    let refusal = api::ActivationRefusal {
        divergence: Some(divergence()),
        attempts: 3,
        first_refused_at: Some(orcher_proto::prost_types::Timestamp {
            seconds: 1_766_000_000,
            nanos: 0,
        }),
        last_refused_at: Some(orcher_proto::prost_types::Timestamp {
            seconds: 1_766_000_090,
            nanos: 0,
        }),
        worker_identity: "worker-1".into(),
        version_id: "v3".into(),
    };
    let status = api::GetWorkflowStatusResponse {
        status: api::WorkflowStatus::Running as i32,
        refusal: Some(refusal.clone()),
        ..Default::default()
    };
    let decoded =
        api::GetWorkflowStatusResponse::decode(status.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.refusal.as_ref(), Some(&refusal));

    let info = api::WorkflowExecutionInfo {
        execution_id: "exec_1".into(),
        refusal: Some(refusal.clone()),
        ..Default::default()
    };
    let decoded = api::WorkflowExecutionInfo::decode(info.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.refusal, Some(refusal));
}
