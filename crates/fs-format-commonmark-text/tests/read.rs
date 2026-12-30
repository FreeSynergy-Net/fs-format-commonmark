//! The reader: blocks, marks in characters, raw HTML as text, the links, the bounds.
//!
//! Pattern: Conformance rows.

use fs_format_commonmark_text::{
    Align, BLOCKS_MAX, DEPTH_MAX, DOCUMENT_MAX, LinkKind, MARKS_MAX, MarkKind, TABLE_CELLS_MAX,
    TextBlock, TextProblem, read,
};

fn blocks(text: &str) -> Vec<TextBlock> {
    read(text).expect("a document").blocks
}

fn paragraph(text: &str) -> fs_format_commonmark_text::Inline {
    match blocks(text).remove(0) {
        TextBlock::Paragraph(inline) => inline,
        other => panic!("not a paragraph: {other:?}"),
    }
}

#[test]
fn a_heading_a_paragraph_and_a_rule() {
    let all = blocks("# Title\n\nSome words.\n\n---\n");
    assert!(matches!(&all[0], TextBlock::Heading { level: 1, text } if text.text == "Title"));
    assert!(matches!(&all[1], TextBlock::Paragraph(text) if text.text == "Some words."));
    assert_eq!(all[2], TextBlock::Rule);
}

#[test]
fn marks_are_counted_in_characters_not_bytes() {
    // "é" is two bytes and "日本" six: the positions stay in characters
    let inline = paragraph("é *日本* and **b** ~~s~~ `c`");
    assert_eq!(inline.text, "é 日本 and b s c");
    let kinds: Vec<_> = inline
        .marks
        .iter()
        .map(|m| (m.kind.clone(), m.start, m.end))
        .collect();
    assert!(kinds.contains(&(MarkKind::Emphasis, 2, 4)));
    assert!(kinds.contains(&(MarkKind::Strong, 9, 10)));
    assert!(kinds.contains(&(MarkKind::Strike, 11, 12)));
    assert!(kinds.contains(&(MarkKind::Code, 13, 14)));
}

#[test]
fn lists_numbers_tasks_and_nesting() {
    let all = blocks("3. one\n4. two\n   - [x] done\n   - [ ] open\n");
    let TextBlock::List {
        ordered,
        start,
        items,
    } = &all[0]
    else {
        panic!("a list");
    };
    assert!(*ordered);
    assert_eq!(*start, 3);
    assert_eq!(items.len(), 2);
    let TextBlock::List { items: inner, .. } = &items[1].blocks[1] else {
        panic!("a nested list");
    };
    assert_eq!(inner[0].task, Some(true));
    assert_eq!(inner[1].task, Some(false));
    assert!(matches!(&items[0].blocks[0], TextBlock::Paragraph(t) if t.text == "one"));
}

#[test]
fn a_quote_holds_blocks_and_code_keeps_its_language_hint() {
    let all = blocks("> quoted\n\n```rust ignore\nlet a = 1;\n```\n");
    assert!(matches!(&all[0], TextBlock::Quote(inner) if inner.len() == 1));
    assert_eq!(
        all[1],
        TextBlock::Code {
            lang: "rust".to_owned(),
            text: "let a = 1;".to_owned()
        }
    );
}

#[test]
fn a_table_has_its_alignment_and_the_header_is_the_first_row() {
    let all = blocks("| a | b | c |\n|:--|:-:|--:|\n| 1 | 2 | 3 |\n");
    let TextBlock::Table { align, rows } = &all[0] else {
        panic!("a table");
    };
    assert_eq!(align, &[Align::Start, Align::Center, Align::End]);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0][0].text, "a");
    assert_eq!(rows[1][2].text, "3");
}

#[test]
fn raw_html_is_never_markup_it_is_shown_as_written() {
    let inline = paragraph("a <b>bold</b> b");
    assert!(inline.text.contains("<b>"), "{}", inline.text);
    let all = blocks("<div>\nraw\n</div>\n");
    assert!(matches!(&all[0], TextBlock::Plain(text) if text.contains("<div>")));
}

#[test]
fn an_image_is_its_alt_text_and_a_soft_break_is_a_space() {
    assert_eq!(paragraph("![alt words](x.png)").text, "alt words");
    assert_eq!(paragraph("one\ntwo").text, "one two");
    assert_eq!(paragraph("one  \ntwo").text, "one\ntwo");
}

#[test]
fn links_ordinary_command_and_refused() {
    let inline = paragraph("[web](https://example.org) [act](fs:event.create?a=1) [bad](fs:)");
    let kinds: Vec<_> = inline
        .marks
        .iter()
        .filter_map(|m| match &m.kind {
            MarkKind::Link { href, kind } => Some((href.as_str(), kind)),
            _ => None,
        })
        .collect();
    assert_eq!(kinds.len(), 3);
    assert!(matches!(
        kinds[0],
        ("https://example.org", LinkKind::Ordinary)
    ));
    assert!(matches!(
        kinds[1],
        ("fs:event.create?a=1", LinkKind::Command(_))
    ));
    assert!(matches!(kinds[2].1, LinkKind::Refused(_)));
}

#[test]
fn the_bounds_are_refusals_never_panics() {
    assert_eq!(
        read(&"a".repeat(DOCUMENT_MAX + 1)),
        Err(TextProblem::DocumentTooLong)
    );
    assert_eq!(read(&"> ".repeat(DEPTH_MAX + 1)), Err(TextProblem::TooDeep));
    assert_eq!(
        read(&"x\n\n".repeat(BLOCKS_MAX + 1)),
        Err(TextProblem::TooManyBlocks)
    );
    let cells = TABLE_CELLS_MAX / 2 + 1;
    let table = format!("| a | b |\n|--|--|\n{}", "| 1 | 2 |\n".repeat(cells));
    assert_eq!(read(&table), Err(TextProblem::TableTooBig));
    let marks = "*a* ".repeat(MARKS_MAX + 1);
    assert_eq!(read(&marks), Err(TextProblem::TooManyMarks));
}

#[test]
fn odd_input_gives_a_tree_or_a_refusal_and_never_panics() {
    for text in [
        "", "\u{0}", "*", "[", "](", "```", "|", "- [ ", "<", "&#x0;", "\r\n\r\n", "[a]: <",
    ] {
        let _ = read(text);
    }
}
