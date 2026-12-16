//! `cargo run` writes the generated files. `cargo run -- --check` writes
//! nothing and fails if any of them is out of date.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use guide::output::{Citation, Guide, Source, setup_file};
use guide::parse;
use serde::Deserialize;

/// The folders that hold nothing but generated files.
const OWNED: [&str; 3] = ["src/data", "public/rules", "public/skill"];

#[derive(Deserialize)]
struct Sources {
    source: Vec<Source>,
}

/// What we need from `webfluent.app.json`.
#[derive(Deserialize)]
struct App {
    meta: Meta,
}

#[derive(Deserialize)]
struct Meta {
    site_url: String,
}

fn main() -> Result<()> {
    let check = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("--check") => true,
        Some(other) => bail!("unknown argument {other:?}; the only one is --check"),
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let guide = read(&root)?;
    guide.validate()?;
    let files = guide.files()?;

    let mut stale = Vec::new();
    for owned in OWNED {
        for path in list(&root.join(owned))? {
            let name = path.strip_prefix(&root)?.to_string_lossy().into_owned();
            if !files.contains_key(&name) {
                stale.push(name);
            }
        }
    }
    let leftovers = stale.len();
    for (name, text) in &files {
        if fs::read_to_string(root.join(name)).ok().as_ref() != Some(text) {
            stale.push(name.clone());
        }
    }

    if check {
        ensure!(
            stale.is_empty(),
            "out of date, run `cargo run`:\n  {}",
            stale.join("\n  ")
        );
        println!("{} generated files are up to date", files.len());
        return Ok(());
    }
    for (i, name) in stale.iter().enumerate() {
        let path = root.join(name);
        if i < leftovers {
            fs::remove_file(&path).with_context(|| format!("could not remove {name}"))?;
        } else if let Some(text) = files.get(name) {
            let folder = path.parent().context("a generated file has a folder")?;
            fs::create_dir_all(folder).with_context(|| format!("could not create {name}"))?;
            fs::write(&path, text).with_context(|| format!("could not write {name}"))?;
        }
    }
    println!("{} files, {} changed", files.len(), stale.len());
    Ok(())
}

fn read(root: &Path) -> Result<Guide> {
    let content = root.join("content");
    let mut chapters = Vec::new();
    for path in list(&content.join("chapters"))? {
        let chapter = parse::chapter(&text(&path)?);
        chapters.push(chapter.with_context(|| path.display().to_string())?);
    }
    let mut setup = Vec::new();
    for path in list(&content.join("setup"))? {
        let name = path
            .file_name()
            .context("a file has a name")?
            .to_string_lossy();
        setup.push(setup_file(&name, &text(&path)?)?);
    }
    let citations: BTreeMap<String, Citation> =
        serde_json::from_str(&text(&content.join("citations.json"))?).context("citations.json")?;
    let sources: Sources =
        toml::from_str(&text(&content.join("sources.toml"))?).context("sources.toml")?;
    let app: App = serde_json::from_str(&text(&root.join("webfluent.app.json"))?)
        .context("webfluent.app.json")?;
    Ok(Guide {
        chapters,
        citations,
        sources: sources.source,
        setup,
        site: app.meta.site_url,
    })
}

fn text(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("could not read {}", path.display()))
}

/// Every file under `folder`, sorted. Empty if the folder doesn't exist.
fn list(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    if !folder.exists() {
        return Ok(files);
    }
    let entries = fs::read_dir(folder).with_context(|| folder.display().to_string())?;
    for entry in entries {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(list(&path)?);
        } else {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}
