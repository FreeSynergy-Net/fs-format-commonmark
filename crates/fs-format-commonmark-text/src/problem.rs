//! Why a text is refused.
//!
//! Pattern: Value Object (a closed list of faults, each with a stable word).

use std::fmt;

/// The longest text read, in bytes (a code ceiling, the same as the link reader).
pub const DOCUMENT_MAX: usize = 1 << 20;
/// The deepest nesting of containers (a quote counts one, a list and its item count two).
pub const DEPTH_MAX: usize = 32;
/// The most blocks of a document, nested ones included.
pub const BLOCKS_MAX: usize = 10_000;
/// The most cells of one table.
pub const TABLE_CELLS_MAX: usize = 10_000;
/// The most marks over one run of text.
pub const MARKS_MAX: usize = 4096;

/// A refused text. The reader never panics on any input: it answers with one of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TextProblem {
    /// The text is longer than [`DOCUMENT_MAX`] bytes.
    DocumentTooLong,
    /// Lists or quotes are nested deeper than [`DEPTH_MAX`].
    TooDeep,
    /// More than [`BLOCKS_MAX`] blocks.
    TooManyBlocks,
    /// A table has more than [`TABLE_CELLS_MAX`] cells.
    TableTooBig,
    /// A run of text has more than [`MARKS_MAX`] marks.
    TooManyMarks,
}

impl TextProblem {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::DocumentTooLong => "document-too-long",
            Self::TooDeep => "too-deep",
            Self::TooManyBlocks => "too-many-blocks",
            Self::TableTooBig => "table-too-big",
            Self::TooManyMarks => "too-many-marks",
        }
    }
}

impl fmt::Display for TextProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for TextProblem {}
