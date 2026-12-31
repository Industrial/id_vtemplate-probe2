# Scenarios

Every test in an id_v* repository is an [id_vbdd](https://github.com/Industrial/id_vbdd)
scenario: no `test "…"` blocks, no `#[test]`. `vbdd lint` (the `lint` CI job and the
`vbdd-lint` hook) fails on either.

## Where they live

| Path | What | Run by |
|------|------|--------|
| `spec/unit/<m>.vlt` | Module `m`'s scenarios, compiled inside `m` | `id_vbdd::module!(m)` in `src/lib.rs`: the libtest test `m::spec::scenarios` |
| `spec/e2e/cli.vlt` | The binary, run as a user runs it | `tests/e2e.rs` (`cargo test --test e2e`) |

`build.rs` compiles both into `OUT_DIR`. A unit spec is compiled inside its module, so
`import super::{…}` reaches the module's private items: nothing is made public for a test.
Both count as test code for coverage: they are measured as covering `src/`, never counted.

## How one reads

```voltaic
import super::{parse_args}

-- | What a scenario looks at: a plain record, Debug + Clone + Default.
@derive Debug Clone Default
pub data W
  -- | The arguments.
  pub args (Vec String)
  -- | What they parsed to.
  pub parsed (Option (Result Command String))

-- | The module's scenarios.
pub suite : Suite W
suite = feature "cli" "The command line" ([
  rule "refused" "what is refused says why" ([
    scenario "two-names" "two names are one too many" ([
      having "two names" (\w -> W { args = words (&["a", "b"]), ...w }),
      when "they are parsed" (\w -> W { parsed = Some (parse_args (&w.args)), ...w }),
      then "the refusal counts them" (\w -> err_has (&w.parsed.clone ().unwrap ()) "2 arguments")
    ]),
  ]),
])
```

- Every scenario starts from `W::default ()`. `having` sets the scene, `when` acts (the one
  step that calls the code under test), `then` checks; `when_try` acts and may fail. Each
  scenario has at least one `when` and one `then` (`vbdd lint`).
- Checks (`eq`, `ne`, `is_true`, `ok`, `err_has`, `some`, `contains`, `all`, …) return a
  value; a failing one names what it expected and what it found.
- `outline` runs the same steps over typed rows: `slug#1`, `slug#2`, …
- Ids are `feature/rule/slug`. A `PASS id` or `FAIL id: why` line per scenario.

## Running them

```sh
devenv shell -- bdd                       # all of them; JUnit per feature in target/bdd/
devenv shell -- bdd 'cli/refused/*'       # the ids a glob selects (VBDD_SCENARIO)
cargo test --lib -q                       # the unit specs alone: the bdd-fast hook
```

`voltaic fmt` is not run on specs: at 3.1.0 it puts a whole suite on one line. `src/` is
formatted (`lint`, the `vlt-fmt` hook).

## Moving old tests

`vbdd convert src/<m>.vlt` moves a module's `test` blocks into `spec/unit/<m>.vlt` as `raw`
scenarios and wires `module!(m)`. `vbdd lint` then flags each `raw` until it is rewritten as
having / when / then. `vbdd mutants` checks that the scenarios would notice a change.
