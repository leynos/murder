# Architectural decision record (ADR) 0003: One library with internal modules

## Status

Proposed.

## Date

2026-12-16.

## Context and problem statement

The Flock work spans a data model, two codecs, an optional synchronization
policy, and a host adapter contract. Each could become its own crate with its
own public surface.

Murder has no published API, no second consumer, and no released version. A
workspace of small crates would multiply release and version coordination
before any external user depends on the split, and would freeze module
boundaries that implementation evidence has not yet tested.

## Decision drivers

- A small public surface that is cheap to change before the first release.
- Review-sized modules that still name their responsibilities.
- No release coordination until a second consumer needs it.
- Testability of each layer without a live host.

## Options considered

### Option A: A crate per layer from the start

Separate `model`, `codec`, `sync`, and `host` crates would state the layering
in the build graph. They would also publish four surfaces before their shape is
known, and force coordinated version bumps for every internal change.

### Option B: One crate with internal modules

One library with `model`, `codec`, and optional `sync` modules keeps the public
surface narrow while the design stabilises. Module privacy, not crate privacy,
enforces the layering until a real boundary justifies publishing it.

| Topic                | Option A: crate per layer | Option B: internal modules |
| -------------------- | ------------------------- | -------------------------- |
| Public surface       | Four published crates     | One published crate        |
| Release overhead     | Coordinated per change    | Single version             |
| Boundary enforcement | Crate privacy             | Module privacy and review  |
| Refactor cost        | High once published       | Low before first release   |

_Table 1: Crate boundary options._

## Decision outcome / proposed direction

Adopt Option B. Murder starts as one library with internal model, codec, and
optional synchronization-policy modules, and with synchronous concrete APIs.

A crate is split out when a second release boundary or consumer needs it, and
that split is recorded in a new ADR. Module boundaries are still reviewed: a
model module must not depend on the codec, and no module may acquire a
transport, database, or async-runtime dependency.

## Goals and non-goals

- Goals:
  - Keep the public surface small enough to change while the design settles.
  - Preserve the layering through module privacy and review.
- Non-goals:
  - Deciding the eventual crate layout now.
  - Publishing an API before the reader profile qualifies.

## Known risks and limitations

- Module privacy is weaker than crate privacy, so drift must be caught in
  review rather than by the compiler.
- A later split will be a breaking change for early adopters, which is
  acceptable only while the API is unpublished.

## Outstanding decisions

- Which module, if any, becomes a separate crate once a consumer needs a
  stable subset.
- Whether the embedding harness becomes a published example crate.

## Architectural rationale

The layering that matters, domain model inside codecs inside host adapters, is
expressible with modules. Deferring the split follows the repository's policy
of not adding structure until the evidence justifies it, and keeps the option
to split later without a published compatibility burden. See
[the technical design](../murder-design.md) for the module responsibilities.
