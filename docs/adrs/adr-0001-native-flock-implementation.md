# Architectural decision record (ADR) 0001: Implement Flock natively

## Status

Proposed.

## Date

2026-12-16.

## Context and problem statement

Lody carries Flock documents over the same Loro Durable Streams transport as
Loro documents. Sharing that transport makes it tempting to model Flock as a
`LoroDoc`, or to reuse an existing Loro map, because both hold keyed values and
both replicate.

Flock is a different data type. It is a conflict-free replicated data type
(CRDT) whose state is a map of last-writer-wins registers: tuple keys, hybrid
`(physicalTime, logicalCounter, peerId)` clocks, explicit tombstones, and its
own snapshot and delta encodings. A Loro map would import different key
ordering, clock comparison, deletion, and wire semantics.

The question is whether Murder implements the Flock model and codecs natively,
or delegates them to the upstream JavaScript/WebAssembly package or to a Loro
engine.

## Decision drivers

- Wire and semantic fidelity to the Flock profile that Youxiad observes.
- A production dependency graph that stays native, synchronous, and free of
  Node.js, WebAssembly, and an async runtime.
- Independent compatibility evidence that does not depend on the same engine
  under test.
- Licence and redistribution rights for any reused implementation material.

## Options considered

### Option A: Reuse a Loro map or the upstream WebAssembly package

Reusing upstream code would inherit its behaviours directly and remove the risk
of misreading the format. It would also put a JavaScript/WebAssembly or Loro
runtime in the production path, couple release timing to another project, and
still leave Flock's own tuple-key, clock, and tombstone rules to be mapped onto
a model that does not expose them.

### Option B: Native Flock model and codecs in Rust

A native implementation keeps the production graph minimal and makes each Flock
rule explicit, testable, and reviewable. It carries the cost of recovering the
exact format rules and of building an independent corpus.

| Topic                 | Option A: reuse upstream        | Option B: native implementation |
| --------------------- | ------------------------------- | ------------------------------- |
| Production runtime    | Node.js/WebAssembly or Loro     | Native Rust only                |
| Semantic fidelity     | Inherited, partly unexposed     | Explicit and reviewable         |
| Evidence independence | Engine under test is the oracle | Independent fixtures and oracle |
| Release coupling      | Shared with upstream            | Independent                     |

_Table 1: Reuse versus native implementation._

## Decision outcome / proposed direction

Adopt Option B. Murder implements the Flock model and codecs natively, and
treats the pinned upstream package as a development-only oracle that generates
fixtures. Ordinary native replay runs offline against recorded artefacts, so
reference availability stays out of the production dependency graph.

Capacity, resource, and failure semantics remain in the native library; the
host responsibilities recorded in
[ADR-0002](adr-0002-host-owned-transport-and-authority.md) stay outside it.

## Goals and non-goals

- Goals:
  - Reproduce the selected Flock profile's keys, clocks, tombstones, and
    encodings without a foreign runtime.
  - Keep the compatibility oracle independent of the implementation.
- Non-goals:
  - Claiming compatibility before the profile and licence questions close.
  - Shipping a native binary snapshot exporter as part of the reader.

## Known risks and limitations

- The exact tuple encoding and snapshot grammar are unresolved; the reader
  profile stays blocked until they are recovered.
- The local clock rule is unresolved; authoring stays unsupported until it is
  recovered. It does not block the reader profile.
- An independent corpus and oracle cost more effort than reusing upstream
  encoded bytes.
- A native implementation can diverge silently unless fixtures come from
  outside it.

## Outstanding decisions

- Which format and licence route makes the reader distributable.
- Whether any upstream implementation material may be reused, and under what
  attribution.
- Whether the qualified profile needs the JavaScript package at all after the
  corpus exists.

## Architectural rationale

The decision keeps domain policy in a pure native core and confines foreign
runtimes to development tooling. That matches the repository's separation of
domain model from adapters, and it makes the compatibility claim auditable
rather than inherited. The full reasoning, alternatives, and evidence pins are
in [the technical design](../murder-design.md).
