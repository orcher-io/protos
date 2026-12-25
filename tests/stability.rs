//! What the API marks experimental (proto/stability.proto), listed, so that a
//! mark is put on or taken off only on purpose: taking one off moves a
//! feature inside the stability promise, and putting one on a feature already
//! inside is a breaking change.

use prost_reflect::{DescriptorPool, Value};

/// Every experimental service, RPC, message and field, by full name.
const EXPERIMENTAL: &[&str] = &[
    // The worker stream: polling stays the supported transport until the
    // stream is the default.
    "orcher.v1.WorkerSession",
    // Run and actor streams.
    "orcher.v1.ExecutionService.AppendRunStream",
    "orcher.v1.WorkflowService.ReadRunStream",
    "orcher.v1.ActorService.ReadActorStream",
    "orcher.host.v1.StreamAppend",
    "orcher.host.v1.StreamAppended",
    "orcher.client.v1.ClientAnswer.stream_chunks",
];

fn pool() -> DescriptorPool {
    let files: Vec<String> = std::fs::read_dir("proto")
        .expect("read proto/")
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".proto"))
        .collect();
    let mut compiler = protox::Compiler::new(["proto"]).expect("a compiler");
    compiler.include_imports(true);
    compiler.open_files(files).expect("compile the API");
    compiler.descriptor_pool()
}

fn marked(options: &prost_reflect::DynamicMessage, pool: &DescriptorPool, ext: &str) -> bool {
    let ext = pool
        .get_extension_by_name(ext)
        .unwrap_or_else(|| panic!("{ext} is defined"));
    options.has_extension(&ext) && options.get_extension(&ext).as_ref() == &Value::Bool(true)
}

#[test]
fn the_experimental_parts_are_the_ones_listed() {
    let pool = pool();
    let mut found = Vec::new();
    for service in pool.services() {
        if marked(&service.options(), &pool, "orcher.v1.experimental_service") {
            found.push(service.full_name().to_string());
        }
        for method in service.methods() {
            if marked(&method.options(), &pool, "orcher.v1.experimental_method") {
                found.push(method.full_name().to_string());
            }
        }
    }
    for message in pool.all_messages() {
        if marked(&message.options(), &pool, "orcher.v1.experimental_message") {
            found.push(message.full_name().to_string());
        }
        for field in message.fields() {
            if marked(&field.options(), &pool, "orcher.v1.experimental_field") {
                found.push(field.full_name().to_string());
            }
        }
    }
    found.sort();
    let mut expected: Vec<String> = EXPERIMENTAL.iter().map(|s| s.to_string()).collect();
    expected.sort();
    assert_eq!(found, expected);
}
