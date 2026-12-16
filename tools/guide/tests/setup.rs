//! The setup page tells people to copy its files into a project. These tests do
//! that with new projects, and check that Clippy accepts them.

use std::fs;
use std::path::Path;
use std::process::Command;

fn accepts_new_project(kind: &str) {
    let setup = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/setup");
    let read = |name: &str| fs::read_to_string(setup.join(name)).unwrap();
    let project = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("new_{kind}"));
    if project.exists() {
        fs::remove_dir_all(&project).unwrap();
    }

    run(Command::new("cargo")
        .args(["new", "--vcs", "none", &format!("--{kind}")])
        .arg(&project));
    let manifest = project.join("Cargo.toml");
    let mut text = fs::read_to_string(&manifest).unwrap();
    for part in ["lints.toml", "profile.toml"] {
        text.push_str(&read(part));
    }
    // Without this, the project would join the workspace it happens to be inside.
    text.push_str("\n[workspace]\n");
    fs::write(&manifest, text).unwrap();
    fs::write(project.join("clippy.toml"), read("clippy.toml")).unwrap();

    run(Command::new("cargo")
        .args(["clippy", "--all-targets", "--", "-D", "warnings"])
        .env_remove("CARGO_TARGET_DIR")
        .current_dir(&project));
}

fn run(command: &mut Command) {
    let output = command.output().unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{command:?} failed:\n{errors}");
}

#[test]
fn a_new_program_passes() {
    accepts_new_project("bin");
}

#[test]
fn a_new_library_passes() {
    accepts_new_project("lib");
}
