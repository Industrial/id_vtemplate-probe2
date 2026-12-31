# Changelog

## Unreleased

Every test is an id_vbdd scenario, and the template carries the gates for it:

- `spec/unit/{cli,app,live}.vlt`: each module's scenarios (having / when / then), compiled
  inside the module by `id_vbdd::module!`; `spec/e2e/cli.vlt` runs the binary
  (`tests/e2e.rs`). No `test` blocks are left; `tests/suite.rs` and `tests/vlt/` are gone.
- Every public item has a doc comment (`#![warn(missing_docs)]`).
- devenv: `voltaic` (3.1.0) and `vbdd` from flake inputs; scripts `bdd`, `lint`, `docs`;
  hooks `vlt-fmt`, `vbdd-lint`, `bdd-fast`. id_vcov moves to v0.2.0.
- CI: jobs `bdd` and `lint`; the `main` ruleset requires all seven jobs, and
  `bin/onboard --check` compares a repository's live ruleset with it.
- `bin/same-codegen`: src's generated Rust, test code left out, compared with a base commit.
- `docs/` (index `docs/README.md`), and README.md/AGENTS.md sections with fill markers
  for a new tool to write (`devenv shell -- docs` lists those left).

## 0.1.0

The id_v* repository template: `vtemplate [NAME]` greets, on the shape every
id_v* tool keeps (pure cli, capabilities, program, live edge), with its flake,
devenv, CI, coverage gate at 95%, release workflow, `bin/onboard` and `bin/rename`.
