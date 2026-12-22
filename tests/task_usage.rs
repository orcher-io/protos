//! Task usage: what a task attempt reports it used (tokens, why the model
//! stopped, cost), on completion or failure, through the host protocol too,
//! and kept on the task's completed or failed event.

use orcher_proto::host::v1 as host;
use orcher_proto::orcher::v1 as api;
use orcher_proto::prost::Message;

fn usage() -> api::TaskUsage {
    api::TaskUsage {
        input_tokens: 1200,
        output_tokens: 340,
        finish_reason: "stop".into(),
        cost_micros: 4_150,
        currency: "EUR".into(),
        ..Default::default()
    }
}

/// A completion and a failure each carry what the attempt used.
#[test]
fn completion_and_failure_carry_usage() {
    let complete = api::CompleteTaskExecutionRequest {
        task_token: b"token".to_vec(),
        result: b"{}".to_vec(),
        usage: Some(usage()),
        ..Default::default()
    };
    assert_eq!(
        api::CompleteTaskExecutionRequest::decode(complete.encode_to_vec().as_slice()).unwrap(),
        complete
    );

    let fail = api::FailTaskExecutionRequest {
        task_token: b"token".to_vec(),
        usage: Some(api::TaskUsage {
            input_tokens: 1200,
            ..Default::default()
        }),
        ..Default::default()
    };
    assert_eq!(
        api::FailTaskExecutionRequest::decode(fail.encode_to_vec().as_slice()).unwrap(),
        fail
    );
}

/// The task's events keep it.
#[test]
fn task_events_keep_usage() {
    let completed = api::TaskCompletedEventAttributes {
        scheduled_event_id: 5,
        usage: Some(usage()),
        ..Default::default()
    };
    assert_eq!(
        api::TaskCompletedEventAttributes::decode(completed.encode_to_vec().as_slice()).unwrap(),
        completed
    );
    let failed = api::TaskFailedEventAttributes {
        scheduled_event_id: 5,
        usage: Some(usage()),
        ..Default::default()
    };
    assert_eq!(
        api::TaskFailedEventAttributes::decode(failed.encode_to_vec().as_slice()).unwrap(),
        failed
    );
}

/// A language SDK hands usage to its worker host with the outcome.
#[test]
fn a_host_outcome_carries_usage() {
    let outcome = host::TaskOutcome {
        token: b"t".to_vec(),
        usage: Some(host::TaskUsage {
            input_tokens: 10,
            output_tokens: 2,
            finish_reason: "length".into(),
            cost_micros: 7,
            currency: "USD".into(),
            ..Default::default()
        }),
        ..Default::default()
    };
    assert_eq!(
        host::TaskOutcome::decode(outcome.encode_to_vec().as_slice()).unwrap(),
        outcome
    );
}

/// A cost reported before currencies, in millionths of a US dollar, still
/// decodes: field 4 is kept, deprecated, beside cost_micros and currency.
#[test]
#[allow(deprecated)]
fn a_cost_in_micro_usd_still_decodes() {
    let old = api::TaskUsage {
        cost_micro_usd: 9,
        ..Default::default()
    };
    let decoded = api::TaskUsage::decode(old.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.cost_micro_usd, 9);
    assert_eq!(decoded.cost_micros, 0);
    assert!(decoded.currency.is_empty());
}
