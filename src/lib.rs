//! # ORCHER Protocol Definitions
//!
//! Rust bindings for the ORCHER gRPC API, generated at build time from the
//! `.proto` files in `proto/` with tonic-build. Every message, enum, client
//! and server of the `orcher.v1` package is re-exported at the crate root.
//!
//! ## Services
//!
//! - **WorkflowService**: client API for starting and managing workflows
//! - **ExecutionService**: API services use to poll for and run workflow and task work
//! - **QueryService**: API for listing, searching and inspecting workflow executions
//! - **ActorService**: actors, stateful objects addressed by type and key
//! - **WorkerService**: worker registration, heartbeats and deregistration
//! - **WorkerSession**: the stream transport: work pushed against worker credits, beside polling
//! - **NamespaceService**: namespace management
//! - **ReleaseService**: which release takes new work, and release checks
//! - **PayloadService**: payloads too large to travel inline, stored outside the journal
//!
//! The kernel protocol, the exchange between the kernel (sdk-core) and a
//! language SDK, is in [`kernel::v1`]; the host protocol, for the tasks and
//! actor operations a worker host hands an SDK, in [`host::v1`].
//!
//! ## Terminology
//!
//! - **Service**: an execution runtime that polls for and runs work
//! - **Task**: a unit of work run outside the workflow, where side effects belong
//! - **Event**: an external message sent to a running workflow
//! - **Execution Journal**: the event-sourced history of a workflow execution

// Re-exported so users build against the same versions the bindings use.
pub use prost;
pub use prost_types;
pub use tonic;

/// ORCHER protocol definitions, generated from the `.proto` files.
pub mod orcher {
    // Generated code is not ours to restyle, and new clippy releases add lints
    // it trips (for example `result_large_err` on every gRPC method).
    #[allow(clippy::all)]
    pub mod v1 {
        tonic::include_proto!("orcher.v1");
    }

    /// The kernel protocol (`orcher.kernel.v1`): the exchange between the
    /// kernel (sdk-core) and a language SDK, separate from the engine's API
    /// above and sharing no types with it. Not re-exported at the crate root,
    /// so its names never shadow the engine API's.
    pub mod kernel {
        #[allow(clippy::all)]
        pub mod v1 {
            tonic::include_proto!("orcher.kernel.v1");
        }
    }

    /// The host protocol (`orcher.host.v1`): the tasks and actor operations a
    /// worker host hands a language SDK, beside the kernel protocol's
    /// workflow activations. Not re-exported at the crate root.
    pub mod host {
        #[allow(clippy::all)]
        pub mod v1 {
            tonic::include_proto!("orcher.host.v1");
        }
    }

    /// The client protocol (`orcher.client.v1`): the calls a language SDK's
    /// client makes through sdk-core, and their answers. Not re-exported at
    /// the crate root.
    pub mod client {
        #[allow(clippy::all)]
        pub mod v1 {
            tonic::include_proto!("orcher.client.v1");
        }
    }
}

pub use orcher::v1::*;

/// The kernel protocol, as `orcher_proto::kernel::v1`.
pub use orcher::kernel;

/// The host protocol, as `orcher_proto::host::v1`.
pub use orcher::host;

/// The client protocol, as `orcher_proto::client::v1`.
pub use orcher::client;

/// Version of the protocol definitions in this crate.
pub const PROTOCOL_VERSION: &str = env!("CARGO_PKG_VERSION");
