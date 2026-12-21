//! Invariant checks and seeded faults over the typed Flock evidence ledger.

use std::collections::BTreeSet;

use super::{
    Capability,
    CapabilityStatus,
    Claim,
    ClaimClass,
    Evidence,
    Fault,
    Ledger,
    Pin,
    Subject,
    clear_capability,
    derive_status,
    item_mut,
    section_mut,
};

type Ids<'a> = BTreeSet<&'a str>;

const ROLES: [&str; 5] = ["lody", "lody-docs", "flock", "loro-repo", "streams-adapter"];
const DIRECT: [&str; 5] = [
    "upstream-read",
    "upstream-checked",
    "upstream-observed",
    "upstream-declared",
    "upstream-documented",
];
fn is_upstream(basis: &str) -> bool { basis == "upstream-reported" || DIRECT.contains(&basis) }
const READER_REQUIRED: [&str; 6] = [
    "snapshot",
    "delta",
    "tuple-key",
    "clock",
    "tombstone",
    "version-summary",
];
const REQUIRED: [(&str, &[&str]); 2] = [
    ("reader", &READER_REQUIRED),
    ("authoring", &["clock", "delta", "snapshot"]),
];

/// Returns a message for every consistency rule the ledger breaks.
pub(super) fn problems(l: &Ledger) -> Vec<String> {
    [refs(l), pins(l), basis(l), cover(l), gaps(l), status(l)].concat()
}

fn ids<'a>(items: impl IntoIterator<Item = &'a str>) -> Ids<'a> { items.into_iter().collect() }

fn dup<'a>(kind: &str, ids: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    ids.into_iter()
        .filter(|id| !seen.insert(*id))
        .map(|id| format!("duplicate {kind} {id}"))
        .collect()
}

fn refs(l: &Ledger) -> Vec<String> {
    let profiles = ids(l.profiles.iter().map(|p| p.id.as_str()));
    let roles = ids(l.pins.iter().map(|p| p.role.as_str()));
    let facts = ids(l.evidence.iter().map(|e| e.id.as_str()));
    let mut out: Vec<String> = [
        dup("profile", l.profiles.iter().map(|p| p.id.as_str())),
        dup("pin", l.pins.iter().map(|p| p.role.as_str())),
        dup("evidence", l.evidence.iter().map(|e| e.id.as_str())),
        dup("claim", l.claims.iter().map(|c| c.id.as_str())),
        dup("capability", l.capabilities.iter().map(|c| c.id.as_str())),
    ]
    .concat();
    for e in &l.evidence {
        out.extend(item_refs(e, &roles));
    }
    for c in &l.claims {
        out.extend(claim_refs(c, &profiles, &facts));
    }
    for c in &l.capabilities {
        if !profiles.contains(c.profile.as_str()) {
            out.push(format!("capability {}: unknown profile", c.id));
        }
    }
    out
}

fn item_refs(e: &Evidence, roles: &Ids) -> Vec<String> {
    let id = e.id.as_str();
    let up = is_upstream(&e.basis);
    let subject = match &e.subject {
        Subject::Role(r) if !roles.contains(r.as_str()) => {
            Some(format!("evidence {id}: bad role {r}"))
        }
        Subject::Section { path, section } if !section_exists(path, section) => {
            Some(format!("evidence {id}: bad section {path}"))
        }
        _ => None,
    };
    let reporter = e.reporter.as_deref().filter(|r| !roles.contains(r));
    [
        subject,
        (up != e.reporter.is_some()).then(|| format!("evidence {id}: stray reporter")),
        (up != e.upstream_id.is_some()).then(|| format!("evidence {id}: stray upstream id")),
        reporter.map(|r| format!("evidence {id}: bad reporter {r}")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn section_exists(path: &str, section: &str) -> bool {
    let text = match path {
        "docs/murder-design.md" => include_str!("../../docs/murder-design.md"),
        "docs/adrs/adr-0001-native-flock-implementation.md" => {
            include_str!("../../docs/adrs/adr-0001-native-flock-implementation.md")
        }
        "docs/adrs/adr-0002-host-owned-transport-and-authority.md" => {
            include_str!("../../docs/adrs/adr-0002-host-owned-transport-and-authority.md")
        }
        "docs/contracts/replica-boundary.md" => {
            include_str!("../../docs/contracts/replica-boundary.md")
        }
        "docs/execplans/1-1-1-initial-reader-profile-and-evidence-ledger.md" => {
            include_str!("../../docs/execplans/1-1-1-initial-reader-profile-and-evidence-ledger.md")
        }
        _ => return false,
    };
    section_in(text, section)
}

/// Returns whether a section reference resolves in the supplied document.
pub(super) fn section_in(text: &str, section: &str) -> bool {
    let wanted = section.trim();
    let item = wanted
        .strip_prefix("Decision log ")
        .map(|id| format!("- {id}."));
    let title = wanted.trim_start_matches('§').trim();
    let mut in_log = false;
    for line in prose_lines(text) {
        if let Some(heading) = heading_title(line) {
            in_log = heading == "Decision log";
            if item.is_none() && heading == title {
                return true;
            }
        } else if in_log && item.as_ref().is_some_and(|prefix| line.starts_with(prefix)) {
            return true;
        }
    }
    false
}

// Only ATX headings in the referenced documents carry section titles.
fn heading_title(line: &str) -> Option<&str> {
    let title = line.trim_start_matches('#');
    let level = line.len() - title.len();
    ((1..=6).contains(&level) && title.starts_with(char::is_whitespace)).then(|| title.trim())
}

// Ignore examples when resolving both headings and decision items.
fn prose_lines(text: &str) -> impl Iterator<Item = &str> {
    let mut fence = None;
    text.lines().map(str::trim).filter(move |line| {
        let marker = line.chars().next();
        let rest = line.trim_start_matches(|c| Some(c) == marker);
        let width = line.len() - rest.len();
        if let Some((opening, minimum)) = fence {
            let matches_fence = marker == opening && width >= minimum;
            if matches_fence && rest.is_empty() {
                fence = None;
            }
            return false;
        }
        if matches!(marker, Some('`' | '~')) && width >= 3 {
            fence = Some((marker, width));
        }
        fence.is_none()
    })
}

fn claim_refs(c: &Claim, profiles: &Ids, facts: &Ids) -> Vec<String> {
    let id = c.id.as_str();
    let mut out = Vec::new();
    if c.profiles.is_empty() {
        out.push(format!("claim {id}: no profile"));
    }
    for p in c.profiles.iter().filter(|p| !profiles.contains(p.as_str())) {
        out.push(format!("claim {id}: unknown profile {p}"));
    }
    for r in c.evidence.iter().filter(|r| !facts.contains(r.as_str())) {
        out.push(format!("claim {id}: unknown evidence {r}"));
    }
    out
}

fn pins(l: &Ledger) -> Vec<String> {
    let missing = ROLES.into_iter().filter_map(|role| {
        let count = l.pins.iter().filter(|p| p.role == role).count();
        (count != 1).then(|| format!("pin {role}: appears {count} times"))
    });
    missing.chain(l.pins.iter().filter_map(pin_shape)).collect()
}

fn pin_shape(p: &Pin) -> Option<String> {
    let role = p.role.as_str();
    let shaped = match p.kind.as_str() {
        "git-revision" => p.revision.as_deref().is_some_and(is_git_revision),
        "npm-package" => p.version.as_deref().is_some_and(|v| !v.is_empty()),
        _ => return Some(format!("pin {role}: unknown kind {}", p.kind)),
    };
    (!shaped).then(|| format!("pin {role}: wrong shape for {}", p.kind))
}

fn is_git_revision(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

fn basis(l: &Ledger) -> Vec<String> {
    l.claims
        .iter()
        .filter_map(|c| {
            let (need, label): (&[&str], &str) = match c.class {
                ClaimClass::KnownRule => (&DIRECT, "a direct upstream basis"),
                ClaimClass::MurderPolicy => (&["murder-decision"], "murder-decision"),
                _ => return None,
            };
            let cited = c.evidence.iter().any(|w| {
                l.evidence
                    .iter()
                    .any(|e| e.id == *w && need.contains(&e.basis.as_str()))
            });
            (!cited).then(|| format!("claim {}: needs {label}", c.id))
        })
        .collect()
}

fn cover(l: &Ledger) -> Vec<String> {
    REQUIRED
        .into_iter()
        .flat_map(|(k, els)| kind_cover(l, k, els))
        .collect()
}

fn kind_cover(l: &Ledger, kind: &str, elements: &[&str]) -> Vec<String> {
    let Some(profile) = l.profiles.iter().find(|p| p.kind == kind) else {
        return vec![format!("ledger: no {kind} profile")];
    };
    elements
        .iter()
        .filter(|e| {
            !l.claims.iter().any(|c| {
                c.element == **e
                    && c.class != ClaimClass::Unsupported
                    && c.profiles.contains(&profile.id)
            })
        })
        .map(|e| format!("{kind} profile: no claim for {e}"))
        .collect()
}

fn gaps(l: &Ledger) -> Vec<String> {
    l.claims
        .iter()
        .filter(|c| c.class == ClaimClass::OpenGap)
        .flat_map(|c| gap_refs(l, c))
        .collect()
}

fn gap_refs(l: &Ledger, c: &Claim) -> Vec<String> {
    let mut out = Vec::new();
    if c.tracker.as_deref().is_none_or(|t| t.trim().is_empty()) {
        out.push(format!("open-gap {}: no tracker", c.id));
    }
    for p in &c.profiles {
        let listed = l
            .capabilities
            .iter()
            .any(|cap| cap.profile == *p && cap.elements.contains(&c.element));
        if !listed {
            out.push(format!("open-gap {}: unlisted in {p}", c.id));
        }
    }
    out
}

fn status(l: &Ledger) -> Vec<String> {
    l.capabilities
        .iter()
        .filter_map(|cap| status_of(l, cap))
        .collect()
}

fn status_of(l: &Ledger, cap: &Capability) -> Option<String> {
    let classes: Vec<ClaimClass> = l
        .claims
        .iter()
        .filter(|c| {
            c.class != ClaimClass::Unsupported
                && c.profiles.contains(&cap.profile)
                && cap.elements.contains(&c.element)
        })
        .map(|c| c.class)
        .collect();
    match derive_status(&classes) {
        None => Some(format!("capability {}: no required claim", cap.id)),
        Some(d) if d != cap.status => Some(format!("capability {}: wrong status", cap.id)),
        Some(_) => None,
    }
}

/// Applies a seeded fault to the parsed ledger.
pub(super) fn apply_fault(fault: Fault, l: &mut Ledger) -> Result<(), String> {
    match fault {
        Fault::DanglingEvidence => item_mut(&mut l.claims, "CL-TUPLE-KEY")?
            .evidence
            .push(String::from("E-NO-SUCH")),
        Fault::MissingPin => l.pins.retain(|p| p.role != "loro-repo"),
        Fault::KnownRuleWithoutEvidence => {
            item_mut(&mut l.claims, "CL-TUPLE-KEY")?.evidence.clear();
        }
        Fault::ElementWithoutClaims => l.claims.retain(|c| c.element != "version-summary"),
        Fault::GapWithoutCapability => clear_capability(l, "reader-session-catalogue-coverage")?,
        Fault::WrongStatus => {
            item_mut(&mut l.capabilities, "reader-merge")?.status = CapabilityStatus::RulesRecorded;
        }
        Fault::BadSection(id, value) => *section_mut(l, id)? = String::from(value),
        Fault::GitRevision(c, n) => {
            item_mut(&mut l.pins, "lody")?.revision = Some(c.to_string().repeat(n));
        }
        Fault::BlankPackageVersion => item_mut(&mut l.pins, "flock")?.version = Some(String::new()),
        Fault::UnsupportedRequiredElement => {
            l.claims
                .iter_mut()
                .for_each(|c| c.class = ClaimClass::Unsupported);
        }
        Fault::MurderPolicyWithoutDecision => {
            item_mut(&mut l.claims, "CL-MERGE-POLICY-CONFLICT")?.evidence =
                vec![String::from("E-U1")];
        }
        Fault::KnownRuleReportedOnly => {
            item_mut(&mut l.evidence, "E-CL10")?.basis = String::from("upstream-reported");
        }
        Fault::DuplicateIdentifiers => duplicate_identifiers(l)?,
        Fault::GapWithoutTracker => item_mut(&mut l.claims, "CL-META-READER-GAP")?.tracker = None,
        Fault::CapabilityWithoutClaims => clear_capability(l, "reader-typed-failure")?,
        Fault::BadRole => {
            item_mut(&mut l.evidence, "E-U0")?.subject =
                Subject::Role(String::from("no-such-role"));
        }
        Fault::Reporter(id, value) => {
            item_mut(&mut l.evidence, id)?.reporter = value.map(String::from);
        }
        Fault::UpstreamId(id, value) => {
            item_mut(&mut l.evidence, id)?.upstream_id = value.map(String::from);
        }
        Fault::ClaimProfiles(id, profiles) => {
            item_mut(&mut l.claims, id)?.profiles =
                profiles.iter().map(|p| String::from(*p)).collect();
        }
        Fault::CapabilityUnknownProfile => {
            item_mut(&mut l.capabilities, "reader-merge")?.profile =
                String::from("no-such-profile");
        }
        Fault::PinUnknownKind => {
            item_mut(&mut l.pins, "lody")?.kind = String::from("archive");
        }
        Fault::ElementProfile(element, profile) => {
            for claim in l.claims.iter_mut().filter(|c| c.element == element) {
                claim.profiles = vec![String::from(profile)];
            }
        }
        Fault::DuplicateProfilePin => duplicate_profile_and_pin(l)?,
    }
    Ok(())
}

fn duplicate_identifiers(l: &mut Ledger) -> Result<(), String> {
    let evidence = item_mut(&mut l.evidence, "E-U1")?.clone();
    l.evidence.push(evidence);
    let claim = item_mut(&mut l.claims, "CL-MERGE-LWW")?.clone();
    l.claims.push(claim);
    let capability = item_mut(&mut l.capabilities, "reader-merge")?.clone();
    l.capabilities.push(capability);
    Ok(())
}

fn duplicate_profile_and_pin(l: &mut Ledger) -> Result<(), String> {
    let profile = l
        .profiles
        .first()
        .cloned()
        .ok_or("ledger should contain a profile")?;
    l.profiles.push(profile);
    let pin = item_mut(&mut l.pins, "lody")?.clone();
    l.pins.push(pin);
    Ok(())
}
