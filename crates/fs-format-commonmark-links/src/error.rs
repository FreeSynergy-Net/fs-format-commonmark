//! What can be wrong with a command written as a markdown link.
//!
//! Pattern: Value Object (a closed list of faults; the refusal text is derived from it, not written by hand).

use std::fmt;

use fs_core_command::{CommandError, FormatName, Refusal, RefusalCode};
use fs_format_target::TargetError;

use crate::FORMAT_NAME;

/// One fault of a markdown command.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// The text is longer than [`crate::DOCUMENT_MAX`].
    DocumentTooLong,
    /// More than [`crate::FOUND_MAX`] `fs:` links in one text.
    TooManyLinks,
    /// An `fs:` link or image holds another `fs:` link or image; the outer one is refused.
    NestedCommand,
    /// An `fs:` link or image is nested deeper than [`crate::DEPTH_MAX`] open items; it is refused as one item.
    TooDeep,
    /// The `fs:` target breaks the target grammar.
    Target(TargetError),
    /// The target is fine but the command is not (a bound of the command itself).
    Command(CommandError),
}

/// A refused markdown command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownError {
    problem: Problem,
}

impl MarkdownError {
    pub(crate) const fn new(problem: Problem) -> Self {
        Self { problem }
    }

    /// The fault.
    #[must_use]
    pub const fn problem(&self) -> &Problem {
        &self.problem
    }

    /// The refusal this fault gives (`markdown-syntax`, or the target's own code).
    ///
    /// # Panics
    /// Never: the format name is a fixed kebab word.
    #[must_use]
    pub fn refusal(&self) -> Refusal {
        let format = FormatName::parse(FORMAT_NAME).expect("a kebab format name");
        match &self.problem {
            Problem::Target(error) => error.refusal(&format),
            other => Refusal {
                code: RefusalCode::FormatSyntax(format),
                detail: Some(other.to_string()),
            },
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DocumentTooLong => f.write_str("the text is too long"),
            Self::TooManyLinks => f.write_str("too many fs: links in one text"),
            Self::NestedCommand => f.write_str("an fs: link holds another fs: link"),
            Self::TooDeep => f.write_str("an fs: link is nested too deep"),
            Self::Target(error) => error.fmt(f),
            Self::Command(error) => error.fmt(f),
        }
    }
}

impl fmt::Display for MarkdownError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.problem.fmt(f)
    }
}

impl std::error::Error for MarkdownError {}
