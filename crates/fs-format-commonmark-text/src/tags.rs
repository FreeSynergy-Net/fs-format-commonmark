//! The tags of the parser: what opens and what closes a block or a mark.
//!
//! Pattern: Builder steps (the second half of the reader; the events that carry text are in `read`).

use pulldown_cmark::{CodeBlockKind, HeadingLevel, Tag, TagEnd};

use crate::problem::{TABLE_CELLS_MAX, TextProblem};
use crate::read::{Frame, Reader, TableState, align_of, link_kind};
use crate::run::Run;
use crate::tree::{ListItem, MarkKind, TextBlock};

impl Reader {
    pub(crate) fn start(&mut self, tag: Tag<'_>) -> Result<(), TextProblem> {
        match tag {
            Tag::Paragraph => {
                self.flush()?;
                self.run = Some(Run::default());
            }
            Tag::Heading { level, .. } => {
                self.flush()?;
                self.run = Some(Run::default());
                self.heading = Some(level_of(level));
            }
            Tag::BlockQuote(_) => {
                self.flush()?;
                self.open(Frame::Quote(Vec::new()))?;
            }
            Tag::List(first) => {
                self.flush()?;
                self.open(Frame::List {
                    ordered: first.is_some(),
                    start: first.unwrap_or(1),
                    items: Vec::new(),
                })?;
            }
            Tag::Item => self.open(Frame::Item {
                task: None,
                blocks: Vec::new(),
            })?,
            Tag::CodeBlock(kind) => {
                self.flush()?;
                let lang = match kind {
                    CodeBlockKind::Fenced(info) => {
                        info.split_whitespace().next().unwrap_or("").to_owned()
                    }
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((lang, String::new()));
            }
            Tag::HtmlBlock => {
                self.flush()?;
                self.html = Some(String::new());
            }
            Tag::Table(alignments) => {
                self.flush()?;
                self.table = Some(TableState {
                    align: alignments.into_iter().map(align_of).collect(),
                    rows: Vec::new(),
                    row: Vec::new(),
                    cells: 0,
                });
            }
            Tag::TableCell => self.run = Some(Run::default()),
            Tag::Emphasis => self.run().begin(MarkKind::Emphasis),
            Tag::Strong => self.run().begin(MarkKind::Strong),
            Tag::Strikethrough => self.run().begin(MarkKind::Strike),
            Tag::Link { dest_url, .. } => {
                let kind = link_kind(&dest_url);
                self.run().begin(MarkKind::Link {
                    href: dest_url.to_string(),
                    kind,
                });
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn end(&mut self, tag: TagEnd) -> Result<(), TextProblem> {
        match tag {
            TagEnd::Paragraph => {
                if let Some(run) = self.run.take()
                    && !run.is_empty()
                {
                    self.add(TextBlock::Paragraph(run.finish()?))?;
                }
            }
            TagEnd::Heading(_) => {
                let level = self.heading.take().unwrap_or(1);
                if let Some(run) = self.run.take() {
                    self.add(TextBlock::Heading {
                        level,
                        text: run.finish()?,
                    })?;
                }
            }
            TagEnd::BlockQuote(_) => {
                self.flush()?;
                if let Some(Frame::Quote(blocks)) = self.frames.pop() {
                    self.add(TextBlock::Quote(blocks))?;
                }
            }
            TagEnd::List(_) => {
                if let Some(Frame::List {
                    ordered,
                    start,
                    items,
                }) = self.frames.pop()
                {
                    self.add(TextBlock::List {
                        ordered,
                        start,
                        items,
                    })?;
                }
            }
            TagEnd::Item => {
                self.flush()?;
                if let Some(Frame::Item { task, blocks }) = self.frames.pop()
                    && let Some(Frame::List { items, .. }) = self.frames.last_mut()
                {
                    items.push(ListItem { task, blocks });
                }
            }
            TagEnd::CodeBlock => {
                if let Some((lang, text)) = self.code.take() {
                    let text = text.strip_suffix('\n').unwrap_or(&text).to_owned();
                    self.add(TextBlock::Code { lang, text })?;
                }
            }
            TagEnd::HtmlBlock => {
                if let Some(html) = self.html.take() {
                    let html = html.trim_end_matches('\n');
                    if !html.is_empty() {
                        self.add(TextBlock::Plain(html.to_owned()))?;
                    }
                }
            }
            TagEnd::TableCell => self.cell()?,
            TagEnd::TableHead | TagEnd::TableRow => {
                if let Some(table) = self.table.as_mut() {
                    let row = std::mem::take(&mut table.row);
                    table.rows.push(row);
                }
            }
            TagEnd::Table => {
                if let Some(table) = self.table.take() {
                    self.add(TextBlock::Table {
                        align: table.align,
                        rows: table.rows,
                    })?;
                }
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link => {
                self.run().end()?;
            }
            _ => {}
        }
        Ok(())
    }

    fn cell(&mut self) -> Result<(), TextProblem> {
        let run = self.run.take().unwrap_or_default();
        if let Some(table) = self.table.as_mut() {
            table.cells += 1;
            if table.cells > TABLE_CELLS_MAX {
                return Err(TextProblem::TableTooBig);
            }
            table.row.push(run.finish()?);
        }
        Ok(())
    }
}

fn level_of(level: HeadingLevel) -> u8 {
    u8::try_from(level as usize).unwrap_or(6)
}
