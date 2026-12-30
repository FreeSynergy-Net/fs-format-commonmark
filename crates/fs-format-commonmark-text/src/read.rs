//! Reading a markdown text into the tree.
//!
//! Pattern: Builder over the events of the foreign `CommonMark` parser (`pulldown-cmark`, unchanged). Raw HTML, block or inline, is never passed
//! on as markup: it becomes plain text, shown as written. An image is drawn as its alt text. A footnote reference is plain text. A soft line
//! break is a space, a hard one is a line break. Every bound is checked while reading and answered with a [`TextProblem`], never a panic.

use fs_core_command::Mode;
use fs_format_commonmark_links::destination_command;
use pulldown_cmark::{Alignment, Event, Options, Parser};

use crate::problem::{BLOCKS_MAX, DEPTH_MAX, DOCUMENT_MAX, TextProblem};
use crate::run::Run;
use crate::tree::{Align, Inline, LinkKind, ListItem, MarkKind, TextBlock, TextDocument};

/// A container that is open.
pub(crate) enum Frame {
    Quote(Vec<TextBlock>),
    List {
        ordered: bool,
        start: u64,
        items: Vec<ListItem>,
    },
    Item {
        task: Option<bool>,
        blocks: Vec<TextBlock>,
    },
}

/// A table that is open.
pub(crate) struct TableState {
    pub(crate) align: Vec<Align>,
    pub(crate) rows: Vec<Vec<Inline>>,
    pub(crate) row: Vec<Inline>,
    pub(crate) cells: usize,
}

#[derive(Default)]
pub(crate) struct Reader {
    pub(crate) top: Vec<TextBlock>,
    pub(crate) frames: Vec<Frame>,
    pub(crate) run: Option<Run>,
    pub(crate) heading: Option<u8>,
    pub(crate) code: Option<(String, String)>,
    pub(crate) html: Option<String>,
    pub(crate) table: Option<TableState>,
    pub(crate) blocks: usize,
}

/// The tree of a markdown text.
///
/// # Errors
/// A bound of the reader: [`TextProblem`].
pub fn read(text: &str) -> Result<TextDocument, TextProblem> {
    if text.len() > DOCUMENT_MAX {
        return Err(TextProblem::DocumentTooLong);
    }
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut reader = Reader::default();
    for event in Parser::new_ext(text, options) {
        reader.event(event)?;
    }
    reader.flush()?;
    Ok(TextDocument { blocks: reader.top })
}

pub(crate) fn align_of(alignment: Alignment) -> Align {
    match alignment {
        Alignment::Center => Align::Center,
        Alignment::Right => Align::End,
        Alignment::None | Alignment::Left => Align::Start,
    }
}

pub(crate) fn link_kind(href: &str) -> LinkKind {
    match destination_command(href, Mode::Act) {
        Ok(None) => LinkKind::Ordinary,
        Ok(Some(command)) => LinkKind::Command(Box::new(command)),
        Err(error) => LinkKind::Refused(error),
    }
}

impl Reader {
    pub(crate) fn event(&mut self, event: Event<'_>) -> Result<(), TextProblem> {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) | Event::InlineHtml(text) => {
                self.text(&text);
                Ok(())
            }
            Event::Html(text) => {
                match self.html.as_mut() {
                    Some(html) => html.push_str(&text),
                    None => self.text(&text),
                }
                Ok(())
            }
            Event::Code(text) => self.run().span(MarkKind::Code, &text),
            Event::SoftBreak => {
                self.run().push(" ");
                Ok(())
            }
            Event::HardBreak => {
                self.run().push("\n");
                Ok(())
            }
            Event::Rule => {
                self.flush()?;
                self.add(TextBlock::Rule)
            }
            Event::TaskListMarker(done) => {
                if let Some(Frame::Item { task, .. }) = self.frames.last_mut() {
                    *task = Some(done);
                }
                Ok(())
            }
            Event::FootnoteReference(label) => {
                self.run().push(&format!("[^{label}]"));
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// The run being built (an implicit paragraph starts when none is open).
    pub(crate) fn run(&mut self) -> &mut Run {
        self.run.get_or_insert_with(Run::default)
    }

    fn text(&mut self, text: &str) {
        if let Some((_, code)) = self.code.as_mut() {
            code.push_str(text);
        } else if let Some(html) = self.html.as_mut() {
            html.push_str(text);
        } else {
            self.run().push(text);
        }
    }

    /// Closes an implicit paragraph (text that lies directly in an item or a quote).
    pub(crate) fn flush(&mut self) -> Result<(), TextProblem> {
        if self.heading.is_none()
            && self.table.is_none()
            && let Some(run) = self.run.take()
            && !run.is_empty()
        {
            self.add(TextBlock::Paragraph(run.finish()?))?;
        }
        Ok(())
    }

    /// Adds a finished block to the innermost container.
    pub(crate) fn add(&mut self, block: TextBlock) -> Result<(), TextProblem> {
        self.blocks += 1;
        if self.blocks > BLOCKS_MAX {
            return Err(TextProblem::TooManyBlocks);
        }
        match self.frames.last_mut() {
            Some(Frame::Quote(blocks) | Frame::Item { blocks, .. }) => blocks.push(block),
            Some(Frame::List { .. }) | None => self.top.push(block),
        }
        Ok(())
    }

    pub(crate) fn open(&mut self, frame: Frame) -> Result<(), TextProblem> {
        if self.frames.len() >= DEPTH_MAX {
            return Err(TextProblem::TooDeep);
        }
        self.frames.push(frame);
        Ok(())
    }
}
