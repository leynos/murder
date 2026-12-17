# 1.1.1 Record the initial reader profile and its evidence ledger

This ExecPlan (execution plan) is a living document. The sections `Constraints`,
`Tolerances`, `Risks`, `Progress`, `Surprises & discoveries`, `Decision log`,
`Outcomes & retrospective`, `Conformance basis`, and `Verification plan` must
be kept up to date as work proceeds.

Status: DRAFT (expert review in progress; not yet approved)

Branch: `1-1-1-initial-reader-profile-and-evidence-ledger`

Roadmap item: `1.1.1` in `docs/roadmap.md`.

## Purpose / big picture

Murder is a planned native Rust implementation of Flock, the replicated
key-value store that Lody uses for machine and workspace state. Flock is a
conflict-free replicated data type (CRDT): a map from tuple keys to JSON rows
in which the write with the highest clock wins. The repository today holds a
design, a roadmap, four Architecture Decision Records (ADRs), and a template
Rust crate with no dependencies and no Flock code.

Before any codec is written, a maintainer needs one place that answers three
questions. Which upstream versions is Murder measured against? Which Flock
rules are established, which are guesses, and which are deliberately excluded?
What may Murder claim about reading, and separately about authoring? Today the
answers are scattered through `docs/murder-design.md` prose. Nothing stops a
later change from citing a guess as a rule.

After this work, a maintainer can open `docs/reader-profile.md` and read the
initial reader profile, and can open `docs/contracts/evidence-ledger.json` to
find every pin, evidence citation, and claim behind it. Running `make test`
fails if the ledger cites a rule without direct evidence, lets an authoring gap
block a reading capability, omits a required pin, or states a capability status
that its own claims do not justify.

A *profile* is a named, immutable set of rules and exclusions that a
compatibility claim refers to. An *evidence ledger* is the structured record of
the pins, evidence items, and classified claims that justify a profile. A *pin*
is an exact upstream revision or package version. A *claim* is one statement
about Flock behaviour, classified by how well it is established.

This work records evidence. It does not implement a codec, generate fixtures,
choose a licence, or declare any capability supported. The expected honest
outcome is that every wire-dependent reading capability is recorded as blocked,
with the blocking gaps named. Roadmap task 1.1.1 closes when the record exists,
validates, and is reviewed.

## Constraints

- Implementation begins only after the owner approves this plan. Planning
  changes this file only.
- Reading and authoring remain separate compatibility profiles with separate
  identifiers and separate support claims. No authoring gap may block a reading
  capability.
- The record must not invent a wire rule. An element whose rule is not
  established is recorded as an open gap or an assumption, never as a known
  rule.
- The record must not select a licence, decide a source or format route, or
  judge whether evidence is sufficient to distribute a reader. Those belong to
  roadmap task 1.1.2 and to the owner. Licence strings are recorded as
  published facts only.
- Until the owner decides the route in task 1.1.2, do not unpack, disassemble,
  or copy text or code from the `@loro-dev/flock-wasm` package into this
  repository or into scratch notes that feed it. Cite locations and digests
  only. Reading published registry metadata and the already published
  `leynos/lody-docs` findings is permitted.
- A reference fixture is not verified native behaviour. No claim may record
  fixture or native verification in this task, because no corpus exists.
- Streams transport, persistence, and scheduling stay in the host. Nothing in
  this task adds them to Murder. Magitek is not a Murder dependency. Youxia
  integration is out of scope; the record names Youxia only to label task
  numbering.
- `src/` must not change. The validator is test-support code under `tests/`.
  No public API is added.
- Authorized development dependencies, subject to owner approval of decision
  D3: `serde` with `derive`, `serde_json`, `rstest`, `rstest-bdd` and its
  macros crate, `googletest`, and `pretty_assertions`. All are
  `[dev-dependencies]` with caret requirements. No runtime dependency is
  authorized.
- No single code file may exceed 400 lines (`AGENTS.md`). Every module begins
  with a `//!` comment. Every assertion carries a diagnostic message.
- `docs/execplans/define-native-flock-design.md` is a completed historical
  plan and must not be edited. Accepted or proposed ADR decisions change only
  through the amendment process in `docs/documentation-style-guide.md`.
- `typos.toml` is generated and must not be edited by hand.
- Documentation uses en-GB-oxendict spelling, 80-column prose, captioned
  tables, and no first-person prose.
- The roadmap checkbox for 1.1.1 changes only in milestone `EP-M3`, after the
  accepted deliverable and its evidence are complete.

If satisfying the objective requires violating a constraint, stop, record the
conflict in `Decision log`, and escalate.

## Tolerances (exception triggers)

The comparison base is `origin/main` at
`7733f3e0836934d423e9ae04bb4e77f13e21570e`. This ExecPlan file is excluded from
every count. Limits measure net lines (additions minus deletions) and are
enforced independently.

Count with these commands from the repository root:

```sh
git diff --numstat origin/main...HEAD -- . \
  ':(exclude)docs/execplans/1-1-1-initial-reader-profile-and-evidence-ledger.md' \
  ':(exclude)Cargo.lock'
git diff --name-only origin/main...HEAD -- . \
  ':(exclude)docs/execplans/1-1-1-initial-reader-profile-and-evidence-ledger.md' \
  | wc -l
```

Classification is by whole file. Code is everything under `tests/` except
`tests/features/`. Configuration is `Cargo.toml` and `typos.local.toml`.
Documentation is everything under `docs/`, `tests/features/`, and `README.md`;
this includes `docs/contracts/evidence-ledger.json`, which is reference data.
`Cargo.lock` is generated and excluded from line counts but included in the
file count.

- Files: more than 24 changed non-ExecPlan files.
- Code: more than 900 net lines.
- Configuration: more than 30 net lines.
- Documentation: more than 1,800 net lines.
- Interface: any change under `src/`, or any new public item.
- Dependencies: any dependency outside the list in `Constraints`, any runtime
  dependency, or a dependency that needs a second major version of an
  authorized crate.
- Architecture: any need to change the replica boundary, the four-profile
  evidence model in design §2.1, or the fixture manifest schema.
- Evidence: any required pin that cannot be confirmed from a published source,
  or any pin whose published value disagrees with design §2.1.
- Iterations: a gate still failing after three repair attempts.
- Time: a milestone exceeding one working day of effort.
- Ambiguity: a claim whose classification is disputed between two classes
  after reading the cited evidence. Record it as the weaker class and escalate;
  do not pick the stronger class to make progress.

The budgets come from the survey in `Context and orientation`. The estimate is
17 files, about 600 lines of test code, about 12 lines of configuration, and
about 1,300 lines of documentation and reference data. Each limit adds roughly
40 per cent contingency. No comparable historical budget exists: the only
earlier plan, `docs/execplans/define-native-flock-design.md`, set no size
budget and records no revisions.

## Risks

- Risk: the validator is test-only code that checks a handwritten file, so a
  wrong validator could pass a wrong ledger. Severity: medium. Likelihood:
  medium. Mitigation: every invariant has a mutation of a valid ledger that
  must be rejected with one named violation; the status derivation is checked
  exhaustively against a handwritten table.
- Risk: a claim is classified as a known rule on the strength of a
  `leynos/lody-docs` row whose basis is only "Reported". Severity: high.
  Likelihood: medium. Mitigation: `INV-known-needs-direct` rejects it
  mechanically; reviewers read every known rule against its citation.
- Risk: adding development dependencies before task 1.2.1 pre-empts that
  task's dependency policy. Severity: medium. Likelihood: medium. Mitigation:
  decision D3 asks the owner explicitly; the fallback is the documentation-only
  variant in D3.
- Risk: `rstest-bdd` 0.6.0 does not build with the current `rstest` or the
  pinned nightly `nightly-2026-12-10`. Severity: medium. Likelihood: low.
  Mitigation: `EP-M0` probes this before any other work; on failure, escalate
  under the dependency tolerance.
- Risk: the upstream `LodyAI/Lody` repository is not readable from the
  implementer's account, so the Lody pin cannot be re-read directly. Severity:
  low. Likelihood: medium. Mitigation: record the pin with basis inherited from
  `leynos/lody-docs` evidence row E-U0 and say so in the ledger; this is an
  owner-only check, listed below.
- Risk: the published licence of `@loro-dev/flock-wasm` constrains the route
  more than the design anticipated, and an implementer contaminates the
  repository while gathering evidence. Severity: high. Likelihood: low.
  Mitigation: the no-copy constraint above; the fact is surfaced to the owner
  in this plan.
- Risk: strict lints (`expect_used`, `indexing_slicing`, Whitaker function
  shape) reject straightforward test code. Severity: low. Likelihood: high.
  Mitigation: return `Result` from fixtures, use iterators and `get`, keep
  helpers small; never silence a lint without an item-scoped
  `#[expect(..., reason = "...")]`.
- Risk: the narrative and the JSON drift apart.
  Severity: medium. Likelihood: medium. Mitigation: `INV-doc-sync` compares the
  identifier sets.

## Progress

- [x] (2026-12-17) Reconnaissance, upstream evidence check, and initial draft.
- [ ] Expert-panel design review applied.
- [ ] Plan approved by the owner, including decisions D3, D5, and D7.
- [ ] `EP-M0` dependency feasibility probe.
- [ ] `EP-M1` ledger vocabulary and validator, with rejected mutations.
- [ ] `EP-M2` recorded pins, evidence, claims, and reader profile narrative.
- [ ] `EP-M3` documentation closure, roadmap checkbox, and full gates.

## Surprises & discoveries

- Observation: the npm registry publishes `@loro-dev/flock-wasm` 0.5.0 under
  `AGPL-3.0-only`, while `loro-repo` 0.25.0 and `@loro-dev/streams-crdt` 0.20.0
  are `MIT`. Murder's `Cargo.toml` declares `ISC`. Evidence: registry metadata
  read on 2026-12-17 (see `Artefacts and notes`). Impact: none on this task's
  scope, which records facts only. It is a direct input to task 1.1.2 and
  motivates the no-copy constraint.
- Observation: no repository document names the "Streams adapter" that the
  roadmap requires 1.1.1 to pin. Evidence: `leynos/lody-docs` evidence row
  E-U14 identifies the Flock adapter as `dist/flock.js` inside
  `@loro-dev/streams-crdt` 0.20.0. Impact: decision D4 fixes the meaning; the
  ledger records the module path.
- Observation: `docs/murder-design.md` Table 6 cites Youxia's task numbers
  1.1.1, 1.1.2, and 1.1.3, which collide with Murder's own roadmap numbers.
  Evidence: `docs/murder-design.md` §10. Impact: the new record prefixes every
  foreign task number with its repository. Rewording Table 6 is out of scope.
- Observation: `docs/users-guide.md` still describes the template project and
  makes no compatibility statement. Evidence: `docs/users-guide.md` opening
  section. Impact: `EP-M3` adds a short compatibility section only; rewriting
  the guide belongs to task 1.2.1.

## Decision log

- D1. Decision: record the profile as two artefacts, a structured ledger at
  `docs/contracts/evidence-ledger.json` and a narrative at
  `docs/reader-profile.md`. The JSON is normative for pins, evidence, claims,
  and capability status. The narrative explains them and lists every identifier
  once. Rationale: later tasks (1.2.2, 2.1.1, 2.2.1) consume the claims
  mechanically, and a prose-only record cannot be checked for unsourced rules.
  The rejected alternative, one Markdown file, is cheaper but leaves the main
  failure mode, a guess cited as a rule, to reviewer attention alone.
  Date/Author: 2026-12-17, planning agent.
- D2. Decision: use five claim classes: `known-rule`, `assumption`,
  `open-gap`, `unsupported`, and `murder-policy`. Rationale: the roadmap names
  known rules, assumptions, and unsupported cases. An unresolved required
  element is none of those, so `open-gap` keeps it from being filed as an
  assumption. A Murder decision such as rejecting same-key equal-clock
  conflicts is not upstream knowledge, so `murder-policy` keeps it from being
  laundered into a known rule. Date/Author: 2026-12-17, planning agent.
- D3. Decision (needs owner approval): validate the ledger with test-support
  Rust under `tests/evidence_ledger/` and add the development dependencies
  listed in `Constraints`. Rationale: the invariants are structural and finite,
  and the record will be amended by many later tasks. The strongest alternative
  is a documentation-only task with reviewer checks; it avoids adding
  dependencies before task 1.2.1 sets the dependency policy. If the owner
  prefers that, drop `EP-M0` and `EP-M1`, keep the JSON and narrative, and move
  the validator to task 1.2.2, which already owns corpus validation.
  Date/Author: 2026-12-17, planning agent; owner to confirm.
- D4. Decision: "Streams adapter" means the Flock adapter module
  `dist/flock.js` in `@loro-dev/streams-crdt` 0.20.0, together with its exact
  dependency `@loro-dev/streams-client`. The pin records the package version,
  registry integrity digest, and module path. Rationale: `leynos/lody-docs` row
  E-U14 shows this module choosing `exportFile` for snapshots and
  `exportJson(fromVersion)` for updates. Date/Author: 2026-12-17, planning
  agent.
- D5. Decision (needs owner approval): hold the no-copy posture toward
  `@loro-dev/flock-wasm` until task 1.1.2 decides the route. Rationale: it
  preserves every route option at no cost to this task, which needs only
  citations. The owner may relax it. Date/Author: 2026-12-17, planning agent;
  owner to confirm.
- D6. Decision: no Verus proof, no Kani harness, and no `proptest` property
  in this task. See `Formal verification decision`. Rationale: every obligation
  is a finite structural check over one small file, and the one derivation
  function has a domain of eight cases that a table enumerates completely.
  Date/Author: 2026-12-17, planning agent.
- D7. Decision (needs owner approval): record the ledger approach as proposed
  ADR-0005, "Record compatibility claims in a validated evidence ledger".
  Rationale: the claim classes and the rule that a known rule needs directly
  read evidence bind every later task. `AGENTS.md` asks for an ADR when a
  decision is substantive. The owner sets its status. Date/Author: 2026-12-17,
  planning agent; owner to confirm.
- D8. Decision: capability status is derived, not asserted. The ledger states
  a status and the validator rejects it unless it equals the status derived
  from the classes of the claims the capability requires. No status means
  "supported". Rationale: support needs native conformance evidence (design
  obligation V1), which does not exist. Deriving the status isolates which gap
  blocks which capability, as roadmap step 1.1 requires. Date/Author:
  2026-12-17, planning agent.
- D9. Decision: no JSON Schema file for the ledger in this task. Typed
  deserialization that rejects unknown fields is the executable shape contract.
  Rationale: a schema would be a second definition of the same shape with no
  repository gate to check it; the fixture manifest schema was validated only
  ad hoc. Task 1.2.2 may add one when it builds the corpus validator.
  Date/Author: 2026-12-17, planning agent.
- D10. Decision: no `insta` snapshot in this task.
  Rationale: the ledger has one output format, and the JSON file is itself the
  reviewed artefact; `git diff` already shows every claim change. A snapshot of
  a rendering would duplicate it. Date/Author: 2026-12-17, planning agent.
- D11. Decision (review-driven): the validator reports every violation it
  finds, and each mutation test requires exactly the expected violation.
  Rationale: the panel noted that a first-error validator lets one defect mask
  another and lets a mutation be rejected for the wrong reason. Date/Author:
  2026-12-17, expert panel.
- D12. Decision (review-driven): the ledger records the date each pin was
  retrieved and treats pins as immutable. A changed upstream version creates a
  new profile identifier; it never edits an existing one. Rationale: the
  replica boundary defines a format profile as immutable. Date/Author:
  2026-12-17, expert panel.

## Outcomes & retrospective

Not started. Complete at each milestone and before marking the plan `COMPLETE`,
reconciling discoveries with the artefacts in `Conformance basis`.

## Context and orientation

The inspected base is `origin/main` at
`7733f3e0836934d423e9ae04bb4e77f13e21570e`. All paths are relative to the
repository root.

The crate is a template. `src/lib.rs` holds a placeholder `greet()` function.
`tests/stub.rs` holds one disposable test whose header says to delete it once
real tests exist. `Cargo.toml` declares package `murder` 0.1.0, edition 2024,
licence `ISC`, an empty `[dependencies]` table, and no development
dependencies. It denies `clippy::unwrap_used`, `clippy::expect_used`,
`clippy::indexing_slicing`, and `missing_docs`, and forbids `unsafe_code`. The
toolchain is `nightly-2026-12-10` (`rust-toolchain.toml`), which uses the
Polonius borrow checker by default; see `docs/polonius.md`. This task writes no
borrow-sensitive code.

There are no Kani or Verus targets, pin files, or `check-cfg` entries. There
are no feature files, snapshots, or fixtures under `tests/`.

The relevant documents are these.

- `docs/roadmap.md` defines task 1.1.1 and its dependants. Tasks 1.2.1, 1.2.2,
  1.3.1, and 2.1.1 require 1.1.1 directly. Task 1.1.2 requires 1.1.1 and owns
  the source or format route and the licence decision.
- `docs/murder-design.md` §2.1 states the current pins and the four evidence
  profiles (wire, library, consumer, deployment). §2.2 lists the unresolved
  gaps. §4 states the data model. §7 covers authoring. §9 names validation
  obligations V1 to V10. §11 lists open decisions.
- `docs/contracts/replica-boundary.md` defines "format profile" as an
  immutable identifier for the recovered key, clock, snapshot, delta, and
  version-summary rules, including unsupported cases. §6 lists the initial
  consumer contract and its exclusions.
- `docs/contracts/fixture-manifest.schema.json` and
  `docs/contracts/fixture-manifest.example.json` describe corpus provenance.
  The example uses `profileId` `lody-flock-0.5.0-reader-candidate`, status
  `planned`, and no cases.
- `docs/adrs/adr-0001` to `adr-0004` are proposed ADRs. ADR-0004 sequences the
  reader before authoring.
- `docs/documentation-style-guide.md` governs ADR format, tables, captions,
  and the contents index. `docs/repository-layout.md` describes directories but
  omits `docs/contracts/` and `docs/execplans/`.

The pinned upstream evidence is `leynos/lody-docs` at
`fce1be8092f7db763598e986fc96288fe94302c8`, directory `docs/flock-protocol/`.
Its evidence index (`evidence.md`) gives each cited source an identifier such
as E-U14 and a basis: "Read" (lines read directly), "Checked" (reported, then
read to confirm), or "Reported" (not independently re-read). It states that the
upstream Flock repositories were not publicly readable, so statements about
upstream libraries come from the published npm packages. The documents to read
during implementation are `README.md`, `data-model.md`, `replication.md`,
`observations.md`, `evidence.md`, and `formal-model.md` at that revision.

The gates, all Makefile targets, are these. `make check-fmt` checks Rust and
Markdown formatting. `make lint` runs YAML, workflow, and shell linters, then
`cargo doc`, Clippy, and Whitaker with warnings denied. `make typecheck` runs
`cargo check`. `make test` runs nextest when available, then doctests.
`make test-ui` runs `tests/compile_*.rs` targets and is a no-op today.
`make test-workflow-contracts` runs the pinned CV-005 checker.
`make markdownlint` runs `markdownlint-cli2` and then `make spelling`.
`make nixie` validates Mermaid diagrams. `make fmt` applies formatting. There
is no `make kani`, `make verus`, or other proof target. `make spelling` and
`make test-workflow-contracts` fetch pinned tools over the network.
`make spelling` enumerates files with `git ls-files`, so new files must be
staged before its result can be trusted.

Continuous integration (`.github/workflows/ci.yml`) runs `make check-fmt`,
Markdown lint, `make test-workflow-contracts`, `make spelling`, `make lint`,
`make test-ui`, and a coverage action that executes the tests. It does not run
`make nixie` or `make typecheck`, so those are local gates only.

Relevant skills for the implementer: `execplans`, `rust-router`,
`rust-unit-testing`, `rust-errors`, `rust-verification`, `nextest`,
`arch-decision-records`, `arch-supply-chain`, `en-gb-oxendict`, `firecrawl-mcp`
for upstream pages, and `codegraph-mcp` for code navigation. The `kani` and
`verus` skills were loaded during planning and are not needed; see D6.
Reference guides: `docs/rust-testing-with-rstest-fixtures.md`,
`docs/reliable-testing-in-rust-via-dependency-injection.md`, and
`docs/rust-doctest-dry-guide.md`. This task reads no environment variable and
adds no doctest.

Budget survey: the new test target needs a typed model, a validator, a status
derivation, a mutation table, and behaviour steps, each a file well under 400
lines. The ledger needs about five pins, 30 evidence items, 45 claims, and 11
capabilities. Five existing documents need short additions.

## Conformance basis

Upstream artefacts, all at base revision `7733f3e`:

- `docs/roadmap.md`, task 1.1.1 and step 1.1.
- `docs/murder-design.md`, §§1, 2, 4, 7, 9, and 11. Status: proposed.
- `docs/contracts/replica-boundary.md`, §§1 and 6. Status: proposed.
- ADR-0001 and ADR-0004. Status: proposed.
- `docs/documentation-style-guide.md` and `AGENTS.md`.

There is no Terms of Reference document.

Requirements derived from them:

- `REQ-pins`: the record pins Lody, `lody-docs`, Flock, `loro-repo`, and the
  Streams adapter (roadmap 1.1.1).
- `REQ-elements`: the record enumerates required snapshots, deltas, keys,
  clocks, and version summaries (roadmap 1.1.1), and tombstones (design §4.1).
- `REQ-classes`: the record distinguishes known rules, assumptions, and
  unsupported cases (roadmap 1.1.1).
- `REQ-separate-claims`: reading and authoring have separate support claims
  (roadmap 1.1.1; ADR-0004).
- `REQ-isolate-gaps`: each gap is tied to the capabilities it blocks (roadmap
  step 1.1).
- `REQ-no-invention`: no wire rule is invented and no licence is selected
  (roadmap phase 1 preamble; design §2.2).
- `REQ-fixture-vs-native`: reference fixtures stay distinct from verified
  native behaviour (design §2.1 Table 1; replica boundary §6).
- `REQ-immutable-profile`: a profile identifier is immutable (replica boundary
  §1).

Observed gaps in the base tree:

- `GAP-adapter-unnamed`: the Streams adapter is not identified.
- `GAP-no-integrity`: package pins carry versions but no digests.
- `GAP-licence-facts`: no published licence is recorded for any pin.
- `GAP-claims-unclassified`: rules, guesses, and exclusions are mixed in prose.
- `GAP-authoring-claim`: no authoring profile identifier or claim exists.

Trace:

```plaintext
REQ-pins, GAP-adapter-unnamed, GAP-no-integrity, GAP-licence-facts
  -> EP-M2 -> INV-pins-complete, INV-manifest-agreement, host check H1-H3
REQ-elements -> EP-M2 -> INV-element-coverage
REQ-classes, REQ-no-invention, GAP-claims-unclassified
  -> EP-M1, EP-M2 -> INV-known-needs-direct, INV-refs-resolve
REQ-separate-claims, GAP-authoring-claim
  -> EP-M1, EP-M2 -> INV-profile-separation
REQ-isolate-gaps -> EP-M1, EP-M2 -> INV-gap-attached, INV-status-derived
REQ-fixture-vs-native -> EP-M1 -> INV-no-premature-verification
REQ-immutable-profile -> EP-M2, EP-M3 -> ADR-0005 and developers' guide rule
```

## Verification plan

### Abstract model

A ledger is a tuple of five finite sets.

- Profiles: each has an identifier and a kind, `reader` or `authoring`.
- Pins: each has a role, a kind (`git-revision` or `npm-package`), a name, a
  revision or version, an integrity digest for packages, a published licence
  string, a retrieval date, and evidence references.
- Evidence items: each has an identifier, the pin it comes from, a locator,
  an optional upstream identifier such as E-U14, and a basis: `read`, `checked`,
  `reported`, `registry-metadata`, or `murder-decision`.
- Claims: each has an identifier, an element (`snapshot`, `delta`,
  `tuple-key`, `clock`, `tombstone`, `version-summary`, `merge`, or `scope`), a
  non-empty set of profile kinds it applies to, a class from D2, a statement,
  evidence references, and a verification level: `none`, `reference-fixture`, or
  `native-conformance`, with fixture case references when not `none`.
- Capabilities: each has an identifier, one profile kind, a non-empty list of
  required claims, and a stated status.

The status derivation is a total function from the set of classes present among
a capability's required claims to a status:

```plaintext
derive(classes) =
  blocked               if open-gap is present
  assumption-dependent  if no open-gap and assumption is present
  evidence-complete     otherwise (only known-rule and murder-policy present)
```

An `unsupported` claim is an exclusion of a profile. It is never a requirement.
Malformed input, an unknown field, or an unknown enumeration value fails
deserialization and is reported as a shape violation.

### Invariants and lemmas

- `INV-pins-complete`: the roles `lody`, `lody-docs`, `flock`, `loro-repo`,
  and `streams-adapter` each appear exactly once. A git pin has a 40-digit
  hexadecimal revision. A package pin has a version and a `sha512` integrity
  digest. Every pin has a retrieval date and a published licence string or the
  explicit value `not-published`. Establishes `REQ-pins`.
- `INV-refs-resolve`: identifiers are unique within their set, and every
  reference from evidence to pin, claim to evidence, and capability to claim
  resolves.
- `INV-known-needs-direct`: a `known-rule` claim cites at least one evidence
  item whose basis is `read` or `checked`. A `murder-policy` claim cites at
  least one item whose basis is `murder-decision`. Neither may rest on
  `reported` or `registry-metadata` alone. Establishes `REQ-classes` and
  `REQ-no-invention`.
- `INV-element-coverage`: for the reader profile, each of `snapshot`, `delta`,
  `tuple-key`, `clock`, `tombstone`, and `version-summary` has at least one
  claim that is not `unsupported`. For the authoring profile, `clock`, `delta`,
  and `snapshot` each have at least one claim. Establishes `REQ-elements`.
- `INV-profile-separation`: exactly one reader profile and one authoring
  profile exist, with different identifiers. A capability requires only claims
  that apply to its own profile kind. Establishes `REQ-separate-claims`.
- `INV-gap-attached`: every `open-gap` claim is required by at least one
  capability. Establishes `REQ-isolate-gaps`.
- `INV-status-derived`: no capability requires an `unsupported` claim, and
  each stated status equals `derive` applied to its required claims' classes.
- `INV-no-premature-verification`: a claim whose verification is not `none`
  names at least one fixture case that exists in
  `docs/contracts/fixture-manifest.example.json`. Because that manifest has no
  cases, every claim in this task has verification `none`. Establishes
  `REQ-fixture-vs-native`.
- `INV-manifest-agreement`: the reader profile identifier, the two revisions,
  and the three package versions equal those in the fixture manifest example.
- `INV-doc-sync`: the set of pin, evidence, claim, and capability identifiers
  in `docs/reader-profile.md` equals the set in the ledger.
- `L-derive-total`: `derive` returns a status for every non-empty combination
  of the three requirement classes.
- `L-derive-monotone`: adding an `open-gap` to any combination yields
  `blocked`, and adding an `assumption` never yields `evidence-complete`.

### Axioms (trusted, not verified here)

- `AXIOM-lody-docs-accurate`: a `leynos/lody-docs` row with basis "Read" or
  "Checked" describes the cited upstream lines correctly. This task does not
  re-read upstream package contents; see D5. Every known rule depends on it.
- `AXIOM-registry-metadata`: `registry.npmjs.org` reports the true integrity
  digest and licence field of a published version. Host check H2 compares the
  digest with the downloaded archive; the licence field is recorded as
  published, not as legal advice.
- `AXIOM-git-immutable`: a 40-digit commit identifier names fixed content.
- `AXIOM-serde`: `serde_json` deserialization with unknown fields denied
  rejects a document that does not match the typed model.

### Methods per obligation

- Obligation: `L-derive-total` and `L-derive-monotone`.
  Method: exhaustive parameterized `rstest` table. Rationale: the domain is the
  seven non-empty subsets of three classes; a table covers all of it, so
  sampling or a prover adds nothing. Domain: all seven subsets, plus the empty
  list, which must be a violation. Artefact: `tests/evidence_ledger/status.rs`.
  Evidence: `cargo nextest run --test evidence_ledger status::` shows eight
  cases passing. Red first: the function returns `evidence-complete`
  unconditionally and four cases fail. Non-vacuity: each status appears as an
  expected value at least twice; the expected column is written by hand from
  the model above, not computed.
- Obligation: each `INV-` invariant except `INV-doc-sync`.
  Method: parameterized mutation table over a minimal valid ledger built by an
  `rstest` fixture, plus one positive case. Rationale: each invariant is a
  finite structural predicate; the meaningful failure is the validator missing
  a defect, which a seeded defect exposes. Domain: at least one mutation for
  every violation variant, including a duplicate identifier, a dangling
  reference in each of the three directions, a missing role, a duplicated role,
  a malformed revision, a known rule with only `reported` evidence, a known
  rule with no evidence, a policy with no decision evidence, a missing element
  for each profile, a reader capability requiring an authoring-only claim, an
  unattached gap, an `unsupported` requirement, a wrong stated status, and a
  claimed fixture verification. Artefact: `tests/evidence_ledger/mutations.rs`.
  Evidence: `cargo nextest run --test evidence_ledger mutations::` passes. Red
  first: the validator returns no violations and every mutation case fails.
  Non-vacuity: the unmutated fixture validates with zero violations, so each
  failure is caused by its mutation. Each case asserts the exact violation
  variant and the offending identifier, and that no other violation is reported
  (D11).
- Obligation: the committed ledger satisfies every invariant.
  Method: behavioural scenario and a direct test over the real file, embedded
  with `include_str!`. Rationale: this is the externally observable promise of
  the task. Domain: the one committed file. Artefact:
  `tests/features/evidence_ledger.feature` and
  `tests/evidence_ledger/steps.rs`. Evidence: `make test` passes. Red first:
  the scenario fails because the file does not exist, then because it is empty
  of pins. Non-vacuity: a companion test asserts the committed ledger has five
  pins, at least one claim in each of the five classes, at least one `blocked`
  capability, and both profiles. For every `known-rule` claim in the committed
  ledger, a loop removes its evidence and requires `INV-known-needs-direct` to
  fire for that claim, which shows the rule is exercised by real content.
- Obligation: `INV-manifest-agreement`.
  Method: direct test comparing the two embedded JSON files. Artefact:
  `tests/evidence_ledger/agreement.rs`. Evidence: passes; a mutation of the
  fixture's package version is rejected. Non-vacuity: the mutation case.
- Obligation: `INV-doc-sync`.
  Method: direct test extracting identifiers from the embedded Markdown by
  their fixed prefixes and comparing sets with `pretty_assertions`. Artefact:
  `tests/evidence_ledger/agreement.rs`. Evidence: passes; removing one
  identifier row from a copy of the narrative text in the test produces a named
  difference. Non-vacuity: the test asserts the extracted set is non-empty and
  has the same size as the ledger's identifier set.

Residual gap: the validator cannot tell whether a statement is true or whether
a citation supports it. That is a review obligation, listed in
`Validation and acceptance`.

### Formal verification decision

No Verus proof, Kani harness, or property test is planned (D6). Verus is
warranted for properties over unbounded domains, such as merge convergence for
any number of entries; that obligation is design V2 and belongs to roadmap task
2.1.2, not here. This task introduces one piece of contractual logic, `derive`,
whose whole domain is seven cases. An exhaustive table is a complete check of
it, and a proof would restate the definition. The structural invariants range
over one committed file, not over a space of inputs. Kani would explore the
same finite structure at higher cost and would need heap-collection bounds for
no added guarantee. A `proptest` generator would need an independent oracle for
validity, which would be a second copy of the validator.

Because no proof milestone exists, no Verus or Kani command is an acceptance
criterion. If implementation reveals an invariant over an unbounded domain,
return to this section before continuing.

### Suggested BDD features

Proposed path: `tests/features/evidence_ledger.feature`, run by `rstest-bdd`
inside the `evidence_ledger` test target through `make test`.

```gherkin
Feature: Evidence ledger for the initial reader profile
  Maintainers rely on the ledger to know what Murder may claim.

  Scenario: The recorded ledger is admissible
    Given the committed evidence ledger
    When the ledger is validated
    Then no violation is reported
    And the reader and authoring profiles have different identifiers

  Scenario: A rule without direct evidence is rejected
    Given a valid ledger
    And a known rule whose only evidence was reported but not read
    When the ledger is validated
    Then the violation names that rule as lacking direct evidence

  Scenario: An authoring gap cannot block reading
    Given a valid ledger
    And a reading capability that requires the local clock allocation gap
    When the ledger is validated
    Then the violation names that capability as crossing profiles

  Scenario: A capability cannot overstate its evidence
    Given a valid ledger
    And a capability that requires an open gap but states evidence-complete
    When the ledger is validated
    Then the violation reports the derived status as blocked

  Scenario: A missing pin is rejected
    Given a valid ledger without the Streams adapter pin
    When the ledger is validated
    Then the violation names the missing role
```

The first scenario traces to every requirement and `EP-M2`. The others trace to
`REQ-classes`, `REQ-separate-claims`, `REQ-isolate-gaps`, and `REQ-pins`, and to
`EP-M1`.

## Plan of work

### `EP-M0` dependency feasibility probe

Question: do the authorized development dependencies build together on
`nightly-2026-12-10` under the repository lints? Add them to
`[dev-dependencies]` with `cargo add --dev`, using caret requirements at the
versions current on the day. Versions observed on crates.io on 2026-12-17 were
`rstest` 0.29.1, `rstest-bdd` 0.6.0, `googletest` 0.14.4, `pretty_assertions`
1.4.1, and `serde_json` 1.0.157; confirm each and resolve `serde` and the
`rstest-bdd` macros crate the same way. Run `make typecheck`. Go if it passes.
If it fails for a version conflict, stop under the dependency tolerance. The
manifest change is retained and committed as a checkpoint.

### `EP-M1` ledger vocabulary and validator

Assigned: `REQ-classes`, `REQ-separate-claims`, `REQ-isolate-gaps`,
`REQ-fixture-vs-native`; decisions D2, D8, D9, D11.

First run `git fetch --all --prune` and `adr-serial-sweep --repository .`, then
write `docs/adrs/adr-0005-validated-evidence-ledger.md` with status `Proposed`,
following the ADR template in `docs/documentation-style-guide.md`. It records
D1, D2, D8, and D12 and the rejected prose-only alternative.

Create the test target as a directory, `tests/evidence_ledger/main.rs`, with
these modules. `model.rs` holds the typed ledger with unknown fields denied.
`status.rs` holds `derive_status` and its table. `validate.rs` holds
`validate`, one small function per invariant, and the `LedgerViolation` enum.
`mutations.rs` holds the valid-ledger fixture and the mutation table.
`steps.rs` holds the behaviour steps. Add
`tests/features/evidence_ledger.feature` with the four negative scenarios.
Delete `tests/stub.rs`, as its own header instructs.

Work test-first. Write the status table and see four cases fail against a
constant implementation; implement `derive_status`. Write the mutation table
and see every case fail against an empty validator; implement one invariant at
a time until each passes. Then refactor for the Whitaker function-shape lints.

### `EP-M2` recorded ledger and reader profile

Assigned: `REQ-pins`, `REQ-elements`, `REQ-no-invention`,
`REQ-immutable-profile`; every `GAP-`; decisions D1, D4, D5, D12.

Add the first scenario and the committed-ledger tests, and see them fail because
`docs/contracts/evidence-ledger.json` is absent. Then write the ledger.

Record the two profiles: `lody-flock-0.5.0-reader-candidate` and
`lody-flock-0.5.0-authoring-unqualified`. Record the five pins from
`Artefacts and notes`, after host checks H1 to H3 confirm them. Record one
evidence item for each `leynos/lody-docs` row relied upon, copying its
identifier and basis exactly, and one for each design section that states a
Murder policy.

Derive the claims by reading the pinned `leynos/lody-docs` Flock documents and
design §§2.2, 4, 5, and 7. The seed inventory below is provisional; the
evidence decides each class.

- Expected known rules: the clock triple and its comparison order; per-key
  last-writer-wins merge; a tombstone is distinct from JSON `null`; deleting an
  absent key is a no-op; `version()` and `inclusiveVersion()` and their
  difference; snapshots are produced by `exportFile` and updates by
  `exportJson(fromVersion)`; neither version summary proves coverage (the
  clock-20 and clock-10 witness).
- Expected open gaps for reading: tuple key encoding and ordering; binary
  snapshot grammar; JSON delta edge cases; number and clock ranges; peer
  identifier comparison; which metadata the profile must preserve; which party
  owns compression.
- Expected open gaps for authoring only: the local clock allocation rule and
  its cases; JSON delta export; binary snapshot export.
- Expected assumptions: local writes outrank superseded entries; findings
  derived from package reading hold for a running service.
- Expected Murder policies: reject or quarantine differing same-key
  equal-clock entries; infer no prohibition on different keys sharing a clock.
- Expected unsupported cases: the `:meta` store representation; schedule and
  collaboration index families; protected or encrypted envelopes; the local
  peer protocol; tombstone collection; remote mutation by an observer.

Record the reader capabilities from replica boundary §6: snapshot import, delta
import, merge, exact-key and prefix reads, tombstone reads, version summaries,
and bounded changes. Record the authoring capabilities: clock allocation, delta
export, snapshot export, and publication. State each status as the validator
derives it.

Write `docs/reader-profile.md`. It gives the status and date, defines the terms
and the five classes, states the two profiles and what each may claim today,
lists pins, evidence, claims, and capabilities in captioned tables keyed by
identifier, labels Youxia task numbers with their repository, and states
plainly that licence facts are inputs to roadmap task 1.1.2.

### `EP-M3` documentation and delivery closure

Update `docs/murder-design.md` §2.1 to name the Streams adapter and link the
profile and ledger, and §11 to reference ADR-0005; add ADR-0005 to the header
list. Add both new documents and the ADR to `docs/contents.md`. Add
`docs/contracts/`, `docs/execplans/`, and `tests/evidence_ledger/` to
`docs/repository-layout.md`. Add a "Maintaining the evidence ledger" section to
`docs/developers-guide.md`: the classes, the invariant list, the rule that a
changed pin creates a new profile identifier, the reuse policy for the
validator, and the statement that no proof tooling applies. Add a short
"Compatibility claims" section to `docs/users-guide.md` stating that no Flock
capability is supported yet and linking the profile. Add a pointer in
`docs/contracts/replica-boundary.md` §6 only if the owner accepts the wording
as a non-semantic cross-reference.

Search for stale claims with the codegraph documentation search for "pinned",
"profile", and "0.5.0", excluding the completed plan
`docs/execplans/define-native-flock-design.md`. Run all gates. Tick roadmap
task 1.1.1. Update this plan's living sections and set its status.

## Milestones and plateaus

- `EP-M0`: dependencies resolve and `make typecheck` passes. Requirements:
  none. Evidence: the `make typecheck` log. Conformance: no `src/` change; no
  runtime dependency. Recovery: `git revert` the checkpoint. Remaining:
  everything. Compatibility decision: none.
- `EP-M1`: a validator exists and rejects every seeded defect; no real ledger
  yet. Requirements: `REQ-classes`, `REQ-separate-claims`, `REQ-isolate-gaps`,
  `REQ-fixture-vs-native`. Evidence: status and mutation tables pass; four
  negative scenarios pass. Conformance: design §2.1 profile model unchanged; no
  public interface; ADR-0005 proposed, not accepted. Recovery: the milestone is
  additive under `tests/` and `docs/adrs/`; revert its commits. Remaining: real
  content. Compatibility decision: none.
- `EP-M2`: the ledger and narrative exist and validate. Requirements:
  `REQ-pins`, `REQ-elements`, `REQ-no-invention`, `REQ-immutable-profile`.
  Evidence: `make test` passes with the committed-ledger scenario; host checks
  H1 to H3 recorded. Conformance: no invented rule; no licence decision; no
  `@loro-dev/flock-wasm` content copied; pins equal design §2.1. Recovery:
  revert the data commits; the validator remains valid. Remaining: index and
  guide updates. Compatibility decision: none.
- `EP-M3`: documents are indexed and consistent; the roadmap box is ticked.
  Requirements: all. Evidence: every gate log; the pull request's required
  checks. Conformance: trace links current; ADR status set by the owner.
  Recovery: revert the closure commit; the roadmap box returns to unchecked.
  Remaining: none for 1.1.1. Compatibility decision: none.

No compatibility layer is introduced. Nothing here has a consumer.

## Concrete steps

Run everything from the repository root with `set -o pipefail`. Logs go to
`/tmp/<action>-murder-1-1-1-initial-reader-profile-and-evidence-ledger.out`.

```plaintext
EP-M0
  cargo add --dev serde --features derive   (and the other authorized crates)
  make typecheck 2>&1 | tee /tmp/typecheck-murder-...out   -> exit 0

EP-M1
  Red:   cargo nextest run --test evidence_ledger status::
         -> 4 of 8 cases fail: expected blocked or assumption-dependent
  Green: same command -> 8 passed
  Red:   cargo nextest run --test evidence_ledger mutations::
         -> every mutation case fails: expected one violation, found none
  Green: same command -> all passed
  Refactor: make lint -> exit 0

EP-M2
  Red:   cargo nextest run --test evidence_ledger
         -> committed-ledger scenario fails: file missing, then five pins
            expected
  Green: same command -> all passed
```

Gate sequence at each milestone, run one at a time and in this order, delegated
to the `scrutineer` agent where available:

```sh
make check-fmt
make lint
make typecheck
make test
make test-ui
make test-workflow-contracts
make markdownlint
make nixie
```

Each must exit 0. `make test-ui` reports an intentional no-op. Stage new files
before `make markdownlint` so that spelling sees them. Run `make fmt` after any
Markdown edit and before `make check-fmt`.

Commit after each change. Checkpoint commits end with `[skip ci]` as the last
body line. The commit completing each of `EP-M1`, `EP-M2`, and `EP-M3` omits it
so that pull-request checks run. Push after every commit over SSH.

Host or owner checks, which need network access or credentials and are not
repository gates:

- H1. Confirm the `leynos/lody-docs` pin. The command must print the same
  identifier:

  ```sh
  gh api repos/leynos/lody-docs/commits/fce1be8092f7db763598e986fc96288fe94302c8 --jq .sha
  ```

- H2. For each of the three packages, confirm the registry digest against the
  archive without unpacking it:

  ```sh
  mkdir -p /tmp/murder-pins && cd /tmp/murder-pins
  curl -fsS https://registry.npmjs.org/<name>/<version> | jq -r '.dist.integrity, .license'
  curl -fsSLO "$(curl -fsS https://registry.npmjs.org/<name>/<version> | jq -r .dist.tarball)"
  openssl dgst -sha512 -binary <archive>.tgz | base64 -w0
  ```

  The last line, prefixed with `sha512-`, must equal `.dist.integrity`. Delete
  `/tmp/murder-pins` afterwards.
- H3. Owner only, if the account can read `LodyAI/Lody`: confirm that
  `pnpm-workspace.yaml` at `61bd9701a5ed6899a9f42787df682acfc3fd7d4b` pins the
  three package versions. If it cannot be read, the ledger records the Lody
  pin's basis as inherited from row E-U0 and says so.

## Validation and acceptance

Done means the following, observable by a reviewer.

- Tests: `make test` exits 0. The `evidence_ledger` target contains the status
  table, the mutation table, the agreement tests, and five scenarios. Each
  failed before its implementation, with the transcript recorded in
  `Artefacts and notes`.
- Verification: every `INV-` and `L-` obligation is discharged by its artefact
  above. No obligation relies on Verus or Kani.
- Lint and type checks: `make check-fmt`, `make lint`, `make typecheck`,
  `make test-ui`, `make test-workflow-contracts`, `make markdownlint`, and
  `make nixie` exit 0.
- Review, which no tool can replace: a reviewer reads each `known-rule` claim
  against its cited `leynos/lody-docs` passage and confirms the citation
  supports the statement; confirms no licence decision or route decision
  appears; and confirms nothing was copied from `@loro-dev/flock-wasm`.
- Roadmap acceptance: opening `docs/reader-profile.md` shows five pins, the
  six required elements with a class for each claim, and two profiles with
  separate claims. Task 1.1.1 is ticked.
- Performance and security: no runtime code changes, so neither applies beyond
  `make lint` and the existing audit job.

"Green" for the pull request means its required checks pass, read with
`gh pr view --json mergeStateStatus`, not the combined commit status.

## Idempotence and recovery

Every step is additive and repeatable. `cargo add` is idempotent for a crate
already present. The ledger and narrative are plain files; rewriting them is
safe. Host checks write only under `/tmp/murder-pins`, which is deleted
afterwards. To abandon the work, revert the branch's commits; nothing outside
the repository changes. If a gate fails, read its log under `/tmp` before
rerunning it, fix, and rerun only that gate and those after it.

## Artefacts and notes

Observations obtained during planning on 2026-12-17. They are inputs to verify,
not accepted evidence.

```plaintext
leynos/lody-docs  fce1be8092f7db763598e986fc96288fe94302c8
  docs/flock-protocol/README.md: Lody at 61bd9701a (14 November 2026);
  @loro-dev/flock-wasm 0.5.0; loro-repo 0.25.0; @loro-dev/streams-crdt 0.20.0
  evidence.md E-U0: pnpm-workspace.yaml lines 29, 34, 57 (basis Read)
  evidence.md E-U14: streams-crdt dist/flock.js lines 109-124, snapshot by
    exportFile, updates by exportJson(fromVersion) (basis Read)

registry.npmjs.org (read through a scraping service; re-verify with H2)
  @loro-dev/flock-wasm 0.5.0    licence AGPL-3.0-only
    sha512-gfjAXSd/OewCCH1wVnOhmFdXD40p0ZPGHfGW/tIxBvqO+qcvtdH37QTYWi4PQdKXMHHH7jfGXX4Oitguf+0pkg==
  loro-repo 0.25.0              licence MIT
    sha512-oVFBdLEbHTGG/Wa+iiFs9r+BbhqCH0PETPJOGEGjEEFsOI3uQFiJQYdOUUvzXPniUf7x+SQEW7KI/N3ZhyBYeQ==
  @loro-dev/streams-crdt 0.20.0 licence MIT; depends on
    @loro-dev/streams-client 0.12.2
    sha512-FZ7LbZwE/9BwWW94ADyKvc3SnBVFjroXsxOhfhiV8uU1RS9QISA589s591++ZaIGzCJoi8PTu3ZYGTSGL9JZNw==
```

Tooling fallbacks recorded during planning: the `codegraph-mcp`, `kani`,
`rust-router`, `verus`, and `execplans` skills all loaded. The crate has two
source files and no call graph worth querying, so exploration was mostly
reading known documentation paths.

## Interfaces and dependencies

No public interface changes. The following test-support items must exist in the
`evidence_ledger` test target at the end of `EP-M1`.

```rust
/// Classification of one claim about Flock behaviour.
pub(crate) enum ClaimClass { KnownRule, Assumption, OpenGap, Unsupported, MurderPolicy }

/// Evidence status of a capability, derived from its required claims.
pub(crate) enum CapabilityStatus { Blocked, AssumptionDependent, EvidenceComplete }

/// Derives a capability's status from the classes of its required claims.
/// Returns `None` for an empty list or one containing `Unsupported`.
pub(crate) fn derive_status(classes: &[ClaimClass]) -> Option<CapabilityStatus>;

/// Returns every invariant violation in `ledger`; empty when admissible.
pub(crate) fn validate(ledger: &Ledger, manifest: &Manifest) -> Vec<LedgerViolation>;
```

`LedgerViolation` is an enum with one variant per invariant, each carrying the
offending identifier. It derives `Debug`, `PartialEq`, and `Eq`; it needs no
`Display`, because nothing but tests consumes it.

Reuse policy: these items belong to the `evidence_ledger` test target and are
not shared. When roadmap task 1.2.2 needs ledger checks for its mandatory case
inventory, promote the model and validator under the abstraction policy in
`AGENTS.md`; do not copy them. Files are embedded with `include_str!`, so no
filesystem crate is needed.

Dependencies, all development-only with caret requirements: `serde` (feature
`derive`), `serde_json`, `rstest`, `rstest-bdd`, its macros crate,
`googletest`, and `pretty_assertions`. Not used: `insta` (D10), `proptest`,
Kani, and Verus (D6), `thiserror`, `cap-std`, and any JSON Schema crate (D9).

## Out of scope, and what the owner alone decides

Out of scope: the source or format route, the licence decision, and the
sufficiency judgement (task 1.1.2); the build spine and dependency policy
(1.2.1); corpus validation (1.2.2); the oracle and fixtures (1.2.3); any codec,
model, or policy code; Youxia integration; rewording design Table 6; rewriting
the template users' guide.

The owner alone decides or runs: approval of this plan; D3 (dependencies now,
or the documentation-only variant); D5 (the no-copy posture); D7 and the status
of ADR-0005; host check H3; whether Murder's declared `ISC` licence stands
given the published `AGPL-3.0-only` licence of the reference package, which is
task 1.1.2; and marking the draft pull request ready.

## Revision note

- 2026-12-17: initial draft from reconnaissance of the base tree and the
  pinned upstream evidence.
- 2026-12-17: expert-panel review applied. Added D11 and D12, the
  exact-violation requirement for mutation tests, the pin retrieval date, and
  the immutability rule. No milestone order or scope changed.
