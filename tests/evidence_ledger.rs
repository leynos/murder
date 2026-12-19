//! Consistency checks for the committed Flock evidence ledger.
//!
//! These tests parse `docs/contracts/evidence-ledger.json` into a typed model,
//! check the six invariants the `ExecPlan` defines, and show that the status
//! rule and each check reject a seeded fault.

use std::collections::BTreeSet;

use checks::{apply_fault, problems};
use googletest::prelude::{assert_that, eq};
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
#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
#[expect(dead_code, reason = "schema fields checked by deserialization")]
struct Profile {
    id: String,
    kind: String,
    lifecycle: String,
    revision: u32,
}
#[derive(Debug, Deserialize, Clone)]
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
#[derive(Debug, Deserialize, Clone)]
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
#[derive(Debug, Deserialize, Clone)]
#[serde(untagged)]
enum Subject {
    Role(String),
    Section { path: String, section: String },
}
#[derive(Debug, Deserialize, Clone)]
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
#[derive(Debug, Deserialize, Clone)]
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

#[test]
fn every_status_subset_is_derived() {
    let classes = [KnownRule, Assumption, OpenGap, Unsupported, MurderPolicy];
    for mask in 0u8..(1u8 << classes.len()) {
        let subset: Vec<ClaimClass> = classes
            .iter()
            .enumerate()
            .filter(|(bit, _)| mask & (1u8 << bit) != 0)
            .map(|(_, class)| *class)
            .collect();
        let has = |class| subset.contains(&class);
        let expected = if has(OpenGap) {
            Some(CapabilityStatus::Blocked)
        } else if has(Assumption) {
            Some(CapabilityStatus::AssumptionDependent)
        } else if has(KnownRule) || has(MurderPolicy) {
            Some(CapabilityStatus::RulesRecorded)
        } else {
            None
        };
        assert_eq!(
            derive_status(&subset),
            expected,
            "status for {subset:?} should be {expected:?}"
        );
    }
}

#[test]
fn decision_item_outside_log_is_rejected() {
    let doc = "## Decision log\n\n- D4. Inside.\n\n## Outcomes\n\n- D9. Outside.\n";
    assert!(
        checks::section_in(doc, "Decision log D4"),
        "an item in the decision log should resolve"
    );
    assert!(
        !checks::section_in(doc, "Decision log D9"),
        "an item outside the decision log should not resolve"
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
    BadSection(&'static str, &'static str),
    GitRevision(char, usize),
    BlankPackageVersion,
    UnsupportedRequiredElement,
    MurderPolicyWithoutDecision,
    KnownRuleReportedOnly,
    DuplicateIdentifiers,
    GapWithoutTracker,
    CapabilityWithoutClaims,
    BadRole,
    Reporter(&'static str, Option<&'static str>),
    UpstreamId(&'static str, Option<&'static str>),
    ClaimProfiles(&'static str, &'static [&'static str]),
    CapabilityUnknownProfile,
    PinUnknownKind,
    ElementProfile(&'static str, &'static str),
    DuplicateProfilePin,
}

#[rstest]
#[case::dangling_evidence_reference(Fault::DanglingEvidence, &["claim CL-TUPLE-KEY: unknown evidence E-NO-SUCH"])]
#[case::missing_pin_role(Fault::MissingPin, &["pin loro-repo: appears 0 times"])]
#[case::known_rule_without_evidence(Fault::KnownRuleWithoutEvidence, &["claim CL-TUPLE-KEY: needs a direct upstream basis"])]
#[case::required_element_without_claims(Fault::ElementWithoutClaims, &["reader profile: no claim for version-summary"])]
#[case::open_gap_dropped_from_capability(Fault::GapWithoutCapability, &["open-gap CL-META-READER-GAP: unlisted in lody-flock-0.5.0-reader-candidate"])]
#[case::wrong_capability_status(Fault::WrongStatus, &["capability reader-merge: wrong status"])]
#[case::missing_section(Fault::BadSection("M-1", "§99. Missing"), &["evidence M-1: bad section docs/murder-design.md"])]
#[case::missing_decision(Fault::BadSection("M-PLAN-D4", "Decision log D999"), &["evidence M-PLAN-D4: bad section docs/execplans/1-1-1-initial-reader-profile-and-evidence-ledger.md"])]
#[case::short_git_revision(Fault::GitRevision('a', 39), &["pin lody: wrong shape for git-revision"])]
#[case::uppercase_git_revision(Fault::GitRevision('A', 40), &["pin lody: wrong shape for git-revision"])]
#[case::non_hex_git_revision(Fault::GitRevision('g', 40), &["pin lody: wrong shape for git-revision"])]
#[case::blank_package_version(Fault::BlankPackageVersion, &["pin flock: wrong shape for npm-package"])]
#[case::unsupported_required_element(Fault::UnsupportedRequiredElement, &["reader profile: no claim for snapshot"])]
#[case::murder_policy_without_decision(Fault::MurderPolicyWithoutDecision, &["claim CL-MERGE-POLICY-CONFLICT: needs murder-decision"])]
#[case::known_rule_reported_only(Fault::KnownRuleReportedOnly, &["claim CL-MERGE-EQUAL-CLOCK: needs a direct upstream basis"])]
#[case::duplicate_identifiers(Fault::DuplicateIdentifiers, &["duplicate evidence E-U1", "duplicate claim CL-MERGE-LWW", "duplicate capability reader-merge"])]
#[case::gap_without_tracker(Fault::GapWithoutTracker, &["open-gap CL-META-READER-GAP: no tracker"])]
#[case::capability_without_claims(Fault::CapabilityWithoutClaims, &["capability reader-typed-failure: no required claim"])]
#[case::bad_role(Fault::BadRole, &["evidence E-U0: bad role no-such-role"])]
#[case::stray_reporter_missing_upstream(Fault::Reporter("E-U0", None), &["evidence E-U0: stray reporter"])]
#[case::stray_reporter_non_upstream(Fault::Reporter("M-1", Some("lody-docs")), &["evidence M-1: stray reporter"])]
#[case::bad_reporter(Fault::Reporter("E-U0", Some("no-such-role")), &["evidence E-U0: bad reporter no-such-role"])]
#[case::stray_upstream_id_missing(Fault::UpstreamId("E-U0", None), &["evidence E-U0: stray upstream id"])]
#[case::stray_upstream_id_non_upstream(Fault::UpstreamId("M-1", Some("E-U0")), &["evidence M-1: stray upstream id"])]
#[case::claim_without_profile(Fault::ClaimProfiles("CL-TUPLE-KEY", &[]), &["claim CL-TUPLE-KEY: no profile"])]
#[case::claim_unknown_profile(Fault::ClaimProfiles("CL-TUPLE-KEY", &["no-such-profile"]), &["claim CL-TUPLE-KEY: unknown profile no-such-profile"])]
#[case::capability_unknown_profile(Fault::CapabilityUnknownProfile, &["capability reader-merge: unknown profile"])]
#[case::unknown_pin_kind(Fault::PinUnknownKind, &["pin lody: unknown kind archive"])]
#[case::kind_cover_profile_scope(Fault::ElementProfile("delta", "lody-flock-0.5.0-authoring-unqualified"), &["reader profile: no claim for delta"])]
#[case::status_profile_filter(Fault::ElementProfile("failure", "lody-flock-0.5.0-authoring-unqualified"), &["capability reader-typed-failure: no required claim"])]
#[case::duplicate_profile_and_pin(Fault::DuplicateProfilePin, &["duplicate profile lody-flock-0.5.0-reader-candidate", "duplicate pin lody"])]
fn seeded_fault_is_reported(
    #[case] fault: Fault,
    #[case] expected: &[&str],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut ledger = parse_committed_ledger()?;
    apply_fault(fault, &mut ledger)?;
    let reported = problems(&ledger);
    for line in expected {
        assert_that!(
            reported.iter().any(|p| p == line),
            eq(true),
            "expected {line:?} in {reported:?}"
        );
    }
    Ok(())
}

fn clear_capability(l: &mut Ledger, id: &str) -> Result<(), String> {
    item_mut(&mut l.capabilities, id)?.elements.clear();
    Ok(())
}

trait Ident {
    fn ident(&self) -> &str;
}

impl Ident for Claim {
    fn ident(&self) -> &str { &self.id }
}
impl Ident for Capability {
    fn ident(&self) -> &str { &self.id }
}
impl Ident for Evidence {
    fn ident(&self) -> &str { &self.id }
}
impl Ident for Pin {
    fn ident(&self) -> &str { &self.role }
}

fn item_mut<'a, T: Ident>(items: &'a mut [T], id: &str) -> Result<&'a mut T, String> {
    items
        .iter_mut()
        .find(|item| item.ident() == id)
        .ok_or_else(|| format!("ledger should contain {id}"))
}

fn section_mut<'a>(l: &'a mut Ledger, id: &str) -> Result<&'a mut String, String> {
    match &mut item_mut(&mut l.evidence, id)?.subject {
        Subject::Section { section, .. } => Ok(section),
        Subject::Role(_) => Err(format!("evidence {id} should have a section subject")),
    }
}
