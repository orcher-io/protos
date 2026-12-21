//! External payloads: a payload is stored as a header followed by chunks, and
//! fetched back from an offset.

use orcher_proto::orcher::v1 as api;
use orcher_proto::prost::Message;

/// A store stream is a header, then chunks; each message is one or the other.
#[test]
fn a_store_stream_round_trips() {
    let header = api::StorePayloadRequest {
        part: Some(api::store_payload_request::Part::Header(
            api::StorePayloadHeader {
                namespace: "default".into(),
                size: 3,
                sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
            },
        )),
    };
    let chunk = api::StorePayloadRequest {
        part: Some(api::store_payload_request::Part::Chunk(b"abc".to_vec())),
    };
    for message in [header, chunk] {
        assert_eq!(
            api::StorePayloadRequest::decode(message.encode_to_vec().as_slice()).unwrap(),
            message
        );
    }

    let response = api::StorePayloadResponse {
        reference: Some(api::ExternalPayloadReference {
            key: "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
            size: 3,
        }),
        already_stored: true,
    };
    assert_eq!(
        api::StorePayloadResponse::decode(response.encode_to_vec().as_slice()).unwrap(),
        response
    );
}

/// A fetch can resume from an offset, and its first answer gives the size.
#[test]
fn a_fetch_round_trips() {
    let request = api::FetchPayloadRequest {
        namespace: "default".into(),
        key: "sha256:ba78".into(),
        offset: 1_048_576,
    };
    assert_eq!(
        api::FetchPayloadRequest::decode(request.encode_to_vec().as_slice()).unwrap(),
        request
    );
    let response = api::FetchPayloadResponse {
        chunk: vec![0; 16],
        size: 52_428_800,
    };
    assert_eq!(
        api::FetchPayloadResponse::decode(response.encode_to_vec().as_slice()).unwrap(),
        response
    );
    let described = api::DescribePayloadStorageResponse {
        enabled: true,
        offload_above_bytes: 512 * 1024,
        max_payload_bytes: 2 << 30,
        max_chunk_bytes: 1 << 20,
    };
    assert_eq!(
        api::DescribePayloadStorageResponse::decode(described.encode_to_vec().as_slice()).unwrap(),
        described
    );
}
