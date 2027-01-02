//! Host options and actor state, as a language SDK that loads the host as a
//! library passes them: as these messages' bytes.

use orcher_proto::host::v1 as host;
use orcher_proto::kernel::v1 as kernel;
use orcher_proto::prost::Message;

/// Host options survive encoding whole, nested options included.
#[test]
fn host_options_round_trip() {
    let options = host::HostOptions {
        connection: Some(host::ConnectOptions {
            url: "https://engine:7233".into(),
            namespace: "payments".into(),
            api_key: "key".into(),
            tls: Some(host::Tls {
                domain_name: "engine.internal".into(),
                ..Default::default()
            }),
            payload_seal: Some(host::PayloadSeal {
                encryption_key: vec![7; 32],
                key_id: "k2".into(),
                decryption_keys: [("k1".to_string(), vec![1; 32])].into(),
                compression: host::PayloadCompression::Gzip as i32,
                max_opened_bytes: 64 << 20,
                reject_unencrypted: true,
            }),
            ..Default::default()
        }),
        task_queue: "orders".into(),
        workflow_types: vec!["checkout".into()],
        actor_handlers: vec![host::ActorHandler {
            actor_name: "Cart".into(),
            operation: "add".into(),
            mode: host::ActorMode::Exclusive as i32,
        }],
        step_ids: vec![kernel::StepIdScheme::Kernel as i32],
        work_budget: Some(host::WorkBudget {
            units: 10,
            ..Default::default()
        }),
        transport: host::Transport::Stream as i32,
        ..Default::default()
    };
    let bytes = options.encode_to_vec();
    assert_eq!(
        host::HostOptions::decode(bytes.as_slice()).unwrap(),
        options
    );
}

/// Options left unset are empty on the wire: the host's defaults apply,
/// and polling is the default transport.
#[test]
fn unset_options_are_defaults() {
    let options = host::HostOptions::decode(&[][..]).unwrap();
    assert_eq!(options.transport(), host::Transport::Poll);
    assert!(options.connection.is_none());
}

/// A conditional write says the version it expects; an unconditional one
/// says none, which is not the same as expecting an empty version.
#[test]
fn a_write_without_an_expected_version_is_unconditional() {
    let unconditional = host::SetState {
        state_key: "items".into(),
        ..Default::default()
    };
    let decoded = host::SetState::decode(unconditional.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.expected_version, None);

    let conditional = host::SetState {
        expected_version: Some(String::new()),
        ..unconditional
    };
    let decoded = host::SetState::decode(conditional.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.expected_version, Some(String::new()));
}

/// A replay check's violations survive encoding, and an empty check means
/// the code replays its history.
#[test]
fn a_replay_check_round_trips() {
    let check = host::ReplayCheck {
        violations: vec![host::ReplayViolation {
            kind: "task_type".into(),
            severity: "error".into(),
            event_id: 7,
            step_id: "task-2".into(),
            description: "the code schedules `refund` where the history has `charge`".into(),
            expected: "charge".into(),
            actual: "refund".into(),
        }],
    };
    assert_eq!(
        host::ReplayCheck::decode(check.encode_to_vec().as_slice()).unwrap(),
        check
    );
    assert!(host::ReplayCheck::decode(&[][..])
        .unwrap()
        .violations
        .is_empty());
}

/// A copy of a worker's wire metrics survives encoding, and an empty copy
/// means a worker that has called nothing yet.
#[test]
fn wire_metrics_round_trip() {
    let poll = "/orcher.v1.ExecutionService/PollTaskExecution".to_string();
    let metrics = host::WireMetrics {
        methods: [(
            poll.clone(),
            host::MethodMetrics {
                calls: 3,
                status_errors: [(14, 1)].into(),
                transport_errors: 1,
                retries: 2,
                latency_buckets: vec![1, 0, 2],
                latency_total_us: 12_500,
            },
        )]
        .into(),
        work: Some(host::WorkMetrics {
            activations: 4,
            activation_journal_entries: 9,
            workflow_reports: 4,
            workflow_commands: 6,
            workflow_failures: 1,
            tasks: 2,
            task_input_bytes: 64,
            task_reports: 2,
            task_result_bytes: 32,
            task_failures: 0,
        }),
        latency_bucket_bounds_ms: vec![1, 5],
    };
    let decoded = host::WireMetrics::decode(metrics.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, metrics);
    assert_eq!(decoded.methods[&poll].status_errors[&14], 1);

    let empty = host::WireMetrics::decode(&[][..]).unwrap();
    assert!(empty.methods.is_empty());
    assert_eq!(empty.work, None);
}

/// A connection that names no queue check leaves it to the host's default,
/// which is on; one that names it carries false as well as true.
#[test]
fn the_queue_check_is_unset_unless_named() {
    let unset = host::ConnectOptions::default();
    assert_eq!(unset.task_queue_check, None);
    let off = host::ConnectOptions {
        task_queue_check: Some(false),
        ..Default::default()
    };
    let decoded = host::ConnectOptions::decode(off.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.task_queue_check, Some(false));
}

/// A token file travels as its path, beside or instead of a fixed key.
#[test]
fn an_api_key_file_travels_as_its_path() {
    let options = host::ConnectOptions {
        api_key_file: "/var/run/secrets/orcher/token".to_string(),
        ..Default::default()
    };
    let decoded = host::ConnectOptions::decode(options.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.api_key_file, "/var/run/secrets/orcher/token");
    assert!(decoded.api_key.is_empty());
}

/// A token from the SDK's function: core asks by the function's name, and
/// the SDK answers the request with a token and its expiry, or an error.
#[test]
fn a_token_request_is_answered_by_its_id() {
    let options = host::ConnectOptions {
        api_key_provider: "vault".to_string(),
        ..Default::default()
    };
    let decoded = host::ConnectOptions::decode(options.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded.api_key_provider, "vault");

    let request = host::ApiKeyRequest {
        provider: "vault".to_string(),
        request_id: 7,
    };
    let request = host::ApiKeyRequest::decode(request.encode_to_vec().as_slice()).unwrap();
    let answer = host::ApiKeyAnswer {
        request_id: request.request_id,
        token: "t".to_string(),
        expires_at: Some(prost_types::Timestamp {
            seconds: 1_800_000_000,
            nanos: 0,
        }),
        ..Default::default()
    };
    let answer = host::ApiKeyAnswer::decode(answer.encode_to_vec().as_slice()).unwrap();
    assert_eq!(answer.request_id, 7);
    assert_eq!(answer.expires_at.unwrap().seconds, 1_800_000_000);
    assert!(answer.error.is_empty());
}
