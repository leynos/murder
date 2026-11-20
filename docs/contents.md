# Murder documentation

These documents propose a native Flock library and its integration with
Youxiad. They record future implementation and validation work; they do not
claim a working codec or deployed compatibility.

| Document                                                                | Purpose                                                                                                        |
| ----------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| [Technical design](murder-design.md)                                    | Evidence baseline, native architecture, semantics, recovery, resource bounds, and named validation obligations |
| [GIST roadmap](roadmap.md)                                              | Goals, Ideas, Steps, and Tasks with dependencies and acceptance criteria                                       |
| [Replica and host boundary](contracts/replica-boundary.md)              | Proposed semantic contract for the initial reader, recoverable observer, and later writer                      |
| [Fixture manifest schema](contracts/fixture-manifest.schema.json)       | Structure for pinned corpus provenance and hashed artefact records                                             |
| [Planned manifest example](contracts/fixture-manifest.example.json)     | Baseline pins with no fixture bytes or claimed results                                                         |
| [Documentation execution plan](execplans/define-native-flock-design.md) | Scope, evidence revisions, review decisions, and checks for this documentation change                          |

_Table 1: Murder design and delivery documents._

The design's [references](murder-design.md#references) pin `leynos/lody-docs`,
the proposed Youxia and Magitek integration changes, and the
`df12-documentation-skills` guidance used to prepare this set.

## Project guides

- [User guide](users-guide.md) explains how to use Murder and
  its public build and test commands.
- [Developer guide](developers-guide.md) explains the local workflow and
  implementation tooling for contributors.
- [Repository layout](repository-layout.md) explains Murder's
  top-level files, directories, and ownership boundaries.
- [Documentation style guide](documentation-style-guide.md) defines the
  spelling, structure, Markdown, Architecture Decision Record (ADR), Request
  for Comments (RFC), and roadmap conventions used by this documentation set.
- [Polonius borrow-checker policy](polonius.md) records the nightly compiler
  contract, borrow-centric design rules, and audit tags used by this project.

## Rust reference material

- [Reliable testing in Rust via dependency injection](reliable-testing-in-rust-via-dependency-injection.md)
  explains how to keep tests deterministic by injecting environment, clock,
  filesystem, and other external dependencies.
- [Rust doctest Don't Repeat Yourself guide](rust-doctest-dry-guide.md)
  explains how to write maintainable, executable Rust documentation examples.
- [Rust testing with `rstest` fixtures](rust-testing-with-rstest-fixtures.md)
  explains fixture-based, parameterized, and asynchronous testing with `rstest`.

## Engineering practice

- [Complexity antipatterns and refactoring strategies](complexity-antipatterns-and-refactoring-strategies.md)
  explains cognitive complexity, the bumpy-road antipattern, and refactoring
  approaches for maintainable code.
- [Scripting standards](scripting-standards.md) explains the preferred Python
  scripting stack, command execution patterns, and test expectations for helper
  scripts.
