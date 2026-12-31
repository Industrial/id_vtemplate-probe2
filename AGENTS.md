# Agent instructions

id_vtemplate is one small tool in its own repository: a crate (`id_vtemplate`,
binary `vtemplate`) and a flake (package, overlay, checks). It is part of a set of
`id_v*` tools kept on each other's latest releases by
[equilibrium](https://github.com/Industrial/equilibrium).

## What the tool is for

The job it does, who calls it (a person, an agent, another tool), and what it must never do.

<!-- fill -->

## Layout

| Path | What |
|------|------|
| `src/cli.vlt` | Pure: the command line |
| `src/ports.vlt` | The capabilities: every way the program touches the world |
| `src/app.vlt` | The program over the capabilities |
| `src/live.vlt` | The real capabilities and the entry point; the only file that touches the machine |
| `src/lib.rs`, `src/main.rs` | `id_vbdd::module!` per module (its code and its spec), and the entry point |
| `spec/unit/<m>.vlt` | Module `m`'s scenarios, compiled inside `m`: `import super::{…}` reaches private items |
| `spec/e2e/cli.vlt`, `tests/e2e.rs` | The binary's scenarios, and the test target that runs them |
| `coverage.toml` | `min = N`, the coverage gate's minimum; nothing else is allowed in it |
| `nix/package.nix` | The package, from `Cargo.lock` alone (no generated Cargo.nix) |
| `devenv.nix` | The development environment; `flake.nix` never imports it |
| `bin/onboard` | GitHub settings, topic and the `main` ruleset (`.github/rulesets/main.json`) |
| `bin/same-codegen` | Whether src's generated Rust, test code left out, is the same as at a base commit |
| `docs/` | The documentation; `docs/README.md` is its index |

## Commands

Run everything through devenv; nothing else is assumed on PATH.

```sh
devenv shell -- check       # fmt, clippy -D warnings, tests, cargo package
devenv shell -- check-nix   # alejandra, nix flake check
devenv shell -- bdd         # every scenario; `bdd 'cli/refused/*'` runs the ids a glob selects
devenv shell -- lint        # voltaic fmt --check on src, vbdd lint, doc comments on src
devenv shell -- docs        # vbdd lint --docs .: fails while a fill marker is left
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv shell -- bin/same-codegen [BASE]   # src's generated Rust unchanged since BASE?
devenv test                 # check and check-nix: the CI gate
```

CI runs seven jobs, all required on `main`: devenv, flake, reproduce, gitleaks,
coverage, bdd, lint.

## Tests

Every test is an [id_vbdd](https://github.com/Industrial/id_vbdd) scenario, written as
having / when / then over a world `W` (see [docs/scenarios.md](docs/scenarios.md)). There
are no `test "…"` blocks and no `#[test]`: `vbdd lint` fails on them, on a `raw` scenario
`vbdd convert` left, on a scenario without a `when` or a `then`, and on a spec that no
`module!` wires. A new src module `m` gets `spec/unit/m.vlt` and `id_vbdd::module!(pub m)`
in `src/lib.rs`, with a `/// …` doc line.

The git hooks (installed by `devenv shell`) run at commit time: `vlt-fmt` (staged
`src/*.vlt` as `voltaic fmt` leaves them), `vbdd-lint`, and `bdd-fast` (`cargo test --lib
-q`, the unit specs, under `systemd-run --user --scope -p MemoryMax=8G`; `VBDD_HOOK_WRAP`
replaces that wrapper). Specs are not formatted: `voltaic fmt` 3.1.0 puts a whole suite on
one line.

A change that should not change behaviour (a `voltaic fmt` run, tests moved, doc comments)
is checked with `bin/same-codegen`: one formatting-only commit, proven the same, before
anything else.

## Coverage

Line coverage of the `.vlt` source is gated in CI (the `coverage` job, run by
[id_vcov](https://github.com/Industrial/id_vcov) at the pin of flake.nix's
`id_vcov` input) at the ratchet value in `coverage.toml` (`min = N`, nothing else).
`spec/` is test code: it covers `src/`, and is never counted itself.
There are no exclusions and none may be added: no ignore comments, no exclude list,
no path filter. A path without a test seam gets a capability with a live and an
in-memory implementation, not an exception. The value may only rise.
`id_vcov check --baseline before.json` also fails when a line covered before is not now.

## Rules

- Source is Voltaic (`.vlt`) on id_effect. Hand-written Rust only in `rust` blocks
  where a system call needs it. No hand-rolled loops, timers or retries around
  effects: `Stream`, `Queue` and `Schedule` have them.
- Decisions are plain functions; effects only read and write, through the
  capabilities in `ports.vlt`.
- Every public item has a `-- |` doc comment (`#![warn(missing_docs)]`, `-D warnings` in
  clippy, and `vbdd lint --docs src`).
- In Voltaic, `|` rows on adjacent lines are one if/else chain. Two separate
  conditions need a blank line between them. A constructor applied to a call
  needs parentheses: `Greet (name.to_string ())`. `given` is a reserved word (the
  scene-setting step is `having`).
- Voltaic and id_effect are pinned exactly (`=x.y.z`); the `voltaic` input of flake.nix
  moves with Cargo.toml's voltaic-driver pin, never alone.
- `Cargo.lock` is committed and is what Nix builds from. Never hand-edit it.
- Commits are conventional (`feat:`, `fix:`, `chore:` …): equilibrium picks the
  next release version from them.

## Gotchas

What surprised the last person to change this tool, so it does not surprise the next.

<!-- fill -->

## Releases

A tag `vX.Y.Z` is a release. `publish.yml` checks the tag against Cargo.toml's
version, creates the GitHub Release, attaches the binary, .crate, SBOM and build
provenance, and publishes to crates.io (`CARGO_REGISTRY_TOKEN` for the first
publish, Trusted Publishing after). Tags are not signed. Flake consumers pin the
tag (`github:Industrial/id_vtemplate/vX.Y.Z`), and equilibrium moves that pin.
