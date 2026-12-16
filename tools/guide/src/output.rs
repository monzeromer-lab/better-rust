//! Builds every generated file from the parsed chapters.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

use crate::highlight;
use crate::parse::{Chapter, Level, Remark, Rule, Sample};

/// Where a rule comes from.
#[derive(Debug, Clone, Deserialize)]
pub struct Citation {
    pub code: String,
    pub title: String,
    pub url: String,
    /// The rule's number in ANSSI's 2020 PDF.
    pub pdf: Option<String>,
}

/// An organisation, as `content/sources.toml` describes it.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Source {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub title: String,
    pub url: String,
    pub version: String,
    pub license: String,
    pub about: String,
    /// How many rules cite it. Counted, never written by hand.
    #[serde(default)]
    pub rules: usize,
}

/// A file offered for copying on the Setup page.
#[derive(Debug, Clone, Serialize)]
pub struct SetupFile {
    pub name: String,
    pub language: String,
    pub code: String,
    pub html: String,
}

/// Everything under `content/`, read and parsed.
#[derive(Debug)]
pub struct Guide {
    pub chapters: Vec<Chapter>,
    pub citations: BTreeMap<String, Citation>,
    pub sources: Vec<Source>,
    pub setup: Vec<SetupFile>,
    /// The site's address, with no slash at the end. An agent reads the index
    /// on its own, so the links in it need the whole address.
    pub site: String,
}

/// Generated files: path from the project root, and contents.
pub type Files = BTreeMap<String, String>;

#[derive(Serialize)]
struct Span {
    text: String,
    code: bool,
}

#[derive(Serialize)]
struct CodeView {
    language: String,
    code: String,
    html: String,
}

#[derive(Serialize)]
struct CitationView {
    org: String,
    code: String,
    title: String,
    url: String,
    pdf: String,
}

#[derive(Serialize)]
struct RuleView {
    id: String,
    slug: String,
    chapter: String,
    group: String,
    title: String,
    spans: Vec<Span>,
    level: Level,
    why: String,
    enforce: Vec<String>,
    optional: Vec<String>,
    avoid: Option<CodeView>,
    prefer: Option<CodeView>,
    except: String,
    note: String,
    differs: String,
    related: Vec<String>,
    sources: Vec<CitationView>,
}

#[derive(Serialize)]
struct IndexEntry {
    id: String,
    spans: Vec<Span>,
    level: Level,
    slug: String,
    group: String,
    orgs: Vec<String>,
    /// Lower-case text that the search box looks in.
    find: String,
    differs: String,
}

#[derive(Serialize)]
struct ChapterSummary {
    slug: String,
    title: String,
    lead: String,
    group: String,
    count: usize,
}

impl Guide {
    /// Checks that ids are unique and that every reference leads somewhere.
    ///
    /// # Errors
    ///
    /// Returns an error naming the first rule with a problem.
    pub fn validate(&self) -> Result<()> {
        let mut seen = BTreeSet::new();
        for rule in self.rules() {
            ensure!(seen.insert(&rule.id), "rule {} appears twice", rule.id);
            for key in &rule.sources {
                self.citation(key)
                    .with_context(|| format!("in rule {}", rule.id))?;
            }
            for id in &rule.related {
                let known = *id != rule.id && self.rules().any(|r| r.id == *id);
                ensure!(known, "rule {} can't be related to {id:?}", rule.id);
                let back = self
                    .rules()
                    .any(|r| r.id == *id && r.related.contains(&rule.id));
                ensure!(
                    !back,
                    "{id} and {} list each other, once is enough",
                    rule.id
                );
            }
            for lint in &rule.optional {
                ensure!(
                    !self.setup_has(lint),
                    "{lint} is in the setup file, so rule {} can list it under `enforce:`",
                    rule.id
                );
            }
        }
        for key in self.citations.keys() {
            let used = self.rules().any(|r| r.sources.contains(key));
            ensure!(used, "citation {key:?} is not used by any rule");
        }
        Ok(())
    }

    /// Builds every generated file.
    ///
    /// # Errors
    ///
    /// Returns an error if a citation is missing or JSON can't be written.
    pub fn files(&self) -> Result<Files> {
        let mut files = Files::new();
        let rules = self
            .chapters
            .iter()
            .flat_map(|c| c.rules.iter().map(move |r| self.rule_view(c, r)));
        let rules = rules.collect::<Result<Vec<_>>>()?;
        files.insert("src/data/rules.json".into(), json(&rules)?);
        files.insert("src/data/contents.json".into(), json(&self.contents())?);
        files.insert("src/data/index.json".into(), json(&self.index()?)?);
        files.insert(
            "src/data/sources.json".into(),
            json(&self.counted_sources())?,
        );
        files.insert("src/data/setup.json".into(), json(&self.setup)?);

        files.insert("public/rules.json".into(), self.public_json()?);
        files.insert("public/llms.txt".into(), self.llms_txt()?);
        files.insert("public/better-rust.md".into(), self.compact()?);
        files.insert("public/skill/better-rust/SKILL.md".into(), self.skill()?);

        let mut full = String::from(INTRO);
        for chapter in &self.chapters {
            let text = self.chapter_markdown(chapter)?;
            full.push_str(&text);
            let path = format!("public/skill/better-rust/references/{}.md", chapter.slug);
            files.insert(path, text);
            for rule in &chapter.rules {
                files.insert(
                    format!("public/rules/{}.md", rule.id),
                    self.rule_markdown(rule, 1)?,
                );
            }
        }
        full.push_str(CREDIT);
        files.insert("public/llms-full.txt".into(), full);
        Ok(files)
    }

    /// The rules related to `rule`, whichever of the two says so.
    fn related(&self, rule: &Rule) -> Vec<&Rule> {
        self.rules()
            .filter(|r| rule.related.contains(&r.id) || r.related.contains(&rule.id))
            .collect()
    }

    /// Whether the setup file turns `lint` on. A line that starts with `#` doesn't.
    fn setup_has(&self, lint: &str) -> bool {
        let name = lint.rsplit("::").next().unwrap_or(lint);
        self.setup
            .iter()
            .filter(|f| f.name == "lints.toml")
            .flat_map(|f| f.code.lines())
            .any(|l| l.split(' ').next() == Some(name))
    }

    fn rules(&self) -> impl Iterator<Item = &Rule> {
        self.chapters.iter().flat_map(|c| &c.rules)
    }

    fn citation(&self, key: &str) -> Result<(&Source, &Citation)> {
        let citation = self
            .citations
            .get(key)
            .with_context(|| format!("no citation {key:?}"))?;
        let org = key.split(':').next().unwrap_or_default();
        let source = self.sources.iter().find(|s| s.key == org);
        Ok((
            source.with_context(|| format!("no source {org:?}"))?,
            citation,
        ))
    }

    /// Turns each rule id in `text` into a link to that rule.
    fn link(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for Rule { id, .. } in self.rules() {
            text = text.replace(id, &format!("[{id}](/rules/{id})"));
        }
        text
    }

    fn rule_view(&self, chapter: &Chapter, rule: &Rule) -> Result<RuleView> {
        let sources = rule.sources.iter().map(|key| {
            let (source, citation) = self.citation(key)?;
            Ok(CitationView {
                org: source.name.clone(),
                code: citation.code.clone(),
                title: citation.title.replace('`', ""),
                url: citation.url.clone(),
                pdf: citation.pdf.clone().unwrap_or_default(),
            })
        });
        Ok(RuleView {
            id: rule.id.clone(),
            slug: chapter.slug.clone(),
            chapter: chapter.title.clone(),
            group: chapter.group.clone(),
            title: rule.title.replace('`', ""),
            spans: spans(&rule.title),
            level: rule.level,
            why: self.link(&rule.why),
            enforce: rule.enforce.clone(),
            optional: rule.optional.clone(),
            avoid: rule.avoid.as_ref().map(code_view),
            prefer: rule.prefer.as_ref().map(code_view),
            except: self.link(rule.except.as_deref().unwrap_or_default()),
            note: self.link(rule.note.as_deref().unwrap_or_default()),
            differs: self.link(rule.differs.as_deref().unwrap_or_default()),
            related: self.related(rule).iter().map(|r| r.id.clone()).collect(),
            sources: sources.collect::<Result<_>>()?,
        })
    }

    fn contents(&self) -> Vec<ChapterSummary> {
        let summary = |c: &Chapter| ChapterSummary {
            slug: c.slug.clone(),
            title: c.title.clone(),
            lead: c.lead.clone(),
            group: c.group.clone(),
            count: c.rules.len(),
        };
        self.chapters.iter().map(summary).collect()
    }

    fn index(&self) -> Result<Vec<IndexEntry>> {
        let mut index = Vec::new();
        for chapter in &self.chapters {
            for rule in &chapter.rules {
                let mut orgs = Vec::new();
                let mut find = format!("{} {} {}", rule.id, rule.title, rule.why);
                for key in &rule.sources {
                    let (source, citation) = self.citation(key)?;
                    if !orgs.contains(&source.name) {
                        orgs.push(source.name.clone());
                    }
                    let pdf = citation.pdf.as_deref().unwrap_or_default();
                    write!(find, " {} {} {pdf}", source.name, citation.code)?;
                }
                find.push(' ');
                find.push_str(&rule.enforce.join(" "));
                find.push(' ');
                find.push_str(&rule.optional.join(" "));
                index.push(IndexEntry {
                    id: rule.id.clone(),
                    spans: spans(&rule.title),
                    level: rule.level,
                    slug: chapter.slug.clone(),
                    group: chapter.group.clone(),
                    orgs,
                    find: find.replace('`', "").to_lowercase(),
                    differs: self.link(rule.differs.as_deref().unwrap_or_default()),
                });
            }
        }
        Ok(index)
    }

    fn counted_sources(&self) -> Vec<Source> {
        let count = |s: &Source| {
            let cites = |key: &String| key.split(':').next() == Some(s.key.as_str());
            self.rules().filter(|r| r.sources.iter().any(cites)).count()
        };
        self.sources
            .iter()
            .map(|s| Source {
                rules: count(s),
                ..s.clone()
            })
            .collect()
    }

    /// One rule as Markdown, its heading at `level`.
    fn rule_markdown(&self, rule: &Rule, level: usize) -> Result<String> {
        let mut out = format!("{} {} {}\n\n", "#".repeat(level), rule.id, rule.title);
        writeln!(out, "Level: {}", rule.level.label())?;
        if !rule.enforce.is_empty() {
            writeln!(out, "Checked by: {}", ticks(&rule.enforce))?;
        }
        if !rule.optional.is_empty() {
            let lints = ticks(&rule.optional);
            writeln!(out, "Can be checked by, but off in the setup file: {lints}")?;
        }
        writeln!(out, "\n{}", rule.why)?;
        for (name, sample) in [("Avoid", &rule.avoid), ("Prefer", &rule.prefer)] {
            if let Some(sample) = sample {
                let Sample { language, code, .. } = sample;
                writeln!(out, "\n{name}:\n\n```{language}\n{code}\n```")?;
                if !sample.remarks.is_empty() {
                    out.push('\n');
                }
                for Remark { about, text, .. } in &sample.remarks {
                    writeln!(out, "- `{about}`: {text}")?;
                }
            }
        }
        for (name, text) in [
            ("Exceptions", &rule.except),
            ("Note", &rule.note),
            ("Where sources differ", &rule.differs),
        ] {
            if let Some(text) = text {
                writeln!(out, "\n{name}: {text}")?;
            }
        }
        let related = self.related(rule);
        if !related.is_empty() {
            out.push_str("\nSee also:\n");
            for Rule { id, title, .. } in related {
                writeln!(out, "- {id} {title}")?;
            }
        }
        out.push_str("\nSources:\n");
        for key in &rule.sources {
            let (source, citation) = self.citation(key)?;
            let gap = if citation.code.is_empty() { "" } else { " " };
            write!(out, "- {}{gap}{}: ", source.name, citation.code)?;
            writeln!(out, "[{}]({})", citation.title, citation.url)?;
        }
        Ok(out)
    }

    fn chapter_markdown(&self, chapter: &Chapter) -> Result<String> {
        let mut out = format!("# {}\n\n{}\n\n", chapter.title, chapter.lead);
        for rule in &chapter.rules {
            out.push_str(&self.rule_markdown(rule, 2)?);
            out.push('\n');
        }
        Ok(out)
    }

    /// Every rule on one line, grouped by chapter.
    fn one_liners(&self) -> Result<String> {
        let mut out = String::new();
        for chapter in &self.chapters {
            out.push_str("\n## ");
            out.push_str(&chapter.title);
            out.push_str("\n\n");
            for rule in &chapter.rules {
                let checks = if rule.enforce.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", ticks(&rule.enforce))
                };
                let label = rule.level.label().to_uppercase();
                writeln!(out, "- {} {label}: {}{checks}", rule.id, rule.title)?;
            }
        }
        Ok(out)
    }

    fn compact(&self) -> Result<String> {
        Ok(format!(
            "# Better Rust: the rules in brief\n\n{LEVELS}\nEach rule names the lint or command \
             that checks it, if there is one. The full rule lists its exceptions.\n{}{CREDIT}",
            self.one_liners()?
        ))
    }

    fn llms_txt(&self) -> Result<String> {
        let site = &self.site;
        let mut out = format!(
            "{INTRO}## Start here\n\n\
             - [The rules in brief]({site}/better-rust.md): one line a rule\n\
             - [The full guide]({site}/llms-full.txt): every rule, example and source\n\
             - [All rules as JSON]({site}/rules.json): for tools\n\n## Rules\n\n\
             Each rule has a page of its own. Fetch only the ones you need.\n\n"
        );
        for rule in self.rules() {
            let Rule { id, title, .. } = rule;
            writeln!(out, "- [{id}]({site}/rules/{id}.md): {title}")?;
        }
        out.push_str(CREDIT);
        Ok(out)
    }

    fn skill(&self) -> Result<String> {
        let mut out = format!(
            "---\nname: better-rust\ndescription: Rules for writing, reviewing and refactoring \
             Rust, drawn from ANSSI, NIST, Microsoft, Google, AWS and the Rust project. Use when \
             working on .rs files or Cargo.toml, and above all on errors and panics, unsafe code, \
             FFI, async, dependencies or untrusted input.\nlicense: CC-BY-4.0 for the text, MIT for the code \
             examples\n---\n\n# Better Rust\n\n{LEVELS}\n\
             ## How to use this\n\n\
             1. Before you write code, read the reference file for the area you're working in.\n\
             2. Follow every rule marked MUST. If you break one on purpose, name its id in a \
             comment and say why.\n\
             3. When you review, cite the id with each finding, such as `ERR-02`.\n\
             4. Before you finish, run `cargo fmt --check`, \
             `cargo clippy --all-targets --all-features -- -D warnings` and `cargo test`. Run \
             `cargo +nightly miri test` if you touched `unsafe`.\n\n## Reference files\n\n"
        );
        for Chapter {
            slug, title, lead, ..
        } in &self.chapters
        {
            writeln!(out, "- [{title}](references/{slug}.md): {lead}")?;
        }
        out.push_str(&self.one_liners()?);
        out.push_str(CREDIT);
        Ok(out)
    }

    fn public_json(&self) -> Result<String> {
        #[derive(Serialize)]
        struct Public<'a> {
            id: &'a str,
            title: &'a str,
            level: Level,
            chapter: &'a str,
            why: &'a str,
            checked_by: &'a [String],
            optional_checks: &'a [String],
            avoid: Option<&'a str>,
            avoid_remarks: Vec<PublicRemark<'a>>,
            prefer: Option<&'a str>,
            prefer_remarks: Vec<PublicRemark<'a>>,
            exceptions: Option<&'a str>,
            note: Option<&'a str>,
            sources_differ: Option<&'a str>,
            related: Vec<&'a str>,
            sources: Vec<PublicSource<'a>>,
        }
        #[derive(Serialize)]
        struct PublicRemark<'a> {
            code: &'a str,
            remark: &'a str,
        }
        #[derive(Serialize)]
        struct PublicSource<'a> {
            organisation: &'a str,
            code: &'a str,
            title: &'a str,
            url: &'a str,
        }
        fn remarks(sample: Option<&Sample>) -> Vec<PublicRemark<'_>> {
            let all = sample.into_iter().flat_map(|s| &s.remarks);
            all.map(|r| PublicRemark {
                code: &r.about,
                remark: &r.text,
            })
            .collect()
        }
        let mut rules = Vec::new();
        for chapter in &self.chapters {
            for rule in &chapter.rules {
                let sources = rule.sources.iter().map(|key| {
                    let (source, c) = self.citation(key)?;
                    let Citation {
                        code, title, url, ..
                    } = c;
                    Ok(PublicSource {
                        organisation: &source.name,
                        code,
                        title,
                        url,
                    })
                });
                rules.push(Public {
                    id: &rule.id,
                    title: &rule.title,
                    level: rule.level,
                    chapter: &chapter.title,
                    why: &rule.why,
                    checked_by: &rule.enforce,
                    optional_checks: &rule.optional,
                    avoid: rule.avoid.as_ref().map(|s| s.code.as_str()),
                    avoid_remarks: remarks(rule.avoid.as_ref()),
                    prefer: rule.prefer.as_ref().map(|s| s.code.as_str()),
                    prefer_remarks: remarks(rule.prefer.as_ref()),
                    exceptions: rule.except.as_deref(),
                    note: rule.note.as_deref(),
                    sources_differ: rule.differs.as_deref(),
                    related: self.related(rule).iter().map(|r| r.id.as_str()).collect(),
                    sources: sources.collect::<Result<_>>()?,
                });
            }
        }
        json(&rules)
    }
}

const LEVELS: &str = "Levels: MUST means breaking the rule risks undefined behaviour, a security \
hole, an outage, lost data or a build nobody can reproduce. SHOULD means follow it unless you can say why \
not. CONSIDER means weigh it up.\n\nWhen two rules pull \
apart, the first of these wins: sound, correct, secure, clear, fast.\n";

const INTRO: &str = "# Better Rust\n\n> Rules for writing Rust, each one linked to the government \
or company guideline it comes from. The levels are this guide's own judgement.\n\n";

/// Ends each file an agent or a reader may copy on its own, so that the credit
/// the licence asks for goes with it.
const CREDIT: &str = "\nText by Monzer Omer, CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/). \
Code examples and setup files, MIT. From https://github.com/monzeromer-lab/better-rust\n";

/// Reads a setup file, taking its language from its extension.
///
/// # Errors
///
/// Returns an error if the extension is not one the site can colour.
pub fn setup_file(name: &str, text: &str) -> Result<SetupFile> {
    let language = match name.rsplit('.').next() {
        Some("toml") => "toml",
        Some("sh") => "bash",
        Some("md") => "markdown",
        other => bail!("{name}: no language for extension {other:?}"),
    };
    let code = text.trim_end().to_owned();
    // In Markdown a `#` is a heading, not a comment.
    let html = match language {
        "markdown" => highlight::escape(&code),
        _ => highlight::html(language, &code),
    };
    Ok(SetupFile {
        name: name.to_owned(),
        language: language.to_owned(),
        code,
        html: block(&html, &[]),
    })
}

/// A block the keyboard can scroll, with each remark under its line. `html`
/// must be escaped already.
fn block(html: &str, remarks: &[Remark]) -> String {
    let mut out = String::from("<pre tabindex=\"0\"><code>");
    for (i, line) in html.split('\n').enumerate() {
        let here: Vec<_> = remarks.iter().filter(|r| r.line == i).collect();
        let on = if here.is_empty() { "" } else { " line--on" };
        out.extend(["<span class=\"line", on, "\">", line, "\n</span>"]);
        for remark in here {
            let pad = " ".repeat(remark.column);
            let carets = "^".repeat(remark.about.chars().count());
            let text = highlight::escape(&remark.text);
            write!(
                out,
                "<span class=\"remark\"><span class=\"remark__at\" aria-hidden=\"true\">\
                 {pad}{carets}</span><span class=\"remark__text\"><span class=\"remark__pad\" \
                 aria-hidden=\"true\">{pad}</span><span>{text}</span></span></span>"
            )
            .expect("writing to a String never fails");
        }
    }
    out.push_str("</code></pre>");
    out
}

fn code_view(sample: &Sample) -> CodeView {
    CodeView {
        language: sample.language.clone(),
        code: sample.code.clone(),
        html: block(
            &highlight::html(&sample.language, &sample.code),
            &sample.remarks,
        ),
    }
}

/// Splits a title at its backticks.
fn spans(title: &str) -> Vec<Span> {
    let pieces = title.split('`').enumerate();
    let spans = pieces.map(|(i, text)| Span {
        text: text.to_owned(),
        code: i % 2 == 1,
    });
    spans.filter(|s| !s.text.is_empty()).collect()
}

fn ticks(items: &[String]) -> String {
    items
        .iter()
        .map(|i| format!("`{i}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn json<T: Serialize>(value: &T) -> Result<String> {
    let mut text = serde_json::to_string_pretty(value).context("could not write JSON")?;
    text.push('\n');
    Ok(text)
}
