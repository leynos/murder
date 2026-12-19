//! Consistency checks for the committed Flock evidence ledger.
//!
//! These tests parse `docs/contracts/evidence-ledger.json` into a typed model,
//! check the six invariants the `ExecPlan` defines, and show that the status
//! rule and each check reject a seeded fault.

use std::collections::BTreeSet;

use checks::problems;
use googletest::prelude::{assert_that, contains_substring};
use pretty_assertions::assert_eq;
use rstest::rstest;
use serde::Deserialize;

use self::ClaimClass::{Assumption, KnownRule, MurderPolicy, OpenGap, Unsupported};

#[path = "evidence_ledger/checks.rs"]
mod checks;

/// Derives a capability's status from the classes of its required claims.
fn derive_status(classes: &[ClaimClass]) -> Option<CapabilityStatus> {
    let has = |wanted| classes.contains(&wanted);
    if has(ClaimClass::OpenGap) {
        Some(CapabilityStatus::Blocked)
    } else if has(ClaimClass::Assumption) {
        Some(CapabilityStatus::AssumptionDependent)
    } else if has(ClaimClass::KnownRule) || has(ClaimClass::MurderPolicy) {
        Some(CapabilityStatus::RulesRecorded)
    } else {
        None
    }
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Ledger {
    #[serde(rename = "ledgerVersion")]
    version: u32,
    profiles: Vec<Profile>,
    pins: Vec<Pin>,
    evidence: Vec<Evidence>,
    claims: Vec<Claim>,
    capabilities: Vec<Capability>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[expect(dead_code, reason = "schema fields checked by deserialization")]
struct Profile {
    id: String,
    kind: String,
    lifecycle: String,
    revision: u32,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[expect(dead_code, reason = "schema fields checked by deserialization")]
struct Pin {
    role: String,
    kind: String,
    name: String,
    revision: Option<String>,
    version: Option<String>,
    module_path: Option<String>,
    licence: String,
    retrieved: String,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[expect(dead_code, reason = "schema fields checked by deserialization")]
struct Evidence {
    id: String,
    subject: Subject,
    reporter: Option<String>,
    locator: String,
    upstream_id: Option<String>,
    basis: String,
    source_kind: String,
}
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Subject {
    Role(String),
    Section { path: String, section: String },
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[expect(dead_code, reason = "schema fields checked by deserialization")]
struct Claim {
    id: String,
    element: String,
    profiles: Vec<String>,
    class: ClaimClass,
    statement: String,
    evidence: Vec<String>,
    tracker: Option<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum ClaimClass {
    KnownRule,
    Assumption,
    OpenGap,
    Unsupported,
    MurderPolicy,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Capability {
    id: String,
    profile: String,
    elements: Vec<String>,
    status: CapabilityStatus,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum CapabilityStatus {
    Blocked,
    AssumptionDependent,
    RulesRecorded,
}

fn parse_committed_ledger() -> Result<Ledger, serde_json::Error> {
    serde_json::from_str(include_str!("../docs/contracts/evidence-ledger.json"))
}

#[test]
fn committed_ledger_is_consistent() -> Result<(), Box<dyn std::error::Error>> {
    let ledger = parse_committed_ledger()?;
    assert_eq!(
        problems(&ledger),
        Vec::<String>::new(),
        "committed evidence ledger should satisfy every consistency rule"
    );
    assert_eq!(ledger.version, 1, "ledger format version should be 1");
    assert_ledger_is_populated(&ledger);
    Ok(())
}

fn assert_ledger_is_populated(l: &Ledger) {
    let kinds: BTreeSet<&str> = l.profiles.iter().map(|p| p.kind.as_str()).collect();
    let classes: BTreeSet<ClaimClass> = l.claims.iter().map(|c| c.class).collect();
    assert_eq!(kinds.len(), 2, "ledger should hold both profile kinds");
    assert_eq!(classes.len(), 5, "ledger should hold every claim class");
    let blocked = l
        .capabilities
        .iter()
        .any(|c| c.status == CapabilityStatus::Blocked);
    assert!(blocked, "ledger should hold a blocked capability");
}

#[rstest]
#[case::no_claims(&[], None)]
#[case::known_rule(&[KnownRule], Some(CapabilityStatus::RulesRecorded))]
#[case::murder_policy(&[MurderPolicy], Some(CapabilityStatus::RulesRecorded))]
#[case::unsupported_only(&[Unsupported], None)]
#[case::assumption(&[Assumption], Some(CapabilityStatus::AssumptionDependent))]
#[case::open_gap(&[OpenGap], Some(CapabilityStatus::Blocked))]
#[case::assumption_with_known_rule(&[KnownRule, Assumption], Some(CapabilityStatus::AssumptionDependent))]
#[case::open_gap_mixed_with_others(&[KnownRule, Assumption, OpenGap], Some(CapabilityStatus::Blocked))]
fn status_is_the_worst_class(
    #[case] classes: &[ClaimClass],
    #[case] expected: Option<CapabilityStatus>,
) {
    assert_eq!(
        derive_status(classes),
        expected,
        "status for {classes:?} should be {expected:?}"
    );
}

#[derive(Clone, Copy)]
enum Fault {
    DanglingEvidence,
    MissingPin,
    KnownRuleWithoutEvidence,
    ElementWithoutClaims,
    GapWithoutCapability,
    WrongStatus,
}

#[rstest]
#[case::dangling_evidence_reference(Fault::DanglingEvidence, "CL-TUPLE-KEY")]
#[case::missing_pin_role(Fault::MissingPin, "loro-repo")]
#[case::known_rule_without_evidence(Fault::KnownRuleWithoutEvidence, "CL-TUPLE-KEY")]
#[case::required_element_without_claims(Fault::ElementWithoutClaims, "version-summary")]
#[case::open_gap_dropped_from_capability(Fault::GapWithoutCapability, "CL-META-READER-GAP")]
#[case::wrong_capability_status(Fault::WrongStatus, "reader-merge")]
fn seeded_fault_is_reported(
    #[case] fault: Fault,
    #[case] expected: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut ledger = parse_committed_ledger()?;
    apply_fault(fault, &mut ledger)?;
    assert_fault_reported(&ledger, expected);
    Ok(())
}

fn assert_fault_reported(l: &Ledger, expected: &str) {
    let reported = problems(l);
    assert_that!(
        reported.join("\n").as_str(),
        contains_substring(expected),
        "reported problems should name {expected}: {reported:?}"
    );
}

fn apply_fault(fault: Fault, l: &mut Ledger) -> Result<(), String> {
    match fault {
        Fault::DanglingEvidence => claim_mut(l, "CL-TUPLE-KEY")?
            .evidence
            .push(String::from("E-NO-SUCH")),
        Fault::MissingPin => l.pins.retain(|p| p.role != "loro-repo"),
        Fault::KnownRuleWithoutEvidence => claim_mut(l, "CL-TUPLE-KEY")?.evidence.clear(),
        Fault::ElementWithoutClaims => l.claims.retain(|c| c.element != "version-summary"),
        Fault::GapWithoutCapability => capability_mut(l, "reader-session-catalogue-coverage")?
            .elements
            .clear(),
        Fault::WrongStatus => {
            capability_mut(l, "reader-merge")?.status = CapabilityStatus::RulesRecorded;
        }
    }
    Ok(())
}

fn claim_mut<'a>(l: &'a mut Ledger, id: &str) -> Result<&'a mut Claim, String> {
    l.claims
        .iter_mut()
        .find(|c| c.id == id)
        .ok_or_else(|| format!("ledger should contain claim {id}"))
}

fn capability_mut<'a>(l: &'a mut Ledger, id: &str) -> Result<&'a mut Capability, String> {
    l.capabilities
        .iter_mut()
        .find(|c| c.id == id)
        .ok_or_else(|| format!("ledger should contain capability {id}"))
}
