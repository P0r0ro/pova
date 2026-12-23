//! The "what's new" box, shown once after pova is updated.
//!
//! The text comes from CHANGELOG.md, which is built into the binary, so every
//! release fills the box by itself.

const CHANGELOG: &str = include_str!("../CHANGELOG.md");

type Version = (u32, u32, u32);

/// One version's section of the changelog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    /// The part of the heading after the dash; may be empty.
    pub theme: String,
    pub notes: Vec<Note>,
}

/// One bullet: runs of text, `true` where the changelog has it in bold.
pub type Note = Vec<(String, bool)>;

fn parse_version(s: &str) -> Option<Version> {
    let mut parts = s.trim().split('.').map(|p| p.parse().ok());
    let v = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(v)
}

/// What to show someone who last ran `seen`, now that they run `current`:
/// every version they missed, newest first. Without a `seen` (it was only
/// recorded from 1.7.0 on) that is just the current one. Empty when there is
/// nothing to tell, for example after a downgrade.
pub fn since(seen: Option<&str>, current: &str) -> Vec<Release> {
    releases(CHANGELOG, seen, current)
}

fn releases(changelog: &str, seen: Option<&str>, current: &str) -> Vec<Release> {
    let Some(now) = parse_version(current) else {
        return Vec::new();
    };
    let seen = seen.and_then(parse_version);
    changelog
        .split("\n## ")
        .skip(1)
        .filter_map(|section| {
            let (heading, body) = section.split_once('\n').unwrap_or((section, ""));
            let (version, theme) = heading.split_once('—').unwrap_or((heading, ""));
            let v = parse_version(version)?;
            let missed = match seen {
                Some(seen) => v > seen && v <= now,
                None => v == now,
            };
            missed.then(|| Release {
                version: version.trim().to_string(),
                theme: theme.trim().to_string(),
                notes: notes(body),
            })
        })
        .filter(|r| !r.notes.is_empty())
        .collect()
}

/// The bullets of a section, with their wrapped lines joined.
fn notes(body: &str) -> Vec<Note> {
    let mut bullets: Vec<String> = Vec::new();
    let mut open = false;
    for line in body.lines() {
        if let Some(text) = line.strip_prefix("- ") {
            bullets.push(text.trim().to_string());
            open = true;
        } else if line.trim().is_empty() || !line.starts_with(' ') {
            open = false;
        } else if open && let Some(last) = bullets.last_mut() {
            let text = line.trim();
            last.push(' ');
            last.push_str(text.strip_prefix("- ").unwrap_or(text));
        }
    }
    bullets.iter().map(|b| runs(&plain(b))).collect()
}

/// Markdown links become their text, and code marks go away.
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('[') {
        let link = rest[start..].find("](").and_then(|mid| {
            let mid = start + mid;
            let end = mid + rest[mid..].find(')')?;
            // Not a link if another bracket opens first ("[keys] or [a](b)").
            (!rest[start + 1..mid].contains('[')).then_some((mid, end))
        });
        match link {
            Some((mid, end)) => {
                out.push_str(&rest[..start]);
                out.push_str(&rest[start + 1..mid]);
                rest = &rest[end + 1..];
            }
            None => {
                out.push_str(&rest[..=start]);
                rest = &rest[start + 1..];
            }
        }
    }
    out.push_str(rest);
    out.replace('`', "")
}

fn runs(text: &str) -> Note {
    text.split("**")
        .enumerate()
        .filter(|(_, part)| !part.is_empty())
        .map(|(i, part)| (part.to_string(), i % 2 == 1))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "# Changelog\n\n## Unreleased\n\n- Secret.\n\n## 1.7.0 — a box\n\n- **What's new.** Press `T`\n  or see [the docs](docs/keys.md).\n- Plain.\n\n## 1.6.1\n\n- **Fixed: a [keys] bug.**\n\n## 1.6.0 — colours\n\n- Colours.\n";

    fn versions(seen: Option<&str>, current: &str) -> Vec<String> {
        releases(LOG, seen, current).into_iter().map(|r| r.version).collect()
    }

    #[test]
    fn shows_every_missed_version_newest_first() {
        assert_eq!(versions(Some("1.6.0"), "1.7.0"), ["1.7.0", "1.6.1"]);
        assert_eq!(versions(Some("1.5.2"), "1.6.1"), ["1.6.1", "1.6.0"]);
        // Unknown last version: only the current one.
        assert_eq!(versions(None, "1.7.0"), ["1.7.0"]);
        // Nothing for the same version, a downgrade or nonsense.
        assert!(versions(Some("1.7.0"), "1.7.0").is_empty());
        assert!(versions(Some("1.7.0"), "1.6.0").is_empty());
        assert!(versions(None, "dev").is_empty());
    }

    #[test]
    fn markdown_becomes_plain_text_with_bold_parts() {
        let r = &releases(LOG, None, "1.7.0")[0];
        assert_eq!(r.theme, "a box");
        assert_eq!(
            r.notes[0],
            [
                ("What's new.".to_string(), true),
                (" Press T or see the docs.".to_string(), false)
            ]
        );
        assert_eq!(r.notes[1], [("Plain.".to_string(), false)]);
        let fixed = &releases(LOG, None, "1.6.1")[0];
        assert_eq!(fixed.theme, "");
        assert_eq!(fixed.notes[0], [("Fixed: a [keys] bug.".to_string(), true)]);
    }

    /// A release whose changelog section is missing would show no box.
    #[test]
    fn this_version_has_something_to_show() {
        let r = since(None, env!("CARGO_PKG_VERSION"));
        assert_eq!(r.len(), 1, "CHANGELOG.md needs a section for this version");
        for (text, _) in r[0].notes.iter().flatten() {
            assert!(
                !text.contains("**") && !text.contains('`') && !text.contains("]("),
                "{text}"
            );
        }
    }
}
