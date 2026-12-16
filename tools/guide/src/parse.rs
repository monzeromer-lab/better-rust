//! Reads a chapter file: a heading, its `slug:` and `lead:`, then one `##`
//! section per rule.

use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;

/// How strongly a rule is meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Must,
    Should,
    Consider,
}

impl Level {
    fn parse(text: &str) -> Result<Self> {
        Ok(match text {
            "must" => Self::Must,
            "should" => Self::Should,
            "consider" => Self::Consider,
            other => bail!("unknown level {other:?}"),
        })
    }

    /// The word shown to a reader.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Must => "Must",
            Self::Should => "Should",
            Self::Consider => "Consider",
        }
    }
}

/// A fenced code sample, without the lines rustdoc hides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sample {
    pub language: String,
    pub code: String,
    pub remarks: Vec<Remark>,
}

/// A comment on one piece of a sample, shown under the line it is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remark {
    pub about: String,
    pub text: String,
    /// The line `about` is on, counted from 0.
    pub line: usize,
    /// How many characters come before `about` on its line.
    pub column: usize,
}

/// What a chapter is for. The site gives each group a colour.
const GROUPS: [&str; 5] = ["correct", "design", "safe", "healthy", "agents"];

#[derive(Debug, Clone)]
pub struct Rule {
    pub id: String,
    pub title: String,
    pub level: Level,
    pub enforce: Vec<String>,
    /// Lints that help but aren't in the setup file.
    pub optional: Vec<String>,
    pub sources: Vec<String>,
    /// Ids of rules to read next. One side of a pair is enough.
    pub related: Vec<String>,
    pub why: String,
    pub avoid: Option<Sample>,
    pub prefer: Option<Sample>,
    /// When the rule doesn't apply.
    pub except: Option<String>,
    pub note: Option<String>,
    pub differs: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Chapter {
    pub slug: String,
    pub title: String,
    pub lead: String,
    pub group: String,
    pub rules: Vec<Rule>,
}

/// Parses one chapter.
///
/// # Errors
///
/// Returns an error naming the rule if a field is missing or unknown.
pub fn chapter(text: &str) -> Result<Chapter> {
    let mut sections = split_headings(text, "## ").into_iter();
    let (_, head) = sections.next().context("empty chapter")?;
    let title = head
        .lines()
        .find_map(|l| l.strip_prefix("# "))
        .context("chapter has no `# ` title")?;
    let rules = sections
        .map(|(heading, body)| {
            rule(&heading, &body).with_context(|| format!("in rule {heading:?}"))
        })
        .collect::<Result<Vec<_>>>()?;
    let group = field(&head, "group").context("chapter has no group")?;
    ensure!(GROUPS.contains(&group.as_str()), "unknown group {group:?}");
    Ok(Chapter {
        group,
        slug: field(&head, "slug").context("chapter has no slug")?,
        title: title.to_owned(),
        lead: field(&head, "lead").context("chapter has no lead")?,
        rules,
    })
}

fn rule(heading: &str, body: &str) -> Result<Rule> {
    let (id, title) = heading.split_once(' ').context("expected `## ID Title`")?;
    let mut parts = split_headings(body, "### ").into_iter();
    let (_, intro) = parts.next().context("empty rule")?;

    let (meta, why) = intro
        .trim()
        .split_once("\n\n")
        .context("expected a blank line between the fields and the text")?;
    for line in meta.lines() {
        let known = ["level:", "enforce:", "optional:", "sources:", "related:"]
            .iter()
            .any(|k| line.starts_with(k));
        ensure!(known, "unknown field in {line:?}");
    }

    let mut rule = Rule {
        id: id.to_owned(),
        title: title.to_owned(),
        level: Level::parse(&field(meta, "level").context("no level")?)?,
        enforce: list(meta, "enforce"),
        optional: list(meta, "optional"),
        sources: list(meta, "sources"),
        related: list(meta, "related"),
        why: why.trim().to_owned(),
        avoid: None,
        prefer: None,
        except: None,
        note: None,
        differs: None,
    };
    ensure!(!rule.sources.is_empty(), "a rule needs at least one source");

    for (name, text) in parts {
        match name.as_str() {
            "Avoid" => rule.avoid = Some(sample(&text)?),
            "Prefer" => rule.prefer = Some(sample(&text)?),
            "Except" => rule.except = Some(text.trim().to_owned()),
            "Note" => rule.note = Some(text.trim().to_owned()),
            "Differs" => rule.differs = Some(text.trim().to_owned()),
            other => bail!("unknown section {other:?}"),
        }
    }
    Ok(rule)
}

/// Splits on lines that start with `marker`, ignoring those inside a fence.
/// The first item is whatever came before the first heading.
fn split_headings(text: &str, marker: &str) -> Vec<(String, String)> {
    let mut sections = vec![(String::new(), String::new())];
    let mut fenced = false;
    for line in text.lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        }
        match line.strip_prefix(marker) {
            Some(heading) if !fenced => sections.push((heading.trim().to_owned(), String::new())),
            _ => {
                if let Some((_, body)) = sections.last_mut() {
                    body.push_str(line);
                    body.push('\n');
                }
            }
        }
    }
    sections
}

fn field(text: &str, name: &str) -> Option<String> {
    text.lines()
        .find_map(|l| l.strip_prefix(name)?.strip_prefix(':'))
        .map(|v| v.trim().to_owned())
}

fn list(text: &str, name: &str) -> Vec<String> {
    let value = field(text, name).unwrap_or_default();
    value
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

fn sample(text: &str) -> Result<Sample> {
    let (info, (code, after)) = text
        .trim()
        .strip_prefix("```")
        .and_then(|t| t.split_once('\n'))
        .and_then(|(info, t)| Some((info, t.split_once("\n```")?)))
        .context("expected one fenced code block, then its remarks")?;
    let language = info.split(',').next().unwrap_or_default();
    ensure!(!language.is_empty(), "the code block names no language");

    // rustdoc compiles lines that start with `# ` but doesn't show them.
    let hidden = |l: &&str| language == "rust" && (*l == "#" || l.starts_with("# "));
    let code: Vec<&str> = code.lines().filter(|l| !hidden(l)).collect();
    let remarks = after
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| remark(l, &code))
        .collect::<Result<_>>()?;
    Ok(Sample {
        language: language.to_owned(),
        code: code.join("\n").trim_end().to_owned(),
        remarks,
    })
}

/// Reads ``> `code` what to say about it``. The code has to be in the sample
/// exactly once, so a remark can't outlive the line it is about.
fn remark(text: &str, code: &[&str]) -> Result<Remark> {
    let (about, text) = text
        .strip_prefix("> `")
        .and_then(|t| t.split_once("` "))
        .with_context(|| format!("expected \"> `code` remark\", got {text:?}"))?;
    let mut found = code
        .iter()
        .enumerate()
        .flat_map(|(line, l)| l.match_indices(about).map(move |(at, _)| (line, l, at)));
    let (line, whole, at) = found
        .next()
        .with_context(|| format!("no line of the sample has {about:?}"))?;
    ensure!(found.next().is_none(), "{about:?} is in the sample twice");
    Ok(Remark {
        about: about.to_owned(),
        text: text.to_owned(),
        line,
        column: whole.get(..at).unwrap_or_default().chars().count(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHAPTER: &str = "# Title\nslug: t\nlead: Lead.\ngroup: design\n\n## A-01 Do `x`\nlevel: must\n\
        sources: a:b, c:d\n\nWhy.\n\n### Prefer\n```rust,no_run\n# hidden();\n#[derive(Debug)]\n\
        struct S;\n## not a heading\n```\n> `S;` A remark\n\n### Except\nNot here.\n";

    #[test]
    fn reads_a_rule_and_hides_rustdoc_lines() {
        let chapter = chapter(CHAPTER).unwrap();
        let rule = &chapter.rules[0];
        assert_eq!((rule.id.as_str(), rule.title.as_str()), ("A-01", "Do `x`"));
        assert_eq!(rule.sources, ["a:b", "c:d"]);
        assert_eq!(rule.except.as_deref(), Some("Not here."));
        let code = &rule.prefer.as_ref().unwrap().code;
        assert_eq!(code, "#[derive(Debug)]\nstruct S;\n## not a heading");
    }

    #[test]
    fn a_rule_without_sources_is_refused() {
        let text = CHAPTER.replace("sources: a:b, c:d\n", "");
        let message = format!("{:#}", chapter(&text).unwrap_err());
        assert!(
            message.contains("A-01") && message.contains("source"),
            "{message}"
        );
    }

    #[test]
    fn a_remark_knows_where_its_code_is() {
        let chapter = chapter(CHAPTER).unwrap();
        let remark = &chapter.rules[0].prefer.as_ref().unwrap().remarks[0];
        assert_eq!((remark.line, remark.column), (1, 7));
        assert_eq!(remark.text, "A remark");
    }

    #[test]
    fn a_remark_on_missing_or_repeated_code_is_refused() {
        for about in ["> `gone` x", "> `e` x", "> no code"] {
            let text = CHAPTER.replace("> `S;` A remark", about);
            assert!(chapter(&text).is_err(), "{about}");
        }
    }

    #[test]
    fn an_unknown_field_is_refused() {
        let text = CHAPTER.replace("level: must", "levle: must");
        assert!(chapter(&text).is_err());
    }
}
