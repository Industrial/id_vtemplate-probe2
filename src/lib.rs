//! id_vtemplate (binary `vtemplate`): the id_v* repository template's program.
//!
//! The source is Voltaic on id_effect:
//! - `src/cli.vlt`: the command line (pure).
//! - `src/ports.vlt`: the capabilities: stdout, stderr, the exit status.
//! - `src/app.vlt`: the program over the capabilities.
//! - `src/live.vlt`: the real capabilities and the entry point.
//!
//! Every test is an id_vbdd scenario: `spec/unit/<m>.vlt` is module `m`'s spec, compiled inside
//! it by `id_vbdd::module!` (so it reaches m's private items) and run by `cargo test` as one
//! libtest test, `m::spec::scenarios`. `build.rs` compiles `src/` and `spec/unit/` into
//! `OUT_DIR`; these macro calls are the only Rust in the library.

// Every public item is documented (`-- |` in the .vlt); CI's clippy -D warnings makes it a gate.
#![warn(missing_docs)]
// Lints on the shape of Voltaic's emitted Rust, not on decisions in the source.
#![allow(
    clippy::collapsible_if,
    clippy::collapsible_else_if,
    clippy::needless_borrow,
    clippy::needless_borrows_for_generic_args,
    clippy::needless_return,
    clippy::no_effect,
    clippy::question_mark,
    clippy::redundant_closure,
    clippy::redundant_pattern_matching,
    clippy::unused_unit,
    clippy::while_let_on_iterator
)]

id_vbdd::module! {
    /// The command line, read without touching anything.
    pub cli
}

/// The capabilities: stdout, stderr and the exit status.
pub mod ports {
    include!(concat!(env!("OUT_DIR"), "/ports.rs"));
}

id_vbdd::module! {
    /// The program over the capabilities.
    pub app
}

id_vbdd::module! {
    /// The real capabilities and the entry point.
    pub live
}
