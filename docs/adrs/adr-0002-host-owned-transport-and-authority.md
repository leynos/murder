# Architectural decision record (ADR) 0002: Keep transport, storage, and authority with the host

## Status

Proposed.

## Date

2026-12-16.

## Context and problem statement

Youxia runs Murder inside isolated replica workers and owns Streams transport,
credentials, durable storage, worker lifetime, and scheduling. Flock bytes
arrive over that host infrastructure, and the host decides whether a row may
author a command.

A library that also owned network access, persistence, or row authority would
duplicate the host's guarantees, force its dependency choices on every
consumer, and blur which layer is responsible for durability and authorization.
The question is where the boundary between the Flock library and its host sits.

## Decision drivers

- A single, testable owner for durability, retries, credentials, and authority.
- Deterministic library behaviour that a fake host can drive offline.
- No forced async runtime, database, or service dependency on consumers.
- An explicit read-only capability that cannot publish remote mutations.

## Options considered

### Option A: A self-contained service that owns transport and storage

A battery-included daemon would remove host integration work for the first
consumer. It would also duplicate Youxia's storage and worker supervision,
entangle release cycles, and make a read-only guarantee depend on configuration
rather than on the absence of an effect path.

### Option B: A transport-neutral library with host-owned effects

The library consumes supplied records and durability outcomes and returns
bounded decisions; the host performs all I/O and holds authority. This keeps
recovery and read-only invariants testable without a live service.

| Topic                 | Option A: owning service     | Option B: host-owned effects  |
| --------------------- | ---------------------------- | ----------------------------- |
| Durability owner      | Library                      | Host                          |
| Consumer dependencies | Forced by the library        | Chosen by the host            |
| Read-only guarantee   | Configuration-dependent      | No effect path to enable      |
| Offline testability   | Needs service infrastructure | Supplied records and outcomes |

_Table 1: Ownership of transport, storage, and authority._

## Decision outcome / proposed direction

Adopt Option B. Murder provides the Flock model, codecs, and optional
deterministic synchronization decisions. The host supplies admitted input,
persists exact records and cursors, performs transport attempts and retries,
enforces per-row authorization, and owns worker lifetime.

The read-only capability is enforced in both layers: the library exposes no
authoring or publication call, and the host adapter confirms that no remote
mutation is attempted, including on initial join when restored local state is
ahead of the server. The semantic contract is recorded in the
[replica boundary](../contracts/replica-boundary.md).

## Goals and non-goals

- Goals:
  - One owner for each durability, transport, and authority promise.
  - A fake host that exercises the same contract as the native adapter.
- Non-goals:
  - Deciding the host's storage schema or retry policy.
  - Claiming deployed compatibility from library evidence alone.

## Known risks and limitations

- Two integration commit orderings are valid, so the host contract must state
  which one it implements and prove recovery coverage for it.
- A consumer could still publish by ignoring its own adapter rules; only
  deployed evidence can show that it does not.
- Coordination cost rises when the boundary changes, because both sides must
  be re-qualified.

## Outstanding decisions

- The metadata store's representation, which the host must qualify separately.
- Whether a later consumer needs a library-provided transport adapter at all.

## Architectural rationale

Dependencies point inward: the Flock model and codecs know nothing of Streams,
databases, or worker processes, and the host composes effects at its own
boundary. This is the ports-and-adapters separation the repository's
architecture guidance requires, applied to a replicated-state library. See
[the technical design](../murder-design.md) for the full ownership table and
integration gates.
