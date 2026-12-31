# id_vtemplate

<!-- template:start -->
The template for `id_v*` repositories: one small tool per repository, written in
[Voltaic](https://crates.io/crates/voltaic-driver) on
[id_effect](https://crates.io/crates/id_effect), with a flake, a devenv, CI, a
coverage gate, [id_vbdd](https://github.com/Industrial/id_vbdd) scenarios for every
test, and a release workflow that publishes to GitHub and crates.io.
[equilibrium](https://github.com/Industrial/equilibrium) keeps every `id_v*`
repository on the others' latest releases.

## A new tool from the template

```sh
export GH_TOKEN=$(gh auth token --user Industrial)
cd /data/Code/rust
gh repo create Industrial/id_vfoo --template Industrial/id_vtemplate --public --clone
cd id_vfoo
bin/rename vfoo "What vfoo does, in one sentence"   # id_vtemplate/vtemplate -> id_vfoo/vfoo
devenv test && devenv shell -- bdd && devenv shell -- lint && devenv shell -- coverage
git commit -am "feat: id_vfoo from the id_v* template" && git push
bin/onboard Industrial/id_vfoo                      # settings, topic, the main ruleset (7 checks)
cd ~/.dotfiles && bin/with-devenv bin/secret-to-github crates-io-token CARGO_REGISTRY_TOKEN Industrial/id_vfoo
```

Then replace the greeting with the tool, keeping the shape: pure decisions in
their own `.vlt` files, every effect behind a capability in `ports.vlt`, the real
capabilities only in `live.vlt`, and every module's behaviour in its scenarios
(`spec/unit/<m>.vlt`, on in-memory capabilities; `spec/e2e/` for the binary). Fill
in every `fill` marker of README.md, AGENTS.md and docs/ (`devenv shell -- docs` lists
them), add the repository to `features.nix.equilibrium.repos` in nixos-dotfiles, and
tag `v0.1.0` once CI on main is green.

A template carries files only: GitHub settings, rulesets and secrets are not
copied, which is what `bin/onboard` (idempotent; `--check` only compares) and the
secret step are for. A repository made from the template passes all seven required
checks unedited.

## What is in it

| Path | What |
|------|------|
| `src/cli.vlt` | Pure: the command line |
| `src/ports.vlt` | The capabilities: stdout, stderr, the exit status |
| `src/app.vlt` | The program over the capabilities |
| `src/live.vlt` | The real capabilities and the entry point; the only file that touches the machine |
| `src/lib.rs`, `src/main.rs` | `id_vbdd::module!` per module (its code and its spec), and the entry point |
| `spec/unit/<m>.vlt` | Module `m`'s scenarios, compiled inside `m` (private items in reach) |
| `spec/e2e/cli.vlt`, `tests/e2e.rs` | The binary's scenarios, and the test target that runs them |
| `build.rs` | Compiles `src/`, `spec/unit/` and `spec/e2e/` with Voltaic as a library |
| `coverage.toml` | `min = 95`: the coverage gate; it only rises, nothing may be excluded |
| `flake.nix`, `nix/package.nix` | Package (from `Cargo.lock` alone), overlay, checks; the `id_vcov`, `id_vbdd` and `voltaic` inputs for devenv |
| `devenv.nix` | `check`, `check-nix`, `bdd`, `lint`, `docs`, `coverage`; hooks `vlt-fmt`, `vbdd-lint`, `bdd-fast`; `devenv test` is the CI gate |
| `.github/workflows/ci.yml` | devenv, flake, reproduce, gitleaks, coverage, bdd, lint |
| `.github/workflows/publish.yml` | Tag `vX.Y.Z`: version check, GitHub Release, binary + .crate + SBOM + provenance, crates.io |
| `.github/rulesets/main.json` | The `main` ruleset `bin/onboard` applies: all seven CI jobs required |
| `bin/onboard`, `bin/rename` | Repository settings; turning the template into your tool |
| `bin/same-codegen` | Whether src's generated Rust, test code left out, is the same as at a base commit |
| `docs/` | The documentation index (`docs/README.md`) and its pages |
<!-- template:end -->

## What it does

What the tool is for, in a paragraph: the problem, and what it does about it.

<!-- fill -->

## Use

```sh
vtemplate            # hello, world
vtemplate ada        # hello, ada
vtemplate --version
```

With Nix: `nix run github:Industrial/id_vtemplate`. With cargo: `cargo install id_vtemplate`.

## How it works

The shape in a few lines, with a link to [docs/design.md](docs/design.md).

<!-- fill -->

## Development

```sh
devenv shell -- check       # fmt, clippy -D warnings, tests, cargo package
devenv shell -- check-nix   # alejandra, nix flake check
devenv shell -- bdd         # every scenario; `bdd 'cli/*'` runs the ids a glob selects
devenv shell -- lint        # voltaic fmt on src, vbdd lint, doc comments on src
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv test                 # check and check-nix: the CI gate
```

The documentation is indexed in [docs/README.md](docs/README.md); how the tests are
written is [docs/scenarios.md](docs/scenarios.md).

## License

MIT
