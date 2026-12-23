//! Run streams: a task appends chunks to its run's streams, and a client reads
//! them back from an offset.

use orcher_proto::orcher::v1 as api;
use orcher_proto::prost::Message;

fn payload(text: &str) -> api::Payload {
    api::Payload {
        data: text.as_bytes().to_vec(),
        metadata: [("encoding".to_string(), b"json".to_vec())].into(),
    }
}

/// An append names each chunk's stream and writer sequence, so a resent call
/// can be recognized, and the answer gives one offset per chunk.
#[test]
fn an_append_round_trips() {
    let request = api::AppendRunStreamRequest {
        namespace: "default".into(),
        identity: "worker-1".into(),
        task_token: b"token".to_vec(),
        actor: None,
        appends: vec![
            api::RunStreamAppend {
                stream: String::new(),
                sequence: 1,
                data: Some(payload("\"Hel\"")),
            },
            api::RunStreamAppend {
                stream: "tool-calls".into(),
                sequence: 1,
                data: Some(payload("{}")),
            },
        ],
    };
    assert_eq!(
        api::AppendRunStreamRequest::decode(request.encode_to_vec().as_slice()).unwrap(),
        request
    );

    let response = api::AppendRunStreamResponse {
        offsets: vec![0, 0],
        cancel_requested: false,
    };
    assert_eq!(
        api::AppendRunStreamResponse::decode(response.encode_to_vec().as_slice()).unwrap(),
        response
    );
}

/// A read answers with the offset to resume from, whether the stream is done,
/// and the run to follow when this one was replaced.
#[test]
fn a_read_round_trips() {
    let request = api::ReadRunStreamRequest {
        namespace: "default".into(),
        workflow_id: "chat-7".into(),
        execution_id: String::new(),
        stream: String::new(),
        offset: 3,
        max_chunks: 100,
        wait: Some(orcher_proto::prost_types::Duration {
            seconds: 30,
            nanos: 0,
        }),
    };
    assert_eq!(
        api::ReadRunStreamRequest::decode(request.encode_to_vec().as_slice()).unwrap(),
        request
    );

    let response = api::ReadRunStreamResponse {
        chunks: vec![api::RunStreamChunk {
            offset: 3,
            data: Some(payload("\"lo\"")),
            task_id: "task_1".into(),
            attempt: 1,
            appended_at: None,
            operation_id: String::new(),
        }],
        next_offset: 4,
        closed: true,
        execution_id: "exec_1".into(),
        successor_execution_id: "exec_2".into(),
    };
    assert_eq!(
        api::ReadRunStreamResponse::decode(response.encode_to_vec().as_slice()).unwrap(),
        response
    );
}

/// An actor operation appends to its instance's streams by naming itself
/// instead of sending a task token.
#[test]
fn an_actor_operation_appends_by_naming_itself() {
    let request = api::AppendRunStreamRequest {
        identity: "chat-service".into(),
        actor: Some(api::ActorWriter {
            service_id: "svc-1".into(),
            operation_id: "node-a.6f1c".into(),
            attempt: 1,
        }),
        appends: vec![api::RunStreamAppend {
            stream: String::new(),
            sequence: 1,
            data: Some(payload("\"Hi\"")),
        }],
        ..Default::default()
    };
    assert!(request.task_token.is_empty());
    assert_eq!(
        api::AppendRunStreamRequest::decode(request.encode_to_vec().as_slice()).unwrap(),
        request
    );

    let operation = api::ActorOperation {
        operation_id: "node-a.6f1c".into(),
        attempt: 1,
        ..Default::default()
    };
    assert_eq!(
        api::ActorOperation::decode(operation.encode_to_vec().as_slice()).unwrap(),
        operation
    );
}

/// A read of an actor stream can be narrowed to one operation, says when that
/// operation is done, and where the stream starts after trimming.
#[test]
fn an_actor_stream_read_round_trips() {
    let request = api::ReadActorStreamRequest {
        actor_name: "Conversation".into(),
        key: "conv-42".into(),
        stream: String::new(),
        offset: 0,
        max_chunks: 0,
        wait: Some(orcher_proto::prost_types::Duration {
            seconds: 30,
            nanos: 0,
        }),
        operation_id: "node-a.6f1c".into(),
        namespace: "staging".into(),
    };
    assert_eq!(
        api::ReadActorStreamRequest::decode(request.encode_to_vec().as_slice()).unwrap(),
        request
    );

    let response = api::ReadActorStreamResponse {
        chunks: vec![api::RunStreamChunk {
            offset: 120,
            data: Some(payload("\"Hi\"")),
            attempt: 1,
            operation_id: "node-a.6f1c".into(),
            ..Default::default()
        }],
        next_offset: 121,
        operation_closed: true,
        first_available_offset: 100,
    };
    assert_eq!(
        api::ReadActorStreamResponse::decode(response.encode_to_vec().as_slice()).unwrap(),
        response
    );
}
