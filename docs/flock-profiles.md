# Flock compatibility profiles

## Status and scope

Candidate, 2026-12-21. This document explains the two initial Flock profile
identifiers at revision 3 and how to read them. The
[evidence ledger](contracts/evidence-ledger.json) is the normative record of
pins, evidence, claims, and capabilities; this narrative does not repeat its
rows.

No claim in either profile is confirmed by fixtures or native conformance. No
capability status means "supported": the three statuses describe how well the
recorded rules cover an operation, not whether Murder implements or qualifies
it. A consumer may cite only the claims a profile actually holds.

## Terms

A **pin** fixes one upstream artefact to a git revision or published package
version, with its retrieval date and published licence. A pin never changes
under an existing profile identifier.

An **evidence item** records where a statement came from: its subject, which is
a pin role or a section of a Murder design document; an optional upstream
identifier and locator; a basis, which is one of `upstream-read`,
`upstream-checked`, `upstream-observed`, `upstream-declared`,
`upstream-documented`, `upstream-reported`, `registry-metadata`, or
`murder-decision`; and a source kind, which is one of `documentation`,
`type-declaration`, `implementation-source`, `executed-behaviour`,
`registry-metadata`, or `murder-design`. Items reported by `leynos/lody-docs`
carry its row identifier so the citation can be found at the pinned revision.

A **claim** states one rule, assumption, gap, exclusion, or Murder policy for
one element and one or both profiles, and cites evidence items. The elements are
`snapshot`, `delta`, `tuple-key`, `clock`, `tombstone`, `version-summary`,
`merge`, `value`, `change`, `failure`, `metadata-store`, and `scope`.

A **capability** names an operation or outcome a consumer may need and lists
the elements it depends on. Its required claims are every claim of those
elements that applies to its profile and whose class is not `unsupported`. Its
status is derived from their classes by the rule in Table 2.

| Class           | Meaning                                                                                                 |
| --------------- | ------------------------------------------------------------------------------------------------------- |
| `known-rule`    | A rule stated by upstream material that was read, declared, documented, or observed directly            |
| `assumption`    | A condition not established by the cited evidence that a claim relies on                                |
| `open-gap`      | A required element that upstream material does not yet answer; it blocks every capability that needs it |
| `unsupported`   | An explicit exclusion from the profile                                                                  |
| `murder-policy` | A Murder decision, not upstream knowledge                                                               |

_Table 1: Claim classes._

| Status                 | Derived when                                                                 |
| ---------------------- | ---------------------------------------------------------------------------- |
| `blocked`              | Any required claim is an `open-gap`                                          |
| `assumption-dependent` | No required claim is an `open-gap` and any required claim is an `assumption` |
| `rules-recorded`       | Every required claim is a `known-rule` or a `murder-policy`                  |

_Table 2: Capability statuses, in order of precedence._

## Lifecycle

Each profile carries a lifecycle, `candidate` or `frozen`, and a revision
number. Both initial profiles are `candidate` at revision 3. Revision 2 updated
claim classifications and evidence labels. Revision 3 cites E-J35 for the
observed difference between floating-point keys and JSON values. While a
profile is candidate, claims may be reclassified as evidence arrives, raising
the revision. Once frozen, any change to a rule requires a new profile
identifier. Pins never change under an existing identifier. Roadmap task 1.1.2
may amend the candidate ledger before either profile freezes.

## Reader profile

The profile identifier is `lody-flock-0.5.0-reader-candidate`. It covers the
machine and workspace Flock documents at the pinned packages.

- Snapshot import, delta import, tuple and prefix reads, tombstones, bounded
  changes, and typed failure are `rules-recorded`: their required claims are
  known rules or Murder policies.
- Merge is `assumption-dependent`, because its convergence claim assumes that
  no two differing entries for one key share a clock and that no whole clock
  appears on two keys. The pinned material observes that the package accepts
  one clock on two keys and moves the second-arriving entry to another counter,
  with an outcome that depends on arrival order and merge order. The profile
  records that repair as a known rule about malformed histories and draws no
  general Murder prohibition from it.
- Version summaries are `assumption-dependent`. The two summary rules are
  recorded, with observed exceptions: a replica writing as the peer identifier
  `__proto__` reports empty summaries even though its exported record names
  that peer, and a `put` at physical time 2^53 is accepted after which
  `version()` throws. What a compatible reader should report for clocks at or
  beyond 2^53 and for that peer identifier is not established, so the profile
  records it as an assumption.
- Session catalogue coverage is `blocked` by the `metadata-store` open gap:
  what a read-only reader needs from `<workspaceId>:meta`, including its key
  shapes and payload formats, is not yet specified. The gap is tracked as
  `leynos/lody-docs` issue 23.
- Scope carries assumptions that the pinned documentation and package probes
  hold for a running Lody deployment and for mobile clients running
  `@loro-dev/flock-wasm` 0.4.3. Neither was run.
- The legacy FLOK snapshot format, schedule and collaboration index families,
  protected envelopes, the local peer transport, tombstone collection, and
  remote mutation by a read-only observer are `unsupported`.

## Authoring profile

The profile identifier is `lody-flock-0.5.0-authoring-unqualified`. Clock
allocation, delta export, snapshot export, and publication are
`assumption-dependent`: the local write rule was observed on
`@loro-dev/flock-wasm` 0.5.0, and its claim assumes that other builds and
Lody's own write path follow it. Writing to the `<workspaceId>:meta` store is
`unsupported`. The profile records rules only; it grants no authoring authority.

## Licence facts

The licence strings in Table 3 are published facts for roadmap task 1.1.2, not
legal advice and not a decision about Murder's licence or format route.

| Role              | Artefact                 | Version or revision                        | Published licence |
| ----------------- | ------------------------ | ------------------------------------------ | ----------------- |
| `lody`            | `LodyAI/Lody`            | `61bd9701a5ed6899a9f42787df682acfc3fd7d4b` | `Apache-2.0`      |
| `lody-docs`       | `leynos/lody-docs`       | `66137e4c613eadd3f290dd5fea9829826f74a3e5` | `not-published`   |
| `flock`           | `@loro-dev/flock-wasm`   | `0.5.0`                                    | `AGPL-3.0-only`   |
| `loro-repo`       | `loro-repo`              | `0.25.0`                                   | `MIT`             |
| `streams-adapter` | `@loro-dev/streams-crdt` | `0.20.0`, module `dist/flock.js`           | `MIT`             |

_Table 3: Pinned artefacts and their published licences._

## Reading the ledger

Open [`docs/contracts/evidence-ledger.json`](contracts/evidence-ledger.json)
for the pins, evidence rows, claim identifiers, capability lists, and stated
statuses. The ledger's consistency checks, the review checklist for claims and
evidence, and the rules for changing a profile are described in the
[developer's guide](developers-guide.md#maintaining-the-evidence-ledger).
