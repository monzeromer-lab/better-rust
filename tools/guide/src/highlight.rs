//! A small highlighter for Rust, TOML and shell. It escapes everything it
//! writes, so its output is safe to place in a page as HTML.

use std::fmt::Write;

const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "const", "crate", "dyn", "else", "enum", "extern", "fn", "for", "if",
    "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "safe",
    "self", "Self", "static", "struct", "super", "trait", "type", "unsafe", "use", "where",
    "while", "true", "false",
];

/// Returns `code` as HTML, with `<span class="tok-…">` around each token
/// that has a colour.
#[must_use]
pub fn html(language: &str, code: &str) -> String {
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    let mut rest = code;
    while let Some(first) = rest.chars().next() {
        let (class, len) = token(language, rest, first);
        let (text, tail) = rest.split_at(len);
        push(&mut out, class, text);
        rest = tail;
    }
    out
}

/// The class of the token `text` starts with, and its length in bytes.
fn token(language: &str, text: &str, first: char) -> (&'static str, usize) {
    let rust = language == "rust";
    let line = text.find('\n').unwrap_or(text.len());
    if (rust && text.starts_with("//")) || (!rust && first == '#') {
        return ("comment", line);
    }
    if rust && (text.starts_with("#[") || text.starts_with("#![")) {
        return ("attr", attribute(text));
    }
    if first == '"' {
        return ("string", quoted(text, '"'));
    }
    if rust && first == '\'' {
        return quote(text);
    }
    if first.is_ascii_digit() {
        return (
            "number",
            span(text, |c| c.is_ascii_alphanumeric() || c == '_'),
        );
    }
    if first.is_alphabetic() || first == '_' {
        let len = span(text, |c| {
            c.is_alphanumeric() || c == '_' || (!rust && c == '-')
        });
        return (word(language, text, len), len);
    }
    ("", first.len_utf8())
}

fn word(language: &str, rest: &str, len: usize) -> &'static str {
    let (word, after) = rest.split_at(len);
    if language == "rust" {
        if RUST_KEYWORDS.contains(&word) {
            return "keyword";
        }
        if word.starts_with(char::is_uppercase) {
            let constant = word.len() > 1 && !word.contains(char::is_lowercase);
            return if constant { "number" } else { "type" };
        }
        if after.starts_with('(') || after.starts_with('!') && !after.starts_with("!=") {
            return "call";
        }
    } else if language == "toml" && after.trim_start().starts_with('=') {
        return "call";
    }
    ""
}

fn span(text: &str, keep: impl Fn(char) -> bool) -> usize {
    text.find(|c| !keep(c)).unwrap_or(text.len())
}

fn attribute(text: &str) -> usize {
    let mut depth = 0_u32;
    for (at, c) in text.char_indices() {
        match c {
            '[' => depth = depth.saturating_add(1),
            ']' if depth == 1 => return at.saturating_add(1),
            ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    text.len()
}

fn quoted(text: &str, quote: char) -> usize {
    let mut escaped = false;
    for (at, c) in text.char_indices().skip(1) {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == quote {
            return at.saturating_add(1);
        }
    }
    text.len()
}

/// A character such as `'a'`, or a lifetime such as `'a`.
fn quote(text: &str) -> (&'static str, usize) {
    let mut chars = text.chars().skip(1);
    let (first, second) = (chars.next(), chars.next());
    if first == Some('\\') || second == Some('\'') {
        return ("string", quoted(text, '\''));
    }
    let name = span(text.get(1..).unwrap_or_default(), |c| {
        c.is_alphanumeric() || c == '_'
    });
    ("type", name.saturating_add(1))
}

fn push(out: &mut String, class: &str, text: &str) {
    // A token can run over several lines. Each line gets a span of its own,
    // so that the result can be split into lines.
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let line = escape(line);
        if class.is_empty() || line.is_empty() {
            out.push_str(&line);
        } else {
            write!(out, "<span class=\"tok-{class}\">{line}</span>")
                .expect("writing to a String never fails");
        }
    }
}

/// Escapes text for use in HTML.
#[must_use]
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(html: &str) -> String {
        let mut text = String::new();
        let mut tag = false;
        for c in html.chars() {
            match c {
                '<' => tag = true,
                '>' if tag => tag = false,
                _ if !tag => text.push(c),
                _ => {}
            }
        }
        let text = text
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"");
        text.replace("&amp;", "&")
    }

    #[test]
    fn colouring_never_changes_the_text() {
        for code in [
            "fn f<'a>(x: &'a str) -> char { '\\'' } // <done> \"é\"",
            "let s = \"unfinished",
            "#[unsafe(no_mangle)]\npub extern \"C\" fn f() {}",
            "#[unclosed\n\nover lines",
            "'",
        ] {
            assert_eq!(plain(&html("rust", code)), code);
        }
    }

    #[test]
    fn markup_in_code_is_escaped() {
        assert!(!html("rust", "\"<script>\"").contains("<script>"));
        assert!(!html("bash", "cat <file> | x").contains("<file>"));
    }
}
