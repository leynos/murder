# 1.1.1 Record the initial reader profile and its evidence ledger

This ExecPlan (execution plan) is a living document. The sections `Constraints`,
`Tolerances`, `Risks`, `Progress`, `Surprises & discoveries`, `Decision log`,
`Outcomes & retrospective`, `Conformance basis`, and `Verification plan` must
be kept up to date as work proceeds.

Status: DRAFT (expert-panel review applied; awaiting owner approval)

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
rules are documented, which are guesses, and which are deliberately excluded?
What may Murder claim about reading, and separately about authoring? Today the
answers are scattered through `docs/murder-design.md` prose. Nothing stops a
later change from citing a guess as a rule.

After this work, a maintainer can open `docs/flock-profiles.md` and read the
initial reader profile and the separate authoring profile, and can open
`docs/contracts/evidence-ledger.json` to find every pin, evidence citation, and
claim behind them. Running `make test` fails if the ledger is structurally
unsound: a rule with no directly read citation, a capability whose stated
status its own claims do not justify, a missing or altered pin, or a narrative
table that disagrees with the ledger.

The tests check structure. They cannot check that a statement is true or that a
citation supports it. Those remain review obligations, with a checklist in
`Validation and acceptance`.

A *profile* is a named set of rules and exclusions that a compatibility claim
refers to. Both profiles here are wire profiles in the sense of design §2.1
Table 1; library, consumer, and deployment evidence are out of scope. An
*evidence ledger* is the structured record of the pins, evidence items, and
classified claims that justify a profile. A *pin* is an exact upstream revision
or package version. A *claim* is one statement about Flock behaviour,
classified by how well it is established.

This work records evidence. It does not implement a codec, generate fixtures,
choose a licence, or declare any capability supported. The expected honest
outcome is that every wire-dependent reading capability is recorded as blocked,
with the blocking gaps named. Roadmap task 1.1.1 closes when the record exists,
validates, and is reviewed.

## Constraints

- Implementation begins only after the owner approves this plan and answers
  the decisions listed under "What the owner alone decides". Planning changes
  this file only.
- Murder implements Flock natively, as a binary built from Rust source in
  this repository. It does not wrap, link, translate, or depend on upstream
  Flock code, and never on code published under `AGPL-3.0-only`. The owner
  stated this on 2026-12-17 (D17). No claim, capability, or route recorded here
  may assume otherwise.
- Reading and authoring remain separate compatibility profiles with separate
  identifiers and separate support claims.
- The record must not invent a wire rule. An element whose rule is not
  documented is recorded as an open gap or an assumption, never as a known rule.
- The record must not select a licence, decide a source or format route, or
  judge whether evidence is sufficient to distribute a reader. Those belong to
  roadmap task 1.1.2 and to the owner. Licence strings are recorded as
  published facts only.
- Evidence rules, set by the owner on 2026-12-17 (D19):
  - `leynos/lody-docs` may be read and used.
  - Lody code may be used as a correctness oracle: it may be run, and its
    inputs and outputs observed and compared.
  - Lody code must not be looked at. This plan applies the same rule to the
    packages Lody runs, including `@loro-dev/flock-wasm`: no reading,
    unpacking, disassembling, or browsing of their contents, whether from a
    repository, an archive, or a content delivery network such as unpkg or
    jsDelivr. Do not follow the source links in the `leynos/lody-docs`
    evidence index.
  - Write every claim statement in the implementer's own words. Do not
    transcribe upstream text that `leynos/lody-docs` quotes.
  - Cite locations, identifiers, and digests only. Public API names such as
    `exportFile` are identifiers and may be used. Published registry metadata
    may be read.
  - This task runs no oracle. Building and running one belongs to roadmap
    task 1.2.3.
  - If upstream text is found in a commit, stop at once and escalate. A revert
    leaves it in history; rewriting pushed history is the owner's decision.
- The ledger holds no verification results. A reference fixture is not
  verified native behaviour, and neither exists yet. Later manifests and
  conformance reports refer to claim identifiers; the ledger does not refer to
  them.
- Streams transport, persistence, and scheduling stay in the host. Nothing in
  this task adds them to Murder. Magitek is not a Murder dependency. Youxia
  integration is out of scope; the record names Youxia only to label task
  numbering.
- `src/` must not change. Any validator is test-support code under `tests/`.
  No public API is added.
- Dependencies are authorized only as the owner selects in decision D3. Every
  option is `[dev-dependencies]` with caret requirements. No runtime dependency
  is authorized.
- No single code file may exceed 400 lines (`AGENTS.md`). Every module begins
  with a `//!` comment. Every assertion carries a diagnostic message.
- `docs/execplans/define-native-flock-design.md` is a completed historical
  plan and must not be edited. ADR decisions change only through the amendment
  process in `docs/documentation-style-guide.md`.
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

Classification is by whole file. Code is everything under `tests/` except
`tests/features/`. Configuration is `Cargo.toml` and `typos.local.toml`.
Documentation is everything else, which includes
`docs/contracts/evidence-ledger.json` as reference data. `Cargo.lock` is
generated: it is excluded from line counts and included in the file count.

Count with this command from the repository root:

```sh
plan=docs/execplans/1-1-1-initial-reader-profile-and-evidence-ledger.md
git diff --numstat origin/main...HEAD -- . ":(exclude)$plan" | awk '
  $3 == "Cargo.lock" { files++; next }
  $3 ~ /^tests\/features\// { doc += $1 - $2; files++; next }
  $3 ~ /^tests\// { code += $1 - $2; files++; next }
  $3 == "Cargo.toml" || $3 == "typos.local.toml" { cfg += $1 - $2; files++; next }
  { doc += $1 - $2; files++ }
  END { printf "files=%d code=%d config=%d docs=%d\n", files, code, cfg, doc }'
```

Limits under option A of decision D3:

- Files: more than 28 changed non-ExecPlan files.
- Code: more than 1,300 net lines.
- Configuration: more than 30 net lines.
- Documentation: more than 2,200 net lines.

Under option B, the code limit is 1,000. Under option C, the code limit is 0,
the configuration limit is 0, and the file limit is 12.

- Interface: any change under `src/`, or any new public item.
- Dependencies: any dependency outside the option the owner selects, any
  runtime dependency, or a second major version of a selected crate.
- Architecture: any need to change the replica boundary, the four-profile
  evidence model in design §2.1, or the fixture manifest schema.
- Evidence: any required pin that cannot be confirmed from a published source,
  or any pin whose published value disagrees with design §2.1.
- Vocabulary: any claim that fits none of the five classes, or any capability
  that fits none of the elements. Stop before bending the vocabulary.
- Iterations: a gate still failing after three repair attempts.
- Ambiguity: a claim whose classification is disputed between two classes
  after reading the cited evidence. Record it as the weaker class and escalate;
  do not pick the stronger class to make progress.

The estimate under option A is 22 files, about 950 lines of test code, about 12
lines of configuration, and about 1,600 lines of documentation and reference
data, of which the ledger is about 800. Each limit adds roughly 35 per cent
contingency. The first draft estimated 17 files and 600 code lines; two
reviewers independently counted 20 to 23 files and 900 to 1,200 lines, and the
estimate was raised before approval. No comparable historical budget exists:
the only earlier plan, `docs/execplans/define-native-flock-design.md`, set no
size budget.

## Risks

- Risk: a codec is later built on a `known-rule` that upstream documentation
  stated but the implementation does not follow. `leynos/lody-docs` rows E-U1
  to E-U6 cite the package README, and row E-U3 records a README that appears
  to contradict itself on local overwrite. Severity: high. Likelihood: medium.
  Mitigation: every evidence item records a source kind; the narrative marks
  each known rule that rests on documentation alone; the status vocabulary has
  no value meaning "supported"; decision D13 asks the owner whether
  documentation alone suffices.
- Risk: a validator that is test-only code passes a wrong ledger. Coverage
  reports and the mutation-testing workflow both target `src/`, so neither
  examines it. Severity: medium. Likelihood: medium. Mitigation: every
  invariant has a seeded defect that must produce an exact expected set of
  violations; the committed-ledger test asserts a handwritten expected status
  for every capability; the validator is promoted for reuse no later than task
  1.2.2.
- Risk: adding development dependencies before task 1.2.1 pre-empts that
  task's dependency policy, and widens `make audit`. Severity: medium.
  Likelihood: medium. Mitigation: decision D3 puts three options to the owner;
  `make audit` is a milestone gate.
- Risk: the selected crates do not build or lint cleanly on
  `nightly-2026-12-10`. `clippy::panic_in_result_fn` and `expect_used` are
  denied, and `allow-expect-in-tests` does not cover helpers. Severity: medium.
  Likelihood: medium. Mitigation: the `EP-P0` probe runs a throwaway scenario
  through `make lint` and `make test` before other work.
- Risk: the Lody pin and the package digests cannot be cross-checked against
  Lody's own lockfile, because Lody code must not be looked at. Severity: low.
  Likelihood: certain. Mitigation: the Lody pin's basis is recorded as
  inherited from `leynos/lody-docs` row E-U0, and the ledger says so; the
  oracle in task 1.2.3 pins its own lockfile.
- Risk: evidence gathering contaminates the repository with text from a
  package published under `AGPL-3.0-only`. Severity: high. Likelihood: low.
  Mitigation: the evidence rules, the stop-and-escalate rule, and the review
  checklist.
- Risk: the narrative and the JSON drift apart.
  Severity: medium. Likelihood: high without a check. Mitigation:
  `INV-doc-sync` compares identifier and class or status pairs, not identifiers
  alone.
- Risk: the vocabulary is fixed before the evidence is read and then does not
  fit. Severity: medium. Likelihood: medium. Mitigation: `EP-M1` drafts the
  ledger from the evidence first; the validator and the ADR follow it.

## Progress

- [x] (2026-12-17) Reconnaissance, upstream evidence check, and initial draft.
- [x] (2026-12-17) Expert-panel design review received and applied.
- [ ] Plan approved by the owner, with decisions D3, D7, D13, and D15.
- [ ] `EP-P0` dependency and lint feasibility probe (options A and B only).
- [ ] `EP-M1` recorded pins, evidence, claims, and profile narrative.
- [ ] `EP-M2` ledger validator with rejected defects (options A and B only).
- [ ] `EP-M3` decision record, documentation closure, and roadmap checkbox.

## Surprises & discoveries

- Observation: the npm registry publishes `@loro-dev/flock-wasm` 0.5.0 under
  `AGPL-3.0-only`, while `loro-repo` 0.25.0 and `@loro-dev/streams-crdt` 0.20.0
  are `MIT`. Murder's `Cargo.toml` declares `ISC`. Evidence: registry metadata
  read on 2026-12-17 (see `Artefacts and notes`). Impact: none on this task's
  scope, which records facts only. It is a direct input to task 1.1.2 and
  motivates the evidence rules.
- Observation: `leynos/lody-docs` publishes no licence, and its evidence index
  quotes short passages from the `@loro-dev/flock-wasm` README. Evidence: panel
  reviewer's read of the repository at the pin. Impact: decision D14 records
  the owner's answer; the evidence rules forbid transcribing those quotations.
- Observation: no repository document names the "Streams adapter" that the
  roadmap requires 1.1.1 to pin. Evidence: `leynos/lody-docs` evidence row
  E-U14 identifies the Flock adapter as `dist/flock.js` inside
  `@loro-dev/streams-crdt` 0.20.0. Impact: decision D4 fixes the meaning.
- Observation: `docs/murder-design.md` Table 6 cites Youxia's task numbers
  1.1.1, 1.1.2, and 1.1.3, which collide with Murder's own roadmap numbers.
  Evidence: `docs/murder-design.md` §10. Impact: the new record prefixes every
  foreign task number with its repository. Rewording Table 6 is out of scope.
- Observation: `docs/users-guide.md` still describes the template project and
  makes no compatibility statement. Evidence: `docs/users-guide.md` opening
  section. Impact: `EP-M3` adds a short compatibility section only.
- Observation: the first push of this branch travelled over HTTPS, because the
  session injects `GIT_CONFIG_*` rules that rewrite SSH URLs. Evidence: the
  push output named an HTTPS remote. Impact: pushes must use an environment
  with those variables removed.

## Decision log

- D1. Decision: record the profiles as two artefacts, a structured ledger at
  `docs/contracts/evidence-ledger.json` and a narrative at
  `docs/flock-profiles.md`. The JSON is normative. The narrative explains it
  and repeats each identifier with its class or status. Rationale: later tasks
  cite claims by identifier, and a prose-only record cannot be checked for
  unsourced rules. The panel examined a Markdown-only record, TOML, a JSON
  Schema without code, and extending the fixture manifest. It rejected each:
  the manifest records per-corpus provenance, not per-profile claims, and JSON
  matches `docs/contracts/` precedent. Date/Author: 2026-12-17, planning agent;
  confirmed by the panel.
- D2. Decision: use five claim classes: `known-rule`, `assumption`,
  `open-gap`, `unsupported`, and `murder-policy`. Rationale: the roadmap names
  known rules, assumptions, and unsupported cases. An unresolved required
  element is none of those, so `open-gap` keeps it from being filed as an
  assumption. A Murder decision is not upstream knowledge, so `murder-policy`
  keeps it from being laundered into a known rule. The panel judged five to be
  right. Date/Author: 2026-12-17, planning agent; confirmed by the panel.
- D3. Decision (owner must choose): how the ledger is validated in this task.
  - Option A, as the task brief requests: a test-support validator with
    `serde`, `serde_json`, `rstest`, `rstest-bdd` and its macros crate,
    `googletest`, and `pretty_assertions`.
  - Option B, slim: the same validator with `serde`, `serde_json`, and
    `rstest` only, and no feature file.
  - Option C, documentation-only: the ledger, the narrative, and a reviewer
    checklist now; the validator is built in task 1.2.2 after task 1.2.1 sets
    the dependency policy.

  Rationale: the brief asks for `rstest`, `rstest-bdd`, `googletest`, and
  `pretty_assertions` where applicable, which is option A. The panel's
  alternatives reviewer recommended option C as the default: it does not
  pre-empt task 1.2.1, avoids writing a validator that is then moved, and tests
  the vocabulary against real evidence first. Its cost is that until task
  1.2.2, referential integrity and the direct-evidence rule rest on review
  alone, and the only expected editor in that window is task 1.1.2. The
  planning agent's recommendation is option A, because the ledger's main
  failure mode is silent and the checks are cheap; option B is acceptable if
  dependency count matters more than behavioural scenarios. The milestones
  below state what each option removes. Date/Author: 2026-12-17, planning agent
  and panel; owner to choose.
- D4. Decision: "Streams adapter" means the Flock adapter module
  `dist/flock.js` in `@loro-dev/streams-crdt` 0.20.0. Its pin records the
  package version, the registry integrity digest, and the module path. The
  package's exact dependency `@loro-dev/streams-client` is recorded as an
  auxiliary pin, outside the five required roles. Rationale: `leynos/lody-docs`
  row E-U14 shows this module choosing the snapshot and update export calls.
  Date/Author: 2026-12-17, planning agent; model corrected after review.
- D5. Decision (superseded by D19): hold a no-copy rule until task 1.1.2
  records the route. Rationale: it preserves every route option at no cost to
  this task. The panel tightened it to forbid transcribing quotations and
  browsing package contents through content delivery networks. Date/Author:
  2026-12-17, planning agent and panel; owner to confirm.
- D6. Decision: no Verus proof, no Kani harness, and no `proptest` property
  in this task. See `Formal verification decision`. Rationale: every obligation
  is a finite structural check over one small file, and the one derivation
  function has 15 valid cases that a table enumerates completely. The panel
  agreed this is proportionate. Date/Author: 2026-12-17, planning agent;
  confirmed by the panel.
- D7. Decision (needs owner approval): record the ledger approach as proposed
  ADR-0005, "Record compatibility claims in a validated evidence ledger",
  written last, in `EP-M3`, once the vocabulary has met the evidence.
  Rationale: the claim classes, the lifecycle rule, and the field table bind
  every later task, and `AGENTS.md` asks for an ADR when a decision is
  substantive. One reviewer asked whether a fifth proposed ADR is warranted
  before the ledger has had an amendment; the owner decides. Under option C the
  title drops "validated". Date/Author: 2026-12-17, planning agent; owner to
  confirm.
- D8. Decision: capability status is derived, and so is the list of claims a
  capability depends on. A capability names elements. Its required claims are
  every claim of those elements that applies to its profile and is not
  `unsupported`. The ledger states a status, and the check rejects it unless it
  equals the derived one. The statuses are `blocked`, `assumption-dependent`,
  and `rules-recorded`. None means "supported". Rationale: the first draft let
  an author hand-pick required claims, which moves the unsupported assertion
  into the list. The panel also judged the earlier name `evidence-complete` to
  read as "supported". Date/Author: 2026-12-17, panel.
- D9. Decision: no JSON Schema file for the ledger. The shape contract is a
  field table in ADR-0005 and, under options A and B, typed deserialization
  that rejects unknown fields. The ledger carries `ledgerVersion`. Rationale: a
  schema would be a second definition with no repository gate. The panel
  required the version marker and a shape definition that readers outside the
  test module can see. Date/Author: 2026-12-17, planning agent and panel.
- D10. Decision: no `insta` snapshot.
  Rationale: the ledger has one output format, and the JSON file is itself the
  reviewed artefact; `git diff` already shows every claim change. Date/Author:
  2026-12-17, planning agent.
- D11. Decision: the validator reports every violation, and each seeded
  defect asserts the exact expected set of violations, which may hold more than
  one. Rationale: removing a pin also dangles its evidence references.
  Demanding exactly one violation would force a contorted fixture or a
  short-circuiting validator. Date/Author: 2026-12-17, panel.
- D12. Decision: pins, claims, and capabilities bind to profile identifiers.
  Each profile carries a lifecycle, `candidate` or `frozen`, and a revision
  number. While a profile is `candidate`, its claims may be reclassified as
  evidence arrives, and each amendment raises the revision. Its pins never
  change: a different upstream version needs a new profile identifier. Once
  `frozen`, any rule change needs a new identifier. Freezing belongs to the
  task that qualifies the profile, not to this one. Rationale: the replica
  boundary makes a format profile immutable, yet tasks 1.1.2 and 1.2.3 must
  turn open gaps into rules. The first draft's model could not hold a second
  profile and did not say which edits keep an identifier. Date/Author:
  2026-12-17, panel.
- D13. Decision (owner must confirm): a `known-rule` means "stated by cited
  upstream material that was read directly". It does not mean confirmed by
  executed behaviour. Each evidence item records its source kind, and the
  narrative marks known rules that rest on documentation alone. Rationale: the
  roadmap's term is "known rules", and almost all available evidence is
  documentation or package reading. The stricter alternative forbids
  `known-rule` on documentation alone, which would leave the class nearly empty
  until the oracle exists in task 1.2.3. Date/Author: 2026-12-17, panel; owner
  to confirm.
- D14. Decision (resolved): findings in `leynos/lody-docs` may be paraphrased
  and cited in this repository. Rationale: the owner confirmed on 2026-12-17
  that the copyright in `leynos/lody-docs` belongs to the owner, except for
  upstream code snippets it quotes. No licence file is needed for this use,
  because both repositories have the same copyright holder. The exception
  matters: quoted upstream material inside `leynos/lody-docs` stays under the
  evidence rules. The owner also authorized adding a CC0 dedication there if
  needed; none was pushed, and any such dedication must exclude the quoted
  upstream material. Date/Author: 2026-12-17, owner.
- D15. Decision: the workspace metadata store (`<workspaceId>:meta`) is
  recorded as `unsupported` in both profiles, with a statement that its
  representation is unresolved and belongs to consumer qualification.
  Rationale: design §5.2 and §11 leave it open and outside the initial Flock
  reader. Recording it as an open gap would block reading capabilities it does
  not affect. A reviewer queried this; the owner may overrule. Date/Author:
  2026-12-17, planning agent.
- D16. Decision: task 1.1.2 may amend the candidate ledger, reclassifying
  claims and raising the revision. Its route and licence decision live in its
  own record, which cites claim identifiers. Rationale: the panel noted the
  first draft gave task 1.1.2 no write path. Date/Author: 2026-12-17, panel.

- D17. Decision (owner direction): Murder is a native Rust implementation
  built from its own source. Wrapping or depending on upstream Flock code is
  excluded, and `AGPL-3.0-only` code is excluded outright. Rationale: the owner
  stated this on 2026-12-17 after planning found that the npm package describes
  itself as bindings for an upstream Rust library whose source is not publicly
  readable. This narrows task 1.1.2 to recording an independent format route;
  obtaining or wrapping the upstream library is not an option for it to weigh.
  Date/Author: 2026-12-17, owner.
- D18. Decision: each open gap that upstream documentation must close cites
  its `leynos/lody-docs` issue. The ledger's `open-gap` claims carry an
  optional tracker reference for this. Rationale: the owner asked for gaps in
  `leynos/lody-docs` to be raised as issues, and seven were filed on
  2026-12-17; see `Artefacts and notes`. A gap with a tracker is still a gap
  and still blocks its capabilities. Date/Author: 2026-12-17, owner and
  planning agent.

- D19. Decision (owner ground rules): `leynos/lody-docs` may be used; Lody
  code may be used as a correctness oracle; Lody code must not be looked at.
  Rationale: the owner set these on 2026-12-17. They replace the provisional
  no-copy rule of D5 with a clean-room rule: knowledge of Flock reaches Murder
  through `leynos/lody-docs` and through observed oracle behaviour only. The
  plan reads "Lody code" as including the packages Lody runs, which is the
  stricter reading; the owner may relax it. Host check H3, which read Lody's
  lockfile, was removed. Date/Author: 2026-12-17, owner.

Panel verdict, 2026-12-17: revise. The data shape was judged sound. The model,
the status table, the evidence rules, the host checks, the milestone order, and
the budgets needed rework, and the dependency question had to be put to the
owner. This revision applies those findings.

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
`clippy::indexing_slicing`, `clippy::panic_in_result_fn`, and `missing_docs`,
and forbids `unsafe_code`. The toolchain is `nightly-2026-12-10`
(`rust-toolchain.toml`), which uses the Polonius borrow checker by default; see
`docs/polonius.md`. This task writes no borrow-sensitive code.

There are no Kani or Verus targets, pin files, or `check-cfg` entries. There
are no feature files, snapshots, or fixtures under `tests/`.

The relevant documents are these.

- `docs/roadmap.md` defines task 1.1.1 and its dependants. Tasks 1.2.1, 1.2.2,
  1.3.1, and 2.1.1 require 1.1.1 directly. Task 1.1.2 requires 1.1.1 and owns
  the source or format route and the licence decision. No task is ticked, and
  none of 1.1.1's deliverables exists in the tree.
- `docs/murder-design.md` §2.1 states the current pins and four evidence
  profiles: wire, library, consumer, and deployment. §2.2 lists the unresolved
  gaps. §4 states the data model. §7 covers authoring. §9 names validation
  obligations V1 to V10. §11 lists open decisions.
- `docs/contracts/replica-boundary.md` §1 defines "format profile" as an
  immutable identifier for the recovered key, clock, snapshot, delta, and
  version-summary rules, including unsupported cases. §6 lists the initial
  consumer contract: binary snapshot import, JSON delta import, merge, tuple
  and prefix reads, tombstones, both version summaries, bounded changes, and
  typed failure.
- `docs/contracts/fixture-manifest.schema.json` and
  `docs/contracts/fixture-manifest.example.json` describe corpus provenance.
  The example uses `profileId` `lody-flock-0.5.0-reader-candidate`, status
  `planned`, and no cases.
- `docs/adrs/adr-0001` to `adr-0004` are proposed ADRs. ADR-0004 sequences the
  reader before authoring.
- `docs/documentation-style-guide.md` governs ADR format, tables, captions,
  and the contents index. `docs/repository-layout.md` describes directories but
  omits `docs/contracts/` and `docs/execplans/`, and still names
  `tests/stub.rs`.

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
`make test-workflow-contracts` runs the pinned CV-005 checker. `make audit` runs
`cargo audit`. `make markdownlint` runs `markdownlint-cli2` and then
`make spelling`. `make nixie` validates Mermaid diagrams. `make fmt` applies
formatting. There is no `make kani`, `make verus`, or other proof target.
`make spelling` enumerates files with `git ls-files`, so new files must be
staged before its result can be trusted.

Continuous integration (`.github/workflows/ci.yml`) triggers on pull requests
only. It runs `make check-fmt`, Markdown lint, `make test-workflow-contracts`,
`make spelling`, `make audit`, `make lint`, `make test-ui`, and a coverage
action that executes the tests. It does not run `make nixie` or
`make typecheck`, so those are local gates only. Coverage and the
mutation-testing workflow examine `src/`, not `tests/`.

Relevant skills for the implementer: `execplans`, `rust-router`,
`rust-unit-testing`, `rust-errors`, `rust-verification`, `nextest`,
`arch-decision-records`, `arch-supply-chain`, `en-gb-oxendict`, `firecrawl-mcp`
for upstream pages, and `codegraph-mcp` for code navigation. The `kani` and
`verus` skills were loaded during planning and are not needed; see D6.
Reference guides: `docs/rust-testing-with-rstest-fixtures.md`,
`docs/reliable-testing-in-rust-via-dependency-injection.md`, and
`docs/rust-doctest-dry-guide.md`. This task reads no environment variable and
adds no doctest.

Budget survey: the ledger needs six pins, about 30 evidence items, about 45
claims, and 12 capabilities. The narrative mirrors about 90 identifiers. Under
options A and B the test target needs a typed model, a derivation, about ten
invariant functions, a defect table of more than twenty cases, and agreement
tests. Six existing documents need short additions.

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
- `REQ-provenance`: source, format, and licence evidence is pinned for each
  element, so task 1.1.2 can separate claims by the package they derive from
  (design §2.2).

Observed gaps in the base tree:

- `GAP-adapter-unnamed`: the Streams adapter is not identified.
- `GAP-no-integrity`: package pins carry versions but no digests.
- `GAP-licence-facts`: no published licence is recorded for any pin.
- `GAP-claims-unclassified`: rules, guesses, and exclusions are mixed in prose.
- `GAP-authoring-claim`: no authoring profile identifier or claim exists.

Trace:

```plaintext
REQ-pins, GAP-adapter-unnamed, GAP-no-integrity, GAP-licence-facts
  -> EP-M1 -> host checks H1-H2; EP-M2 -> INV-pins-complete, INV-pins-fixed
REQ-elements -> EP-M1 -> EP-M2 INV-element-coverage
REQ-classes, REQ-no-invention, GAP-claims-unclassified
  -> EP-M1 review checklist; EP-M2 INV-known-needs-direct, INV-refs-resolve
REQ-separate-claims, GAP-authoring-claim
  -> EP-M1 -> EP-M2 INV-profile-separation
REQ-isolate-gaps -> EP-M1 -> EP-M2 INV-gap-attached, INV-status-derived
REQ-provenance -> EP-M1 -> EP-M2 INV-refs-resolve (subject and reporter pins)
REQ-fixture-vs-native -> EP-M1 narrative banner; no verification field (D8)
REQ-immutable-profile -> EP-M2 INV-pins-fixed; EP-M3 ADR-0005 lifecycle rule
```

Under option C, each `EP-M2` item above is discharged by the review checklist
and deferred as an executable check to roadmap task 1.2.2.

## Verification plan

### Abstract model

A ledger has a version number and five finite sets. Keys use camelCase, as the
fixture manifest does.

- Profiles: each has an identifier, a kind (`reader` or `authoring`), a
  lifecycle (`candidate` or `frozen`), and a revision number.
- Pins: each has a role, the profile identifiers it serves, a kind
  (`git-revision` or `npm-package`), a name, a revision or version, an optional
  module path, an integrity digest for packages, a published licence string or
  `not-published`, and a retrieval date. The required roles are `lody`,
  `lody-docs`, `flock`, `loro-repo`, and `streams-adapter`. Auxiliary roles,
  such as `streams-client`, are allowed.
- Evidence items: each has an identifier, a subject (a pin role, or a path and
  revision in this repository for a Murder decision), an optional reporter pin
  (`lody-docs` when the item is one of its rows), a locator, an optional
  upstream identifier such as E-U14, a basis, and a source kind. The bases are
  `upstream-read`, `upstream-checked`, `upstream-reported`,
  `registry-metadata`, and `murder-decision`. The source kinds are
  `documentation`, `type-declaration`, `implementation-source`,
  `executed-behaviour`, `registry-metadata`, and `murder-design`.
- Claims: each has an identifier, an element, a non-empty set of profile
  identifiers, a class from D2, a statement, and evidence references. An
  `open-gap` that applies to both a reader and an authoring profile also
  carries a justification, and any `open-gap` may carry a tracker reference.
  The elements are `snapshot`, `delta`, `tuple-key`, `clock`, `tombstone`,
  `version-summary`, `merge`, `value`, `change`, `failure`, and `scope`.
- Capabilities: each has an identifier, one profile identifier, a non-empty
  list of elements, and a stated status.

A capability's required claims are derived: every claim whose element is in the
capability's list, that applies to the capability's profile, and whose class is
not `unsupported`.

The status derivation ranks the four requirement classes and takes the worst:

```plaintext
derive(classes) =
  blocked               if open-gap is present
  assumption-dependent  else if assumption is present
  rules-recorded        else (only known-rule and murder-policy present)
```

It is defined on non-empty sets of the four classes `known-rule`,
`murder-policy`, `assumption`, and `open-gap`. A capability with no required
claim is a violation, not a status. An `unsupported` claim is an exclusion of a
profile and never a requirement. Malformed input, an unknown field, or an
unknown enumeration value fails deserialization and is a shape violation.

### Invariants and lemmas

- `INV-pins-complete`: for each profile, the five required roles each appear
  exactly once among the pins serving it. A git pin has a 40-digit hexadecimal
  revision. A package pin has a version and a `sha512` integrity digest. Every
  pin has a retrieval date and a licence value.
- `INV-pins-fixed`: for each profile identifier, the pin tuples of name and
  revision, or name, version, and digest, equal a table hard-coded in the test.
  Changing a pin without a new identifier therefore fails.
- `INV-refs-resolve`: identifiers are unique within their set, and every
  reference resolves: pin to profile, evidence to subject and reporter pin,
  claim to profile and evidence, capability to profile.
- `INV-known-needs-direct`: a `known-rule` cites at least one evidence item
  with basis `upstream-read` or `upstream-checked`. A `murder-policy` cites at
  least one item with basis `murder-decision`. Neither may rest on
  `upstream-reported` or `registry-metadata` alone.
- `INV-element-coverage`: for each reader profile, each of `snapshot`,
  `delta`, `tuple-key`, `clock`, `tombstone`, and `version-summary` has at
  least one claim that is not `unsupported`. For each authoring profile,
  `clock`, `delta`, and `snapshot` each have at least one.
- `INV-profile-separation`: at least one profile of each kind exists. No claim
  applies to profiles of both kinds unless it is not an `open-gap` or it
  carries a justification. No capability's elements make it depend on a claim
  that does not apply to its profile; this holds by construction and is
  asserted on the derived list.
- `INV-gap-attached`: for every `open-gap` and every profile it applies to, at
  least one capability of that profile lists the gap's element.
- `INV-status-derived`: every capability has at least one required claim, and
  its stated status equals `derive` of their classes.
- `INV-manifest-agreement`: the reader profile identifier, the two revisions,
  and the three package versions in
  `docs/contracts/fixture-manifest.example.json` equal the ledger's. The ledger
  is authoritative.
- `INV-doc-sync`: the set of identifier and class pairs for claims, identifier
  and status pairs for capabilities, and identifiers for pins and evidence, as
  read from the tables in `docs/flock-profiles.md`, equals the same set read
  from the ledger.
- `L-derive-total`: `derive` returns a status for all 15 non-empty subsets of
  the four requirement classes.
- `L-derive-monotone`: adding `open-gap` to any subset yields `blocked`, and
  adding `assumption` never yields `rules-recorded`.

### Axioms (trusted, not verified here)

- `AXIOM-lody-docs-accurate`: a `leynos/lody-docs` row with basis "Read" or
  "Checked" describes the cited upstream lines correctly. This task does not
  re-read package contents. Every known rule depends on this axiom, and on the
  cited source being authoritative; see D13.
- `AXIOM-registry-metadata`: `registry.npmjs.org` reports the true integrity
  digest and licence field of a published version. Host check H2 confirms only
  that the archive matches the digest the same registry reports; no independent
  cross-check is available under the evidence rules. The licence field is
  recorded as published, not as legal advice.
- `AXIOM-git-immutable`: a 40-digit commit identifier names fixed content.
- `AXIOM-serde`: `serde_json` deserialization with unknown fields denied
  rejects a document that does not match the typed model.

### Methods per obligation

These apply under options A and B. Under option C they become the review
checklist in `Validation and acceptance`.

- Obligation: `L-derive-total` and `L-derive-monotone`.
  Method: exhaustive parameterized `rstest` table. Rationale: the domain is 15
  subsets; a table covers all of it. Domain: all 15 subsets, plus two invalid
  inputs: the empty set and a set containing `unsupported`, both of which must
  return no status. Artefact: `tests/evidence_ledger/status.rs`. Evidence:
  `cargo nextest run --test evidence_ledger status::` shows 17 cases passing.
  Red first: against an implementation that always returns `rules-recorded`,
  the 12 subsets containing `open-gap` or `assumption` and the two invalid
  inputs fail. Non-vacuity: the expected column is written by hand from the
  model. The table expects `blocked` eight times, `assumption-dependent` four
  times, and `rules-recorded` three times, so no status is unexercised.
- Obligation: each `INV-` invariant except `INV-doc-sync` and
  `INV-manifest-agreement`. Method: parameterized table of seeded defects
  applied to a minimal valid ledger built by an `rstest` fixture, plus one
  positive case. Rationale: each invariant is a finite structural predicate;
  the meaningful failure is the validator missing a defect. Domain: at least
  one defect for every violation variant: a duplicate identifier in each set; a
  dangling reference in each direction; a missing required role; a duplicated
  role; a malformed revision; a missing digest; a changed pin under an
  unchanged profile identifier; a known rule with only `upstream-reported`
  evidence; a known rule with no evidence; a policy with no decision evidence;
  a missing element for each profile kind; an unjustified gap spanning both
  kinds; a gap whose element no capability lists; a capability with no required
  claim; and a wrong stated status. Artefact:
  `tests/evidence_ledger/defects.rs`. Evidence:
  `cargo nextest run --test evidence_ledger defects::` passes. Red first:
  against a validator that returns nothing, every defect case fails.
  Non-vacuity: the unaltered fixture yields no violations, so each failure is
  caused by its defect. Each case asserts the exact expected set of violations
  with `googletest` unordered matching (D11), including knock-on violations.
- Obligation: the committed ledger satisfies every invariant.
  Method: direct test over the real file, embedded with `include_str!`, and
  under option A one behavioural scenario. Domain: the one committed file.
  Artefact: `tests/evidence_ledger/committed.rs`, and under option A
  `tests/features/evidence_ledger.feature` with
  `tests/evidence_ledger/steps.rs`. Evidence: `make test` passes. Red first:
  the test fails on the first real defect the validator finds in the drafted
  ledger, or, if none, after a deliberate temporary defect that is then
  reverted. Non-vacuity: the test compares every capability's status with a
  handwritten expected table, so a capability cannot silently become
  `rules-recorded`. It asserts six pins, both profile kinds, and at least one
  claim in each class. For every `known-rule` in the committed ledger, a loop
  removes its evidence and requires `INV-known-needs-direct` to fire for that
  claim.
- Obligation: `INV-manifest-agreement`.
  Method: direct test comparing the two embedded JSON files, plus one defect
  case that alters a package version. Artefact:
  `tests/evidence_ledger/agreement.rs`.
- Obligation: `INV-doc-sync`.
  Method: direct test that reads table rows from the embedded Markdown by their
  identifier prefix, takes the class or status cell, and compares the set with
  the ledger's using `pretty_assertions`. Artefact:
  `tests/evidence_ledger/agreement.rs`. Non-vacuity: the test asserts the
  extracted set is non-empty; a defect case changes one class cell in a copy of
  the text and requires a named difference.

Residual gaps, which no test here closes: whether a statement is true; whether
a citation supports it; whether a basis label was copied correctly; whether a
digest is the right one beyond matching H2; and whether the evidence rules were
kept. These are review obligations.

### Formal verification decision

No Verus proof, Kani harness, or property test is planned (D6). Verus is
warranted for properties over unbounded domains, such as merge convergence for
any number of entries. That obligation is design V2 and belongs to roadmap task
2.1.2, not here. This task introduces one piece of contractual logic, `derive`,
whose valid domain is 15 cases. An exhaustive table is a complete check of it,
and a proof would restate the definition. `derive` takes a set, so it has no
ordering to permute; a `proptest` permutation property would add nothing to the
table. The structural invariants range over one committed file. Kani would
explore the same finite structure at higher cost and would need heap-collection
bounds for no added guarantee.

Because no proof milestone exists, no Verus or Kani command is an acceptance
criterion, and no proof tooling is added to the repository. If implementation
reveals an invariant over an unbounded domain, return to this section before
continuing.

### Suggested BDD features

Proposed, and adopted only under option A. Path:
`tests/features/evidence_ledger.feature`, run by `rstest-bdd` inside the
`evidence_ledger` test target through `make test`. The defect table already
covers each negative case; the scenarios state the three promises a maintainer
relies on, in the maintainer's terms.

```gherkin
Feature: Evidence ledger for the initial Flock profiles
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

  Scenario: A capability cannot overstate its evidence
    Given a valid ledger
    And a reading capability that lists an element with an open gap
    And that capability states rules-recorded
    When the ledger is validated
    Then the violation reports the derived status as blocked
```

The first scenario traces to every requirement. The second traces to
`REQ-classes` and `REQ-no-invention`. The third traces to `REQ-isolate-gaps`.
All are discharged in `EP-M2`.

## Plan of work

### `EP-P0` feasibility probe (options A and B)

This is a probe, not a milestone; its commit is a checkpoint.

Question: do the selected development dependencies build, lint, and run on
`nightly-2026-12-10` under the repository's denied lints? Add them with
`cargo add --dev` at the versions current on the day, using caret requirements.
Versions seen on crates.io on 2026-12-17 were `rstest` 0.29.1, `rstest-bdd`
0.6.0, `googletest` 0.14.4, `pretty_assertions` 1.4.1, and `serde_json`
1.0.157; confirm each, and resolve `serde` and the `rstest-bdd` macros crate
the same way.

Create `tests/evidence_ledger/main.rs` with one trivial `rstest` case that
returns `Result`, one `googletest` assertion, and, under option A, one
throwaway scenario with one step. In the same commit delete `tests/stub.rs`, so
that the suite is never empty. Run `make lint`, `make test`, and `make audit`.
Go if all three pass. If a lint such as `panic_in_result_fn` rejects ordinary
test code, record the working pattern here. If a version conflict or an
advisory blocks, stop under the dependency tolerance. The throwaway scenario is
removed in `EP-M2`.

### `EP-M1` recorded ledger and profile narrative

Assigned: `REQ-pins`, `REQ-elements`, `REQ-classes`, `REQ-separate-claims`,
`REQ-isolate-gaps`, `REQ-no-invention`, `REQ-provenance`,
`REQ-fixture-vs-native`; every `GAP-`; decisions D1, D2, D4, D8, D12, D13, D15.

Run host checks H1 and H2 first and record their transcripts.

Write `docs/contracts/evidence-ledger.json` with `ledgerVersion` 1. Record two
profiles, both `candidate` at revision 1: `lody-flock-0.5.0-reader-candidate`
and `lody-flock-0.5.0-authoring-unqualified`. Record the five required pins and
the auxiliary `streams-client` pin from `Artefacts and notes`, each serving
both profiles.

Record one evidence item for each `leynos/lody-docs` row relied upon. Copy its
identifier and basis exactly. Set its reporter to `lody-docs` and its subject
to the pin the row is about, so that every item derived from
`@loro-dev/flock-wasm` is identifiable. Record one item for each design section
that states a Murder policy, with this repository's path and the commit read.

Derive the claims by reading the pinned `leynos/lody-docs` Flock documents and
design §§2.2, 4, 5, and 7. Write each statement in original words. The seed
inventory below is provisional; the evidence decides each class, and anything
that fits no class triggers the vocabulary tolerance.

- Expected known rules: the clock triple and its comparison order; per-key
  last-writer-wins merge; a tombstone is distinct from JSON `null`; deleting an
  absent key is a no-op; the two version summaries and their difference;
  snapshots come from `exportFile` and updates from `exportJson(fromVersion)`;
  neither summary proves coverage, as the clock-20 and clock-10 witness shows.
- Expected open gaps for reading: tuple key encoding and ordering; binary
  snapshot grammar; JSON delta edge cases; number and clock ranges; peer
  identifier comparison; nested JSON, numeric precision, and Unicode ordering
  of values; which metadata the profile must preserve; which party owns
  compression.
- Expected open gaps for authoring only: the local clock allocation rule and
  its cases; JSON delta export; binary snapshot export.
- Expected assumptions: local writes outrank superseded entries; findings
  from package reading hold for a running service, recorded under `scope`.
- Expected Murder policies: reject or quarantine differing same-key
  equal-clock entries; infer no prohibition on different keys sharing a clock;
  the typed failure categories of design §4.2.
- Expected unsupported cases: the `:meta` store (D15); schedule and
  collaboration index families; protected or encrypted envelopes; the local
  peer protocol; tombstone collection; remote mutation by an observer.

Record the reader capabilities from replica boundary §6, each naming its
elements: snapshot import, delta import, merge, exact-key and prefix reads,
tombstone reads, version summaries, bounded changes, and typed failure. Record
the authoring capabilities: clock allocation, delta export, snapshot export,
and publication. State each status by applying `derive` by hand.

Write `docs/flock-profiles.md`. It opens with status, date, and a banner: no
claim here is verified by fixtures or by native conformance, and no status
means supported. It defines the terms, the five classes, the three statuses,
and the lifecycle. It explains that both profiles are wire profiles under
design §2.1. It lists pins, evidence, claims, and capabilities in captioned
tables keyed by identifier, with the class or status in the second column. It
marks each known rule that rests on documentation alone. It labels Youxia task
numbers with their repository. It states that licence strings are published
facts and inputs to roadmap task 1.1.2.

Validate the JSON with `jq empty`. Complete the review checklist. Under option
C this milestone is the whole of the recorded deliverable.

### `EP-M2` ledger validator (options A and B)

Assigned: the `INV-` and `L-` obligations; decisions D8, D9, D11.

Add modules to the `evidence_ledger` target. `model.rs` holds the typed ledger
with unknown fields denied. `status.rs` holds `derive_status` and its table.
`validate.rs` holds `validate`, one small function per invariant, and the
`LedgerViolation` enum; split it if it nears 400 lines. `defects.rs` holds the
valid-ledger fixture and the defect table. `committed.rs` and `agreement.rs`
hold the tests over the real files. Under option A, add the feature file and
`steps.rs`, and remove the throwaway scenario.

Work test-first. Write the status table and see 14 cases fail against a
constant implementation; implement `derive_status`. Write the defect table and
see every case fail against an empty validator; implement one invariant at a
time. Then run the committed-ledger tests. Any violation they report in the
`EP-M1` ledger is a real finding: fix the ledger, not the validator, and note
it in `Surprises & discoveries`. Refactor for the Whitaker function-shape
lints. Keep the committed-ledger tests in the same commit as any data they
depend on, so that reverting one never strands the other.

### `EP-M3` decision record and delivery closure

Run `git fetch --all --prune`, then `adr-serial-sweep --repository .` if it is
installed; otherwise list `docs/adrs/` and open pull requests to confirm 0005
is free. Write `docs/adrs/adr-0005-validated-evidence-ledger.md` with status
`Proposed`. It records D1, D2, D8, D12, and D13, the rejected alternatives, and
a field table for the ledger.

Update `docs/murder-design.md`: §2.1 names the Streams adapter and links the
profiles and ledger; §11 and the header reference ADR-0005. Add the two new
documents and the ADR to `docs/contents.md`. In `docs/repository-layout.md`, add
`docs/contracts/`, `docs/execplans/`, and `tests/evidence_ledger/`, and remove
the two mentions of `tests/stub.rs`. Add a "Maintaining the evidence ledger"
section to `docs/developers-guide.md`: the classes, the lifecycle and revision
rule, the invariant list, the review checklist, the reuse policy, and the
statement that no proof tooling applies. Add a short "Compatibility claims"
section to `docs/users-guide.md` stating that no Flock capability is supported
yet and linking the profiles.

Search for stale claims with the codegraph documentation search for "pinned",
"profile", and "0.5.0", excluding the completed plan
`docs/execplans/define-native-flock-design.md`. Run all gates. Tick roadmap
task 1.1.1. Update this plan's living sections and set its status.

## Milestones and plateaus

- `EP-M1`: the ledger and narrative exist and have passed review.
  Requirements: all `REQ-` items as recorded content. Evidence: host check
  transcripts; `jq empty` exits 0; the signed review checklist; documentation
  gates. Conformance: no invented rule; no licence or route decision; no
  upstream text copied; pins equal design §2.1; design profile model unchanged.
  Recovery: revert the data commits; nothing depends on them yet. Remaining:
  executable checks; index and guide updates. Compatibility decision: none.
- `EP-M2`: a validator rejects every seeded defect and accepts the committed
  ledger. Requirements: the same, now checked mechanically. Evidence: the
  status table, defect table, committed-ledger and agreement tests pass, with
  red-first transcripts recorded. Conformance: no `src/` change; no public
  interface; only the dependencies the owner selected. Recovery: revert the
  milestone's commits; the `EP-P0` target remains valid on its own. Remaining:
  decision record and indexes. Compatibility decision: none.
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
EP-P0
  cargo add --dev serde --features derive   (and the other selected crates)
  make lint; make test; make audit          -> each exits 0

EP-M1
  jq empty docs/contracts/evidence-ledger.json   -> exit 0

EP-M2
  Red:   cargo nextest run --test evidence_ledger status::
         -> 14 of 17 cases fail: expected blocked, assumption-dependent, or none
  Green: same command -> 17 passed
  Red:   cargo nextest run --test evidence_ledger defects::
         -> every defect case fails: expected violations, found none
  Green: same command -> all passed
  Then:  cargo nextest run --test evidence_ledger -> all passed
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
make audit
make markdownlint
make nixie
```

Each must exit 0. `make test-ui` reports an intentional no-op. Stage new files
before `make markdownlint` so that spelling sees them. Run `make fmt` after any
Markdown edit and before `make check-fmt`. `EP-M1` under option C changes no
code, so only `make check-fmt`, `make markdownlint`, and `make nixie` apply to
it.

Commit after each change. Checkpoint commits end with `[skip ci]` as the last
body line. The commit completing each of `EP-M1`, `EP-M2`, and `EP-M3` omits it
so that the draft pull request's checks run. Push after every commit over SSH,
from an environment with `GIT_CONFIG_*`, `GH_TOKEN`, and `GITHUB_TOKEN` removed
and `GIT_SSH_COMMAND=/usr/bin/ssh` set.

Host or owner checks. These need network access or credentials and are not
repository gates. Use `/usr/bin/gh` in the same clean environment.

- H1. Confirm the `leynos/lody-docs` pin and fix the evidence index's content.
  The first command must print the pinned identifier; record the blob
  identifier the second prints in the ledger's evidence for the index.

  ```sh
  pin=fce1be8092f7db763598e986fc96288fe94302c8
  /usr/bin/gh api "repos/leynos/lody-docs/commits/$pin" --jq .sha
  /usr/bin/gh api "repos/leynos/lody-docs/contents/docs/flock-protocol/evidence.md?ref=$pin" --jq .sha
  ```

- H2. For each package pin, confirm the registry digest against the archive
  by streaming it, without saving or unpacking it, and compare with the value
  written in the ledger. Both lines printed must be identical.

  ```sh
  meta=$(curl -fsS "https://registry.npmjs.org/$name/$version")
  printf '%s\n' "$meta" | jq -r '.dist.integrity'
  printf 'sha512-%s\n' "$(curl -fsSL "$(printf '%s' "$meta" | jq -r .dist.tarball)" \
    | openssl dgst -sha512 -binary | base64 -w0)"
  printf '%s\n' "$meta" | jq -r '.license // "not-published"'
  ```

  This shows only that the archive matches what the same registry reports.

There is no check against Lody's own files: the evidence rules forbid looking
at Lody code.

## Validation and acceptance

Done means the following, observable by a reviewer.

- Tests (options A and B): `make test` exits 0. The `evidence_ledger` target
  contains the 17-case status table, the defect table, the committed-ledger
  tests, and the agreement tests; under option A it also runs three scenarios.
  Each failed before its implementation, with the transcript recorded in
  `Artefacts and notes`.
- Verification: every `INV-` and `L-` obligation is discharged by its
  artefact, or under option C by the checklist below with the executable check
  deferred to task 1.2.2 and recorded there. No obligation relies on Verus or
  Kani.
- Gates: the nine commands in `Concrete steps` exit 0.
- Review checklist, which no tool replaces. For every claim, a reviewer who
  did not write it confirms:
  - the cited passage supports the statement, and the statement is in
    original words;
  - the basis and source kind match the cited row;
  - the class is the weakest the evidence allows;
  - a known rule resting on documentation alone is marked as such.

  For the record as a whole, the reviewer confirms: no licence or route
  decision appears; nothing was transcribed from `@loro-dev/flock-wasm`; every
  capability's status follows from its elements' claims; and each profile's
  pins match host checks H1 and H2.
- Roadmap acceptance: `docs/flock-profiles.md` shows the five required pins,
  the six required elements with a class for each claim, and two profiles with
  separate capability tables. Task 1.1.1 is ticked.
- Performance and security: no runtime code changes. `make audit` covers the
  new development dependencies.

"Green" for the pull request means its required checks pass, read with
`gh pr view --json mergeStateStatus`, not the combined commit status.

## Idempotence and recovery

Every step is additive and repeatable. `cargo add` is idempotent for a crate
already present. The ledger and narrative are plain files. Host checks write
nothing to disk. To abandon the work, revert the branch's commits; nothing
outside the repository changes. If a gate fails, read its log under `/tmp`
before rerunning it, fix, and rerun that gate and those after it.

The one step that a revert does not undo is committing upstream text. The
evidence rules require stopping and escalating in that case.

## Artefacts and notes

Observations obtained during planning on 2026-12-17. They are inputs to verify
with the host checks, not accepted evidence.

```plaintext
leynos/lody-docs  fce1be8092f7db763598e986fc96288fe94302c8
  docs/flock-protocol/README.md: Lody at 61bd9701a (14 November 2026);
  @loro-dev/flock-wasm 0.5.0; loro-repo 0.25.0; @loro-dev/streams-crdt 0.20.0
  evidence.md E-U0: pnpm-workspace.yaml lines 29, 34, 57 (basis Read)
  evidence.md E-U14: streams-crdt dist/flock.js lines 109-124 (basis Read)
  A reviewer reported the pin is an ancestor of main, four commits behind.

registry.npmjs.org (read through a scraping service; re-verify with H2)
  @loro-dev/flock-wasm 0.5.0    licence AGPL-3.0-only
    sha512-gfjAXSd/OewCCH1wVnOhmFdXD40p0ZPGHfGW/tIxBvqO+qcvtdH37QTYWi4PQdKXMHHH7jfGXX4Oitguf+0pkg==
  loro-repo 0.25.0              licence MIT
    sha512-oVFBdLEbHTGG/Wa+iiFs9r+BbhqCH0PETPJOGEGjEEFsOI3uQFiJQYdOUUvzXPniUf7x+SQEW7KI/N3ZhyBYeQ==
  @loro-dev/streams-crdt 0.20.0 licence MIT; depends on
    @loro-dev/streams-client 0.12.2 (digest not yet read)
    sha512-FZ7LbZwE/9BwWW94ADyKvc3SnBVFjroXsxOhfhiV8uU1RS9QISA589s591++ZaIGzCJoi8PTu3ZYGTSGL9JZNw==
```

Gaps raised against `leynos/lody-docs` on 2026-12-17, after reading its Flock
documents on `main` at `47451ef7842d4fee4e53718a7930d8c77eba8a51`:

```plaintext
#7   tuple-key encoding and ordering
#8   binary snapshot format from exportFile()
#9   JSON update bundle from exportJson()
#10  clock representation, ranges, and peerId comparison
#11  local write clock allocation (authoring only)
#12  version() and inclusiveVersion() representation and semantics
#13  stream record framing and compression
#2   :meta store schema and replication contract (already open)
```

Each asks for findings from black-box observation of the published package, in
original words, with no upstream text copied.

Planning method: the `codegraph-mcp`, `kani`, `rust-router`, `verus`, and
`execplans` skills all loaded; none needed a fallback. Three reconnaissance
agents surveyed tooling, design evidence, and roadmap dependencies. Three
review agents covered structure and contracts, alternatives and viability, and
failure modes and cost. Upstream pages and registry metadata were read through
Firecrawl. The crate has two source files and no call graph worth querying, so
exploration was mostly reading known documentation paths.

## Interfaces and dependencies

No public interface changes. Under options A and B, the following test-support
items exist in the `evidence_ledger` test target at the end of `EP-M2`.

```rust
/// Classification of one claim about Flock behaviour.
pub(crate) enum ClaimClass { KnownRule, Assumption, OpenGap, Unsupported, MurderPolicy }

/// Evidence status of a capability, derived from its required claims.
pub(crate) enum CapabilityStatus { Blocked, AssumptionDependent, RulesRecorded }

/// Derives a capability's status from the classes of its required claims.
/// Returns `None` for an empty set or one containing `Unsupported`.
pub(crate) fn derive_status(classes: &BTreeSet<ClaimClass>) -> Option<CapabilityStatus>;

/// Returns every invariant violation in `ledger`; empty when admissible.
pub(crate) fn validate(ledger: &Ledger, expected_pins: &PinTable) -> Vec<LedgerViolation>;
```

`LedgerViolation` is an enum with one variant per invariant, each carrying the
offending identifier. It derives `Debug`, `PartialEq`, and `Eq`; it needs no
`Display`, because only tests consume it. The manifest comparison is a separate
function in `agreement.rs`, so `validate` does not take a manifest.

Reuse policy: these items belong to the `evidence_ledger` test target and are
not shared. Roadmap task 1.2.2 owns the mapping from capabilities to mandatory
fixture case groups, which this ledger does not define. When that task needs
ledger checks, it promotes the model and validator under the abstraction policy
in `AGENTS.md` and chooses the destination; it does not copy them. Files are
embedded with `include_str!`, so no filesystem crate is needed.

Dependencies by option, all development-only with caret requirements. Option A:
`serde` (feature `derive`), `serde_json`, `rstest`, `rstest-bdd`, its macros
crate, `googletest`, and `pretty_assertions`. Option B: `serde`, `serde_json`,
and `rstest`, with standard assertions carrying diagnostic messages. Option C:
none. Not used under any option: `insta` (D10), `proptest`, Kani, and Verus
(D6), `thiserror`, `cap-std`, and any JSON Schema crate (D9).

## Out of scope, and what the owner alone decides

Out of scope: the source or format route, the licence decision, and the
sufficiency judgement (task 1.1.2); the build spine and dependency policy
(1.2.1); corpus validation and the mandatory case inventory (1.2.2); the oracle
and fixtures (1.2.3); any codec, model, or policy code; freezing a profile;
Youxia integration; rewording design Table 6; rewriting the template users'
guide; any edit to `docs/contracts/replica-boundary.md`.

The owner alone decides or runs:

- approval of this plan;
- D3: validation option A, B, or C;
- whether an implementer who has read findings derived from the
  `AGPL-3.0-only` package may later write the codec, which is a question for
  task 1.1.2;
- D7: whether ADR-0005 is written, and its status;
- D13: whether documentation alone can support a `known-rule`;
- D15: whether the `:meta` store is `unsupported` or an open gap;
- whether Murder's declared `ISC` licence stands, which is task 1.1.2;
- any history rewrite if upstream text is ever committed;
- marking the draft pull request ready.

## Revision note

- 2026-12-17: initial draft from reconnaissance of the base tree and the
  pinned upstream evidence.
- 2026-12-17: revised after the expert-panel review, whose verdict was
  "revise". The ledger model now binds pins, claims, and capabilities to
  profile identifiers, with a lifecycle and revision (D12). Capability
  requirements are derived from elements (D8). The status table was corrected
  from seven cases to 15, and `evidence-complete` was renamed `rules-recorded`.
  Evidence items gained a subject, a reporter, and a source kind (D13). The
  verification field and its invariant were removed. The evidence rules and
  host checks were tightened. `make audit` joined the gates. The ledger is now
  drafted before the validator, and the ADR is written last. Validation became
  an owner choice among three options (D3). Budgets were raised before
  approval. Decisions D13 to D16 were added; the earlier D11 and D12 entries,
  which the first draft attributed to a review that had not yet reported, were
  replaced by the panel's actual findings.
- 2026-12-17: the owner resolved D14. Findings in `leynos/lody-docs` may be
  paraphrased here; upstream snippets it quotes remain under the evidence
  rules. No milestone, obligation, or scope changed.
- 2026-12-17: recorded the owner's direction that Murder is native-only and
  never wraps upstream or `AGPL-3.0-only` code (D17), which confirms the
  no-copy rule. Recorded seven gap issues raised against `leynos/lody-docs` and
  gave open gaps an optional tracker reference (D18). Scope and milestone order
  are unchanged.
- 2026-12-17: recorded the owner's ground rules as D19 and as the evidence
  rules in `Constraints`: `leynos/lody-docs` may be used, Lody code may be run
  as an oracle, and Lody code must not be looked at. Removed host check H3,
  which read Lody's lockfile. This task still runs no oracle.
