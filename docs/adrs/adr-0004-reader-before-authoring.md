# Architectural decision record (ADR) 0004: Qualify the reader before authoring

## Status

Proposed.

## Date

2026-12-16.

## Context and problem statement

Youxiad needs a read-only replica first: it must observe Flock catalogues
without publishing. Later it must write metadata durably, which requires the
local authoring-clock rule and delta encoding. Binary snapshot export is a
separate capability that a writer profile may add.

The clock rule is not documented in the available evidence. Implementing
authoring before the reader would force that unresolved rule into the same
release as the import path, and would let a guessed clock contaminate fixtures
that are meant to establish import fidelity.

## Decision drivers

- The read-only slice can be qualified with evidence that already exists.
- The local clock allocation rule is unresolved and blocks any writer.
- Youxiad's observation work must not wait for authoring.
- Snapshot import must not depend on a native snapshot exporter.

## Options considered

### Option A: Deliver reader and writer together

A single authoring-capable release would give Youxiad both capabilities at once
and avoid a second release. It would also make the first release depend on the
least-understood part of the protocol, and would prevent read-only consumers
from adopting before the clock question closes.

### Option B: Qualify the reader, then add authoring behind a capability

The reader ships with import, merge, queries, version summaries, and bounded
changes. Authoring is added only after the clock and export profiles are
recorded, behind an explicit writer capability that importing does not grant.

| Topic                | Option A: joint release      | Option B: reader then writer     |
| -------------------- | ---------------------------- | -------------------------------- |
| Blocking unknowns    | Clock rule blocks everything | Clock rule blocks authoring only |
| Read-only consumers  | Wait for the writer          | Adopt immediately                |
| Fixture independence | Clock guesses enter corpus   | Import corpus stays independent  |
| Release risk         | One large surface            | Two qualified profiles           |

_Table 1: Reader-only versus joint release sequencing._

## Decision outcome / proposed direction

Adopt Option B. Reader qualification precedes authoring. Importing values never
grants edit authority; the writer is a separate capability with its own profile
record. Binary snapshot export is a further separate capability, so the reader
never depends on an exporter.

The roadmap encodes this ordering, and no reader task depends on a writer task.

## Goals and non-goals

- Goals:
  - Unblock read-only consumption with evidence available now.
  - Keep import fixtures independent of an unqualified clock rule.
- Non-goals:
  - Declaring authoring unsupported forever.
  - Deciding the clock algorithm in this record.

## Known risks and limitations

- Two release profiles mean two qualification records to maintain.
- A consumer that needs authoring waits for the second profile.
- Reader-only adoption can create pressure to ship the writer prematurely.

## Outstanding decisions

- The authoring-clock rule, which must be recovered and recorded before the
  writer profile closes.
- Whether snapshot export is ever required by a real consumer.

## Architectural rationale

Sequencing the work by evidence keeps each compatibility claim small and
independently reviewable, and prevents an unresolved rule from silently
propagating into the import path. See
[the technical design](../murder-design.md) and [the roadmap](../roadmap.md)
for the task dependencies that enforce this order.
