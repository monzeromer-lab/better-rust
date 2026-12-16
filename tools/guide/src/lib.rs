//! Turns the Markdown in `content/` into the data the site, `llms.txt` and
//! the agent skill are made from.

pub mod highlight;
pub mod output;
pub mod parse;

#[cfg(doctest)]
mod examples;
