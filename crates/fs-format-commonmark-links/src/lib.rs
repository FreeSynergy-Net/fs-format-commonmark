//! The markdown format: the commands written as links in a text.
//!
//! Pattern: Adapter (`CommonMark` events to the one `Command`); the target text grammar is the one of
//! `fs-format-target`, so every notation gives the same bytes.

mod error;
mod read;

pub use error::{MarkdownError, Problem};
pub use read::{DEPTH_MAX, DOCUMENT_MAX, FOUND_MAX, Found, commands, destination_command};

/// The name of this format in a refusal (`markdown-syntax`).
pub const FORMAT_NAME: &str = "markdown";
