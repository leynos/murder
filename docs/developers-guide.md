# Developer Guide

This guide explains the contributor workflow for the generated project.

## Local Workflow

Use `make all` as the public entrypoint for formatting, linting, tests, and
workflow contracts. `make lint` runs the strict YAML gate, actionlint with
shellcheck over rendered workflows, shellcheck over tracked scripts, rustdoc,
Clippy, and Whitaker. `make lint-yaml` checks every tracked YAML file with
strict yamllint, `make lint-actions` lints rendered GitHub Actions workflows,
and `make lint-shell` checks the scripts under `scripts/`. `make test` prefers
`cargo nextest run` and falls back to `cargo test` when cargo-nextest is not
available. `.config/nextest.toml` bounds every run with a slow-test and global
timeout and serializes compiler-spawning tests in a `nested-cargo` group.
`make test-ui` runs compile-time contract targets named `tests/compile_*.rs`
and reports an intentional no-op when the project has none; `make all` includes
the lane. The default run excludes those targets when they exist, because each
one builds a nested Cargo project that only the UI lane should run; nextest
rejects a filter that names no binary, so the exclusion is added only when a
target is discovered. Without nextest, `cargo test` cannot express the filter,
so `make test` and `make coverage` run the compile-time targets as ordinary
tests. With nextest, `make coverage` passes the same filter to
`cargo llvm-cov nextest`. The shared CI coverage action accepts no test filter,
so its caller runs the UI lane first and then has
`scripts/exclude-ui-targets.sh` add the same filter to the project's nextest
profile before the instrumented run; those nested Cargo builds contribute no
coverage and would bypass the serialized group. The targets stay in the crate,
so an explicit `[[test]]` declaration keeps pointing at an existing file.
`make check-fmt` verifies Rust formatting with `cargo fmt --all -- --check` and
Markdown formatting with
`mdtablefix --check --git --include-untracked --wrap --renumber
--breaks --ellipsis --fences`;
`make fmt` applies the same selection in place and formats Rust sources with
nightly `rustfmt`. The Markdown selection is Git-aware, so ignored files stay
untouched and untracked non-ignored files are formatted. `make typecheck`
type-checks without building via `cargo check`. `make audit` derives the Rust
workspace root with `cargo metadata`, logs workspace member manifests, and runs
`cargo audit` once from the workspace root. PR CI skips `make audit` and the
audit-only setup when `github.actor` is `dependabot[bot]`; that keeps
whole-lockfile advisories from blocking unrelated Dependabot PRs while human
PRs retain the audit gate. The compensating control is
`.github/workflows/audit.yml`, which runs weekly and can also be triggered
manually. `make coverage` uses `cargo llvm-cov` with `lld`.

A scheduled `.github/workflows/mutation-testing.yml` workflow also runs
`cargo-mutants` via the shared reusable workflow, daily and on manual dispatch.
It is informational and does not gate pull requests. Dependabot keeps its
pinned reusable-workflow SHA current. See the user guide's "Scheduled Mutation
Testing" section for behaviour, and promote surviving mutants into new tests.

## Tooling

### Polonius borrow checker

This project relies on the Polonius alpha analysis, which is the default on the
dated nightly pinned in `rust-toolchain.toml` (2026-08-06 or later), so no
compiler flag is involved. An overridden `RUSTFLAGS` keeps the default unless
it explicitly selects another checker, such as `-Zpolonius=off`. See
[the Polonius policy](polonius.md) for the borrow-centric API and audit-tag
conventions.

Generated CI and coverage workflows pass `-D warnings` through the shared
`setup-rust` action's `rustflags` input in every configuration, and coverage
overrides repeat it alongside their `lld` linker flag. The application release
workflow selects the same dated nightly as development, so tagged source that
needs the borrow-checker analysis releases unchanged; the nightly development
flags are still cleared. Library renders do not include `release.yml`. The
pinned revision must expose the `rustflags` input; contract tests assert these
inputs and combined flags.

Development builds use the platform LLVM backend. On Linux targets,
`.cargo/config.toml` configures clang to link with `mold` so debug builds link
quickly. Coverage generation uses `lld` because LLVM coverage tooling expects
LLVM-compatible linker behaviour.

### Build tools and effective flags

`make check-rust-toolchain` verifies the pinned toolchain and its required
components without installing anything. `make install-build-tools` installs the
pinned `mold` release, verified against `tools/mold/SHA256SUMS`, and the pinned
nightly toolchain. `make check-build-tools` and `make check-coverage-tools` are
read-only: they report missing tools and never install. Both install targets
require `rustup`; `make install-build-tools` also needs `curl`, `tar`, and
`sha256sum` on Linux, where it downloads and verifies the pinned `mold` archive.

The development flags live in two places. `.cargo/config.toml` supplies
`-Zthreads=8` to bare Cargo commands, and the Makefile composes the same values
into `DEV_RUST_FLAGS` for its recipes. Cargo selects one `rustflags` source
rather than merging them, so the Linux `cfg` table repeats every flag as well
as the `mold` link argument, and an assigned `RUSTFLAGS` environment variable
replaces all of them. Coverage, Whitaker, and release therefore use their own
composed routes and omit the threading default. The release route clears
`RUSTFLAGS`: a project that enables the borrow-checker analysis releases on its
dated nightly, and every other project uses stable Cargo, which cannot parse
nightly-only flags.

Rendered CI installs `rust-analyzer` with `rustup component add rust-analyzer`
after the toolchain is available, so editors and agents use the same pinned
compiler as the build.

### Workflow contracts

`make test-workflow-contracts` runs the pinned shared CV-005 checker over the
repository. The selection and output policy live in `.github/cv005.toml`, which
Copier renders from the repository answer. The checker runs through
`uv tool run` from the shared-actions revision pinned in the Makefile, so do
not copy the rules into this repository. `make all` includes the target; run it
directly after changing a workflow.

Rendered `ci.yml` declares a workflow-level concurrency group keyed on the
workflow and the pull-request number, falling back to the run ID, with
`cancel-in-progress` bound to the pull-request event. Keep the group and the
cancellation condition intact when editing the workflow: superseded
pull-request runs are cancelled, while a dispatch is never cancelled while it
runs. Each dispatch has a group of its own, so a newer dispatch never replaces
an older pending one. `actionlint` and the workflow contracts cover the shape;
no test pins the block's text.

Install `clang`, `lld`, `mold`, `python3`, and `cargo-audit` before running the
full generated workflow locally on Linux.

## Maintaining the evidence ledger

The [evidence ledger](contracts/evidence-ledger.json) is the normative record
of pins, evidence items, classified claims, and capabilities for the Flock
profiles; the [Flock compatibility profiles](flock-profiles.md) narrative
explains them in prose and does not repeat ledger rows. The `evidence_ledger`
integration test target checks the ledger's consistency and is run by
`make test`.

### Claim classes and statuses

Each claim has one of five classes: `known-rule`, a rule stated by upstream
material that was read, checked, observed, declared, or documented directly;
`assumption`, a condition not established by the cited evidence; `open-gap`, a
required element upstream does not yet answer, which blocks every capability
that needs it; `unsupported`, an explicit exclusion from the profile; or
`murder-policy`, a Murder decision rather than upstream knowledge. A
capability's required claims are the claims of its listed elements that apply
to its profile and are not `unsupported`. Its status is `blocked` if any
required claim is an `open-gap`, otherwise `assumption-dependent` if any is an
`assumption`, and otherwise `rules-recorded`; no status means "supported".

### Profile lifecycle

Each profile carries a lifecycle, `candidate` or `frozen`, and a revision
number. While a profile is a candidate, claims may be reclassified as evidence
arrives, raising the revision. Pins never change under an existing profile
identifier. Once a profile is frozen, any change to a rule requires a new
profile identifier. Both profiles are candidates. The reader remains at
revision 2. The authoring profile advances to revision 3 with E-J35 for key and
value formatting in `CL-DELTA-EXPORT`.

### Consistency checks

The target at `tests/evidence_ledger.rs` parses the committed ledger into a
typed model and checks six invariants:

- `INV-refs`: identifiers are unique; evidence subjects and reporters, claim
  profiles and evidence references, and capability profiles resolve. A section
  subject resolves to a heading, or to a decision item under the decision log,
  in the cited file.
- `INV-pins`: each of the five required roles appears exactly once, with a
  40-digit lower-case hexadecimal git revision or a non-empty package version.
- `INV-evidence`: a `known-rule` cites at least one evidence item with basis
  `upstream-read`, `upstream-checked`, `upstream-observed`,
  `upstream-declared`, or `upstream-documented`; a `murder-policy` cites one
  with basis `murder-decision`.
- `INV-coverage`: the reader profile has a non-`unsupported` claim for each of
  `snapshot`, `delta`, `tuple-key`, `clock`, `tombstone`, and
  `version-summary`; the authoring profile has one for each of `clock`,
  `delta`, and `snapshot`.
- `INV-gaps`: every `open-gap` names a tracker, and each profile it applies to
  has a capability that lists the gap's element.
- `INV-status`: every capability has at least one required claim, and its
  stated status equals the derived status.

The development dependencies `googletest`, `pretty_assertions`, `rstest`,
`serde` with `derive`, and `serde_json` are dev-only and serve this integration
target. Cargo fetches them during `make test`; the crate has no runtime
dependency.

The implementation of the checks lives in `tests/evidence_ledger/checks.rs`.
The same target also checks the status rule, including an exhaustive loop over
all 32 subsets of the five claim classes without adding a property-test
dependency, and seeds faults for each check and each branch of the evidence and
capability rules, showing that the corresponding check reports each fault with
its exact diagnostic.

### Review checklist

The checks cannot establish that a statement is true or supported by its
citation. For every claim, a reviewer who did not write it confirms that:

- the cited passage supports the statement;
- the statement is in original words and copies no upstream text;
- the basis and source kind match the cited row; and
- the class is the weakest the evidence allows.

For the record as a whole, the reviewer also confirms that no licence or route
decision appears, no upstream text was copied, and no pin changed under an
existing profile identifier. The record's findings and dispositions belong in
the pull request that changes the ledger.

## Consumer check

`[package.metadata.df12.consumer]` in `Cargo.toml` declares how the crate is
checked as a new dependant would use it: built from its packaged archive, at
`rust-version`, with freshly resolved dependencies. `consumer/canary.rs` is the
program the check builds and runs. It must use the public API and need no
network, credential or fixture.

The check is the `fresh-consumer` action in `leynos/shared-actions`; its README
describes every key. When a feature is added that enables an optional
dependency, or that holds `dependency/feature`, name it in the default set, in
a feature set or in `internal-features` with a reason.

CI runs the check in `.github/workflows/fresh-consumer.yml`, on every pull
request that changes more than documentation, and weekly, because a
dependency's release can break a consumer with no change here. A failed weekly
run raises an issue. The check is not required for merging.

## Release workflow

Application projects render `.github/workflows/release.yml`. A tag push matching
`v*.*.*` publishes that tag. A manual dispatch builds every matrix leg and
uploads its artefacts but creates no release by default: set the boolean
`dry-run` input to `false` on a tag ref to publish, so a branch dispatch can
never publish even when it asks to. The release job carries that guard
explicitly rather than relying on the trigger alone.

The matrix keeps `fail-fast` disabled so one broken leg does not hide whether
the others build. Linux, Windows, and FreeBSD targets build inside `cross`;
both macOS targets build natively with `cargo` on `macos-15-intel` and
`macos-latest`, because `cross` has no Apple image. Every leg clears the
nightly development flags, and every cross-built Linux leg overrides the
development `clang` configuration: the container has gcc and no clang. The
x86_64 leg links with `cc`, while `aarch64-*` legs use the image's
target-prefixed `aarch64-linux-gnu-gcc` driver, so the override is written per
matrix target because its variable name carries the target. The toolchain
follows the project's borrow-checker mode: a project that enables the analysis
releases on the dated nightly that `rust-toolchain.toml` pins, while every
other project releases on stable with an empty `RUSTFLAGS`. Each artefact gets a
`shasum -a 256` checksum file beside the binary.

## Spelling policy

Markdown uses en-GB-oxendict spelling enforced by the shared
`typos-config-builder` gate. Run `make spelling`.

`typos.toml` is generated output. The gate regenerates it on every run from the
live shared estate dictionary and the `typos.local.toml` overlay, so a word
added to the shared dictionary needs no change here. Because the dictionary is
live, `typos.toml` must never be drift checked in continuous integration. Add
narrow repository-specific identifier, API, proper-name, or fixture exceptions
to `typos.local.toml`; hand-editing `typos.toml` is not supported and any edits
are overwritten on the next run.

### Security audit ignores

Security audit jobs may set `CARGO_AUDIT_IGNORES` for narrowly scoped RustSec
advisories that affect unused or tooling-only dependency paths. Keep each
ignore tied to a documented runtime impact analysis, and remove it when the
affected dependency leaves the graph or the project starts using the advised
runtime path.

## Workflow pins and Dependabot

Dependabot owns the upgrade of GitHub Actions and reusable workflows, including
calls into `leynos/shared-actions`. The generated policy groups shared-action
callers into one pull request and routine GitHub Action minor and patch updates
into another; Cargo minor and patch updates share a pull request, and the pinned
`rust-toolchain` file is tracked as its own ecosystem, checked weekly on
Thursday at 09:00 UTC with no cooldown. Fresh action and Cargo releases cool
down for seven days, and Cargo major updates for fourteen, so a withdrawn or
broken release is not adopted immediately.

Generated projects also render two pull-request automation callers.
`.github/workflows/dependabot-automerge.yml` delegates to the shared
`dependabot-automerge` reusable workflow, passes only the permissions that
workflow needs, and runs for `dependabot[bot]` or an explicit dispatch.
`.github/workflows/delayed-pr-comment.yml` calls the shared reusable delayed
comment workflow, which validates the numeric dispatch inputs and passes every
input to the shell only through the environment. Both call pinned full commit
SHAs.

Contract tests that assert a caller's exact commit SHA create a lockstep
dependency: every time Dependabot opens a bump PR, the test fails until a human
edits the pinned constant to match. That defeats the purpose of automated
dependency updates and turns a routine bump into a manual chore.

Generated projects keep their `setup-rust` pins in CI, coverage-main, and audit
together at one shared full commit SHA. Application projects also include the
release workflow in that set; library projects do not render the release
workflow. Tests check that the references are consistently full-SHA-pinned
without asserting a literal SHA, leaving routine pin bumps to Dependabot.

The narrow `RUSTFLAGS_PASSTHROUGH_REVISION` exception applies only while no
independent capability probe can establish that the shared `setup-rust` action
accepts the required `rustflags` input. In that case, assert the first revision
that provides the capability and document this boundary beside the test. Remove
the literal revision assertion once an independent capability probe is
available.

Contract tests may still verify the *shape* of a reusable-workflow caller. They
must not verify the specific SHA value.

- Do assert the workflow references the correct reusable workflow path.
- Do assert the ref is pinned to a full 40-character commit SHA, not a
  mutable branch such as `main` or `rolling`.
- Do assert the expected `on:` triggers, least-privilege `permissions:`, and
  the inputs the caller relies on.
- Do not hard-code the current SHA value as an expected string. Match it with
  a pattern instead.
- Do not fail a test purely because Dependabot bumped the pinned SHA.

```python
import re

SHA_RE = re.compile(r"^[0-9a-f]{40}$")

def test_uses_pinned_full_sha(caller_step):
    ref = caller_step["uses"].split("@")[-1]
    assert SHA_RE.match(ref), f"expected a 40-hex commit SHA, got {ref!r}"
```

If a workflow's behaviour genuinely depends on a feature only present from a
particular commit onwards, express that as a comment or a changelog note, not
as a test assertion on the SHA string. The sole exception is the
`RUSTFLAGS_PASSTHROUGH_REVISION` boundary above: until an independent probe can
confirm that `setup-rust` supports `rustflags`, document and assert the first
capable revision. Remove that literal revision assertion once the probe exists.

## Running uv through the helper

Every `uv` call in the Makefile goes through `scripts/uv_gate.py`, a copy of
the helper in
[shared-actions](https://github.com/leynos/shared-actions/tree/main/uv_gate),
with one exception, which does not use the helper: the spelling baseline
requires typos-config-builder at a release tag to be called directly. The
helper cleans the environment, uses the global uv cache, runs offline first,
and goes online at most once, only when uv proves a cache entry, a managed
Python or a Git source is missing. The copy is vendored byte for byte and is
never edited in place: the concordat `uv-gate-baseline` rule audits its digest,
so the repository's file-length and scripting-stack conventions do not apply to
it, and Ruff excludes it. A caller's `UV=/path/to/uv` is honoured by putting
that uv's directory on `PATH`, so the executable must be named `uv`. A
Git-sourced tool that is not cached yet needs uv 0.11.28 or newer; with an
older uv, running the tool once with `uvx` warms the cache.
