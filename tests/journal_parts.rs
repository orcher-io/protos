//! An activation whose journal is too large for one message carries its first
//! part, and the worker reads the rest with ReadActivationJournal.

use orcher_proto::orcher::v1 as api;
use orcher_proto::prost::Message;

fn entry(entry_id: i64) -> api::JournalEntry {
    api::JournalEntry {
        entry_id,
        ..Default::default()
    }
}

/// The poll and the session say the worker reads parts; an activation says
/// where its journal ends; a part answers entries up to there.
#[test]
fn journal_parts_round_trip() {
    let poll = api::PollWorkflowExecutionRequest {
        task_queue: "orders".into(),
        reads_journal_parts: true,
        ..Default::default()
    };
    let decoded =
        api::PollWorkflowExecutionRequest::decode(poll.encode_to_vec().as_slice()).unwrap();
    assert!(decoded.reads_journal_parts);

    let hello = api::SessionHello {
        worker_instance_id: "w-1".into(),
        reads_journal_parts: true,
        ..Default::default()
    };
    assert!(
        api::SessionHello::decode(hello.encode_to_vec().as_slice())
            .unwrap()
            .reads_journal_parts
    );

    let activation = api::PollWorkflowExecutionResponse {
        execution_id: "run-1".into(),
        journal: vec![entry(1), entry(2)],
        journal_end_entry_id: 5,
        ..Default::default()
    };
    let decoded =
        api::PollWorkflowExecutionResponse::decode(activation.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.journal_end_entry_id, 5);

    let read = api::ReadActivationJournalRequest {
        execution_id: "run-1".into(),
        stream_entry_id: "s-1".into(),
        after_entry_id: 2,
        max_bytes: 4 << 20,
        ..Default::default()
    };
    assert_eq!(
        api::ReadActivationJournalRequest::decode(read.encode_to_vec().as_slice()).unwrap(),
        read
    );
    let part = api::ReadActivationJournalResponse {
        entries: vec![entry(3), entry(4), entry(5)],
        complete: true,
        ..Default::default()
    };
    assert_eq!(
        api::ReadActivationJournalResponse::decode(part.encode_to_vec().as_slice()).unwrap(),
        part
    );
}

/// An engine or worker from before parts sends none of the new fields: the
/// journal is whole and the worker reads no parts.
#[test]
fn without_the_fields_the_journal_is_whole() {
    let activation = api::PollWorkflowExecutionResponse::decode(&[][..]).unwrap();
    assert_eq!(activation.journal_end_entry_id, 0);
    let poll = api::PollWorkflowExecutionRequest::decode(&[][..]).unwrap();
    assert!(!poll.reads_journal_parts);
}

/// The worker stream carries the read and its answer.
#[test]
fn the_session_carries_the_read() {
    let message = api::WorkerMessage {
        request_id: 7,
        message: Some(api::worker_message::Message::ReadJournal(
            api::ReadActivationJournalRequest {
                after_entry_id: 2,
                ..Default::default()
            },
        )),
    };
    assert_eq!(
        api::WorkerMessage::decode(message.encode_to_vec().as_slice()).unwrap(),
        message
    );
    let reply = api::SessionReply {
        request_id: 7,
        answer: Some(api::session_reply::Answer::ReadJournal(
            api::ReadActivationJournalResponse {
                entries: vec![entry(3)],
                complete: true,
                ..Default::default()
            },
        )),
        ..Default::default()
    };
    assert_eq!(
        api::SessionReply::decode(reply.encode_to_vec().as_slice()).unwrap(),
        reply
    );
}
