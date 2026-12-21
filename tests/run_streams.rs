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
