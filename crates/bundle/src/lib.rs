//! Unpacks a bundle file: a text format where each entry is a header line
//! `== <path>` followed by the file's lines, written below a target directory.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

/// One file of a bundle.
#[derive(Debug, PartialEq)]
pub struct Entry {
    pub path: String,
    pub body: String,
}

/// Splits bundle text into entries.
pub fn parse(text: &str) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for line in text.lines() {
        if let Some(p) = line.strip_prefix("== ") {
            out.push(Entry {
                path: p.trim().to_string(),
                body: String::new(),
            });
        } else if let Some(e) = out.last_mut() {
            e.body.push_str(line);
            e.body.push('\n');
        }
    }
    out
}

/// Total number of lines in the entries' bodies.
pub fn line_count(entries: &[Entry]) -> usize {
    entries.iter().map(|e| e.body.lines().count()).sum()
}

/// Where an entry is written below `root`.
///
/// The entry must be a relative path made only of plain names (and `.`),
/// using `/` as separator.
pub fn target(root: &Path, entry: &str) -> io::Result<PathBuf> {
    let plain = Path::new(entry)
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    if entry.is_empty() || entry.starts_with('/') || entry.contains('\\') || !plain {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "bad entry path",
        ));
    }
    Ok(root.join(entry))
}

/// Writes every entry of `text` below `root` and returns the paths written.
pub fn unpack(root: &Path, text: &str) -> io::Result<Vec<PathBuf>> {
    if let Some(line) = text.lines().next().filter(|l| !l.starts_with("== ")) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("line 1: text before the first header: {line}"),
        ));
    }
    let mut written = Vec::new();
    let mut seen = HashSet::new();
    for e in parse(text) {
        // An entry with no lines is a placeholder in hand-written bundles; it writes nothing.
        if e.body.is_empty() {
            continue;
        }
        let named = |err: io::Error| io::Error::new(err.kind(), format!("{}: {err}", e.path));
        let p = target(root, &e.path).map_err(named)?;
        if !seen.insert(p.clone()) {
            return Err(named(io::Error::new(
                io::ErrorKind::InvalidInput,
                "duplicate entry",
            )));
        }
        if let Some(dir) = p.parent() {
            fs::create_dir_all(dir).map_err(named)?;
        }
        fs::write(&p, e.body).map_err(named)?;
        written.push(p);
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_no_lines_in_an_empty_bundle() {
        assert_eq!(line_count(&parse("")), 0);
    }

    #[test]
    fn counts_lines_across_entries() {
        assert_eq!(
            line_count(&parse("== a.txt\nhi\n== b/c.txt\none\ntwo\n")),
            3
        );
    }

    #[test]
    fn parses_entries() {
        let e = parse("== a.txt\nhi\n== b/c.txt\none\ntwo\n");
        assert_eq!(e.len(), 2);
        assert_eq!(
            e[1],
            Entry {
                path: "b/c.txt".into(),
                body: "one\ntwo\n".into()
            }
        );
    }

    #[test]
    fn refuses_absolute_paths() {
        assert!(target(Path::new("/out"), "/etc/passwd").is_err());
    }

    #[test]
    fn unpacks_below_root() {
        let root = std::env::temp_dir().join(format!("bundle-test-{}", std::process::id()));
        let w = unpack(&root, "== x/y.txt\nhello\n").unwrap();
        assert_eq!(fs::read_to_string(&w[0]).unwrap(), "hello\n");
        fs::remove_dir_all(&root).unwrap();
    }
}
