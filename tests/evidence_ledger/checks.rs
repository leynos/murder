//! Invariant checks over the typed Flock evidence ledger.

use std::collections::BTreeSet;

use super::{Capability, Claim, ClaimClass, Evidence, Ledger, Pin, Subject, derive_status};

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
    let wanted = section.trim();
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
    let is_heading = |title: &str| {
        !title.is_empty()
            && text.lines().any(|raw| {
                let trimmed = raw.trim();
                trimmed.starts_with('#') && trimmed.trim_start_matches('#').trim() == title
            })
    };
    wanted.strip_prefix("Decision log ").map_or_else(
        || is_heading(wanted.trim_start_matches('§').trim()),
        |id| {
            let item = format!("- {id}.");
            is_heading("Decision log") && text.lines().any(|raw| raw.trim().starts_with(&item))
        },
    )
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
