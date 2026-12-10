//! The append-only label store.
//!
//! A label file is JSONL without header, one [`Label`] per line, in the order
//! they were written. The API can append and read; it has no update and no
//! delete, and [`import`] only adds lines. What counts for a position is
//! computed by [`effective`], never by editing the file.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::OpenOptions;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

/// Who made a label. Precedence, highest first: owner, panel (once adopted),
/// rule, auto.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Owner,
    Panel,
    Rule,
    Auto,
}

/// A pick chooses among proposals; a verdict judges a proposal or a
/// position (for example a mistake review). Only picks are ever read as the
/// choice for a position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Pick,
    Verdict,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Choice {
    /// The id of the proposal chosen.
    Proposal(String),
    /// None of the proposals.
    None,
    /// An edited proposal, in the game's own format.
    Edited(Value),
}

/// A mistake a labeller found in a proposal.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mistake {
    pub proposal: String,
    pub taxonomy: String,
    #[serde(default)]
    pub guidelines: Vec<String>,
    #[serde(default)]
    pub cells: Value,
    /// The fact the mistake rests on.
    pub fact: String,
    /// Does the fact hold when checked? `None`: not checked yet.
    #[serde(default)]
    pub holds: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Label {
    pub pid: String,
    pub theme_version: u32,
    pub source: Source,
    pub kind: Kind,
    pub choice: Choice,
    #[serde(default)]
    pub comment: String,
    pub round: u32,
    /// When it was made, as text (ISO 8601); part of a label's identity.
    pub at: String,
    #[serde(default)]
    pub confident: Option<bool>,
    #[serde(default)]
    pub flag: Option<bool>,
    #[serde(default)]
    pub mistakes: Vec<Mistake>,
    #[serde(default)]
    pub provenance: Value,
}

/// Appends one line. Creates the file if needed.
pub fn append(path: &Path, label: &Label) -> io::Result<()> {
    let mut line = serde_json::to_string(label).map_err(io::Error::other)?;
    line.push('\n');
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(line.as_bytes())
}

/// Reads every label, in file order. A missing file is an empty store; a
/// line that does not parse is an error, never skipped.
pub fn read(path: &Path) -> io::Result<Vec<Label>> {
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut out = Vec::new();
    for (i, line) in BufReader::new(file).lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let label = serde_json::from_str(&line).map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}: line {}: {e}", path.display(), i + 1),
            )
        })?;
        out.push(label);
    }
    Ok(out)
}

fn rank(source: Source, panel_adopted: bool) -> Option<u8> {
    match source {
        Source::Owner => Some(3),
        Source::Panel if panel_adopted => Some(2),
        Source::Panel => None,
        Source::Rule => Some(1),
        Source::Auto => Some(0),
    }
}

/// The label that counts for each position: among picks only, of the highest
/// source (owner, then panel if `panel_adopted`, then rule, then auto), the
/// latest by `at`; records with the same `at` are ordered by file order, the
/// later line winning. `at` must be ISO 8601 in UTC (`2026-12-10T09:30:00Z`),
/// which sorts correctly as text, so a label imported late but made earlier
/// never overrides a newer one. An owner record is never overridden by any
/// other source; only a later owner record replaces it. Verdicts are never
/// picks and never count here; a panel's picks are ignored until it is
/// adopted. `theme_version`: `Some(v)` keeps only labels of that version,
/// `None` keeps all.
pub fn effective(
    labels: &[Label],
    panel_adopted: bool,
    theme_version: Option<u32>,
) -> BTreeMap<String, &Label> {
    let mut best: BTreeMap<String, (u8, &Label)> = BTreeMap::new();
    for label in labels {
        if label.kind != Kind::Pick || theme_version.is_some_and(|v| label.theme_version != v) {
            continue;
        }
        let Some(r) = rank(label.source, panel_adopted) else {
            continue;
        };
        match best.get(&label.pid) {
            Some(&(have, kept)) if have > r || (have == r && kept.at > label.at) => {}
            _ => {
                best.insert(label.pid.clone(), (r, label));
            }
        }
    }
    best.into_iter().map(|(pid, (_, l))| (pid, l)).collect()
}

fn identity(l: &Label) -> (String, Source, Kind, u32, String) {
    (l.pid.clone(), l.source, l.kind, l.round, l.at.clone())
}

/// Appends the labels of `new` that are not in the file yet (same pid,
/// source, kind, round and `at`), once each, in order. Existing lines are never
/// read back and rewritten, dropped or altered: the file is only opened for
/// append. Returns how many labels were added.
pub fn import(path: &Path, new: &[Label]) -> io::Result<usize> {
    let mut seen: BTreeSet<_> = read(path)?.iter().map(identity).collect();
    let mut added = 0;
    for label in new {
        if seen.insert(identity(label)) {
            append(path, label)?;
            added += 1;
        }
    }
    Ok(added)
}

#[cfg(test)]
mod tests;
