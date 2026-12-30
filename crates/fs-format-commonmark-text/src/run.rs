//! The run of text that is being built: its characters, the open marks and the closed ones.
//!
//! Pattern: Builder (one run at a time; positions are counted in characters, never in bytes).

use crate::problem::{MARKS_MAX, TextProblem};
use crate::tree::{Inline, Mark, MarkKind};

/// A mark that has begun and not ended.
struct Open {
    kind: MarkKind,
    start: usize,
}

/// A run under construction.
#[derive(Default)]
pub(crate) struct Run {
    text: String,
    chars: usize,
    open: Vec<Open>,
    marks: Vec<Mark>,
}

impl Run {
    /// Appends characters.
    pub(crate) fn push(&mut self, text: &str) {
        self.text.push_str(text);
        self.chars += text.chars().count();
    }

    /// Nothing was written and no mark is open.
    pub(crate) fn is_empty(&self) -> bool {
        self.text.is_empty() && self.open.is_empty() && self.marks.is_empty()
    }

    /// A mark begins here.
    pub(crate) fn begin(&mut self, kind: MarkKind) {
        self.open.push(Open {
            kind,
            start: self.chars,
        });
    }

    /// The last mark that began ends here; a mark over no characters is dropped.
    ///
    /// # Errors
    /// More than [`MARKS_MAX`] marks.
    pub(crate) fn end(&mut self) -> Result<(), TextProblem> {
        let Some(open) = self.open.pop() else {
            return Ok(());
        };
        if open.start < self.chars {
            if self.marks.len() == MARKS_MAX {
                return Err(TextProblem::TooManyMarks);
            }
            self.marks.push(Mark {
                kind: open.kind,
                start: open.start,
                end: self.chars,
            });
        }
        Ok(())
    }

    /// A mark over the characters just written by `text`.
    ///
    /// # Errors
    /// More than [`MARKS_MAX`] marks.
    pub(crate) fn span(&mut self, kind: MarkKind, text: &str) -> Result<(), TextProblem> {
        self.begin(kind);
        self.push(text);
        self.end()
    }

    /// The finished run (marks still open are closed at the end of the text).
    ///
    /// # Errors
    /// More than [`MARKS_MAX`] marks.
    pub(crate) fn finish(mut self) -> Result<Inline, TextProblem> {
        while !self.open.is_empty() {
            self.end()?;
        }
        Ok(Inline {
            text: self.text,
            marks: self.marks,
        })
    }
}
