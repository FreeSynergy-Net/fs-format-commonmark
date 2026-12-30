//! The `CommonMark` reader of the format family: a markdown text becomes the pure tree the block `text-view` draws.
//!
//! Pattern: Adapter (the events of the foreign `CommonMark` parser to a tree of values). The tree is owned here and depends on no frontend crate; the
//! component crate maps FROM it into the slots of the block. Links of the scheme `fs:` are read by the one link reader of
//! `fs-format-commonmark-links` (no second parser); every other scheme stays plain data. Raw HTML is never passed on as markup.

mod problem;
mod read;
mod run;
mod tags;
mod tree;

pub use problem::{BLOCKS_MAX, DEPTH_MAX, DOCUMENT_MAX, MARKS_MAX, TABLE_CELLS_MAX, TextProblem};
pub use read::read;
pub use tree::{Align, Inline, LinkKind, ListItem, Mark, MarkKind, TextBlock, TextDocument};
