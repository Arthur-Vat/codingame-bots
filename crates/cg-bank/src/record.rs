//! Stage files: JSONL whose first line is a header.
//!
//! ```text
//! {"kind":"header","stage":"measure","theme":"opening","theme_version":1,
//!  "tool_commit":"...","seeds":{"master":20261211},"data_commit":"...",
//!  "inputs":[{"file":"proposals.jsonl","fnv64":"0123456789abcdef"}],
//!  "split_salt":"...","extra":{}}
//! ```
//!
//! Compatibility: adding a field to a record or to `extra` is compatible, and
//! a reader that must pass unknown fields on keeps the record as a
//! `serde_json::Value`; renaming or removing a field is not, and needs a new
//! `theme_version`.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::Path;

/// A stage's input file and its fingerprint when the stage ran.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Input {
    pub file: String,
    /// 16 lowercase hexadecimal digits of [`fnv64`].
    pub fnv64: String,
}

/// First line of every stage file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Header {
    /// Always `"header"`.
    pub kind: String,
    pub stage: String,
    pub theme: String,
    pub theme_version: u32,
    pub tool_commit: String,
    #[serde(default)]
    pub seeds: BTreeMap<String, u64>,
    #[serde(default)]
    pub data_commit: String,
    #[serde(default)]
    pub inputs: Vec<Input>,
    #[serde(default)]
    pub split_salt: String,
    #[serde(default)]
    pub extra: Value,
}

impl Header {
    pub fn new(stage: &str, theme: &str, theme_version: u32) -> Self {
        Self {
            kind: "header".to_string(),
            stage: stage.to_string(),
            theme: theme.to_string(),
            theme_version,
            tool_commit: String::new(),
            seeds: BTreeMap::new(),
            data_commit: String::new(),
            inputs: Vec::new(),
            split_salt: String::new(),
            extra: Value::Object(Default::default()),
        }
    }
}

/// FNV-1a, 64 bits.
pub fn fnv64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The fingerprint of a file: [`fnv64`] of its bytes as 16 hex digits.
pub fn fingerprint(path: &Path) -> io::Result<String> {
    Ok(format!("{:016x}", fnv64(&std::fs::read(path)?)))
}

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// Writes the header, then one line per record.
pub fn write_jsonl(
    path: &Path,
    header: &Header,
    records: impl Iterator<Item = impl Serialize>,
) -> io::Result<()> {
    let mut out = BufWriter::new(File::create(path)?);
    let bad = |e: serde_json::Error| invalid(e.to_string());
    serde_json::to_writer(&mut out, header).map_err(bad)?;
    out.write_all(b"\n")?;
    for record in records {
        serde_json::to_writer(&mut out, &record).map_err(bad)?;
        out.write_all(b"\n")?;
    }
    out.flush()
}

/// Reads a stage file: its header and its records. Blank lines are skipped;
/// a first line that is not a header is an error.
pub fn read_jsonl<T: DeserializeOwned>(path: &Path) -> io::Result<(Header, Vec<T>)> {
    let name = path.display();
    let mut lines = BufReader::new(File::open(path)?).lines();
    let first = lines
        .next()
        .ok_or_else(|| invalid(format!("{name}: empty file")))??;
    let header: Header =
        serde_json::from_str(&first).map_err(|e| invalid(format!("{name}: header: {e}")))?;
    if header.kind != "header" {
        return Err(invalid(format!("{name}: first line is not a header")));
    }
    let mut records = Vec::new();
    for (i, line) in lines.enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let record = serde_json::from_str(&line)
            .map_err(|e| invalid(format!("{name}: line {}: {e}", i + 2)))?;
        records.push(record);
    }
    Ok((header, records))
}

/// Refuses, naming the file, when an input of the header (a file of `dir`)
/// has changed since the stage ran, or is missing.
pub fn check_inputs(header: &Header, dir: &Path) -> io::Result<()> {
    for input in &header.inputs {
        let now = fingerprint(&dir.join(&input.file))
            .map_err(|e| invalid(format!("input {}: {e}", input.file)))?;
        if now != input.fnv64 {
            return Err(invalid(format!(
                "input {} changed: header says {}, file is {}",
                input.file, input.fnv64, now
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
