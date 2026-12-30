//! The tree a text becomes: blocks, runs of text and marks over them.
//!
//! Pattern: Composite (a list item and a quote hold blocks again). Plain data: no handler, no link followed. A mark is a range counted in
//! CHARACTERS (Unicode scalar values) of the run text, `start..end` with the end excluded, so the tree has no opinion about encodings.

use fs_core_command::Command;
use fs_format_commonmark_links::MarkdownError;

/// What a link is, as far as the format can tell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkKind {
    /// Any scheme other than `fs:`: data only, the drawer decides what is clickable.
    Ordinary,
    /// An `fs:` link that is a well-formed act (read by the one link reader of `fs-format-commonmark-links`).
    Command(Box<Command>),
    /// An `fs:` link whose command is refused: it is shown as text, never as an act.
    Refused(MarkdownError),
}

/// What a mark does to the characters it covers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkKind {
    /// Emphasis.
    Emphasis,
    /// Strong emphasis.
    Strong,
    /// Strike-through.
    Strike,
    /// A code span.
    Code,
    /// A link: the target as written and what it is.
    Link {
        /// The target exactly as written.
        href: String,
        /// What the target is.
        kind: LinkKind,
    },
}

/// A mark over `start..end` characters of a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// What it does.
    pub kind: MarkKind,
    /// The first character.
    pub start: usize,
    /// One past the last character.
    pub end: usize,
}

/// A run of text with its marks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inline {
    /// The characters.
    pub text: String,
    /// The marks over them, in the order they close.
    pub marks: Vec<Mark>,
}

/// The alignment of a table column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    /// Not named.
    #[default]
    Start,
    /// Centred.
    Center,
    /// The end side.
    End,
}

/// One item of a list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListItem {
    /// `Some(done)` for a task item.
    pub task: Option<bool>,
    /// The content.
    pub blocks: Vec<TextBlock>,
}

/// One block of a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextBlock {
    /// A heading of level 1 to 6.
    Heading {
        /// 1 to 6.
        level: u8,
        /// The words.
        text: Inline,
    },
    /// A paragraph.
    Paragraph(Inline),
    /// A list.
    List {
        /// Numbered.
        ordered: bool,
        /// The number of the first item of a numbered list (1 for a bullet list).
        start: u64,
        /// The items.
        items: Vec<ListItem>,
    },
    /// A quotation.
    Quote(Vec<TextBlock>),
    /// Code with the language hint of its fence (may be empty).
    Code {
        /// The first word of the info string.
        lang: String,
        /// The code.
        text: String,
    },
    /// A table; the first row is the header.
    Table {
        /// The alignment of each column.
        align: Vec<Align>,
        /// The rows of cells.
        rows: Vec<Vec<Inline>>,
    },
    /// A horizontal rule.
    Rule,
    /// Text that is shown as it is: raw HTML (never passed on as markup), a footnote reference.
    Plain(String),
}

/// A document: the blocks of one text. The title belongs to the record, not to the text, so it is empty here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextDocument {
    /// The blocks, in order.
    pub blocks: Vec<TextBlock>,
}
