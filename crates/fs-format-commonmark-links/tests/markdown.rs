//! The markdown format: act and render, ordinary links, labels, every refusal, the bounds, and the same bytes as the
//! command line.

use fs_core_command::{Mode, RefusalCode, encode};
use fs_format_commonmark_links::{
    DEPTH_MAX, DOCUMENT_MAX, FOUND_MAX, MarkdownError, Problem, commands,
};

const ID: &str = "01934f5e-7b3c-7a11-8c2d-123456789abc";

fn one(text: &str) -> fs_format_commonmark_links::Found {
    let mut all = commands(text).unwrap();
    assert_eq!(all.len(), 1, "{text}");
    all.remove(0)
}

fn bytes_of(text: &str) -> Vec<u8> {
    encode(&one(text).command.unwrap()).unwrap()
}

#[test]
fn a_link_is_an_act_and_an_image_is_a_render() {
    let act = one("[make one](fs:event.create?a=1)").command.unwrap();
    assert_eq!(act.mode(), Mode::Act);
    let render = one("![the task](fs:object/Task/01934f5e-7b3c-7a11-8c2d-123456789abc)")
        .command
        .unwrap();
    assert_eq!(render.mode(), Mode::Render);
}

#[test]
fn the_text_is_only_the_label_and_a_title_is_ignored() {
    let a = one("[make one](fs:event.create?a=1 \"a title\")");
    assert_eq!(a.label, "make one");
    let b = one("[another words](fs:event.create?a=1)");
    assert_eq!(a.command.unwrap(), b.command.unwrap());
}

#[test]
fn another_scheme_is_an_ordinary_link_and_no_command() {
    assert_eq!(
        commands("[a](https://example.org) [b](mailto:x@y.z)").unwrap(),
        Vec::new()
    );
}

#[test]
fn a_text_without_links_has_no_commands() {
    assert_eq!(commands("plain *text* and `code`").unwrap(), Vec::new());
}

#[test]
fn several_links_come_in_reading_order() {
    let all = commands(
        "[one](fs:event.create) and ![two](fs:program/calendars) and [three](fs:event.list)",
    )
    .unwrap();
    let labels: Vec<_> = all.iter().map(|f| f.label.as_str()).collect();
    assert_eq!(labels, ["one", "two", "three"]);
}

#[test]
fn a_bad_target_is_a_refused_item_and_the_rest_still_reads() {
    let all = commands("[bad](fs:Event.Create) [good](fs:event.create)").unwrap();
    assert_eq!(all.len(), 2);
    let refusal = all[0].command.as_ref().unwrap_err().refusal();
    assert!(matches!(refusal.code, RefusalCode::FormatSyntax(_)));
    assert_eq!(refusal.code.as_text(), "markdown-syntax");
    assert!(all[1].command.is_ok());
}

#[test]
fn the_same_command_gives_the_same_bytes_as_the_command_line() {
    use fs_format_command_line::parse;
    for (link, arguments) in [
        (
            "[x](fs:event.create?a=1&b=2)",
            vec!["--act", "fs:event.create?a=1&b=2"],
        ),
        (
            "![x](fs:program/calendars?frontend=compact)",
            vec!["--render", "fs:program/calendars?frontend=compact"],
        ),
    ] {
        assert_eq!(
            bytes_of(link),
            encode(&parse(arguments).unwrap()).unwrap(),
            "{link}"
        );
    }
    let by_id = format!("![x](fs:object/Task/{ID})");
    let line = parse(["--render".to_owned(), format!("fs:object/Task/{ID}")]).unwrap();
    assert_eq!(bytes_of(&by_id), encode(&line).unwrap());
}

#[test]
fn the_bounds_hold() {
    let too_long = "a".repeat(DOCUMENT_MAX + 1);
    assert_eq!(
        commands(&too_long).unwrap_err().problem(),
        &Problem::DocumentTooLong
    );
    let many = "[a](fs:event.create) ".repeat(FOUND_MAX + 1);
    assert_eq!(
        commands(&many).unwrap_err().problem(),
        &Problem::TooManyLinks
    );
    let exactly = "[a](fs:event.create) ".repeat(FOUND_MAX);
    assert_eq!(commands(&exactly).unwrap().len(), FOUND_MAX);
}

#[test]
fn every_case_of_the_scheme_is_a_refused_item_never_an_ordinary_link() {
    for link in [
        "[c](FS:event.create)",
        "[c](Fs:event.create)",
        "[c](fS:event.create)",
    ] {
        let item = one(link);
        let refusal = item.command.unwrap_err().refusal();
        assert_eq!(refusal.code.as_text(), "markdown-syntax", "{link}");
    }
}

#[test]
fn an_fs_link_inside_an_fs_link_refuses_the_outer_one_as_one_item() {
    use fs_format_commonmark_links::Problem;
    let all = commands("[![a](fs:program/calendars)](fs:event.create)").unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(
        all[0].command.as_ref().unwrap_err().problem(),
        &Problem::NestedCommand
    );
    assert!(all[1].command.is_ok());
    let alt = commands("![outer [inner](fs:event.list)](fs:program/calendars)").unwrap();
    assert_eq!(alt.len(), 2);
    assert_eq!(
        alt[0].command.as_ref().unwrap_err().problem(),
        &Problem::NestedCommand
    );
    assert_eq!(alt[1].label, "inner");
}

#[test]
fn an_autolink_is_a_link_so_it_is_an_act() {
    let item = one("<fs:event.create?a=1>");
    assert_eq!(item.command.unwrap().mode(), Mode::Act);
}

#[test]
fn a_link_nested_deeper_than_the_ceiling_is_one_refused_item_and_collects_no_text() {
    // Images nest in alt text: ![![![...x...](fs:a)](fs:a)](fs:a). Only the first DEPTH_MAX open items collect text, so a
    // deep nest costs DEPTH_MAX times the text, not depth times the text.
    let depth = DEPTH_MAX + 10;
    let text = format!(
        "{}x{}",
        "![".repeat(depth),
        "](fs:event.list)".repeat(depth)
    );
    let all = commands(&text).unwrap();
    assert_eq!(all.len(), depth);
    let too_deep = all
        .iter()
        .filter(|item| {
            matches!(
                item.command.as_ref().map_err(MarkdownError::problem),
                Err(Problem::TooDeep)
            )
        })
        .count();
    assert_eq!(too_deep, depth - DEPTH_MAX);
    // The deepest items collected nothing; the outermost collected the text.
    assert!(all.iter().any(|item| item.label.is_empty()));
    assert!(all.iter().all(|item| item.label.len() <= 1));
}

#[test]
fn the_ceiling_holds_at_the_most_and_a_deep_nest_of_the_most_text_stays_linear() {
    let depth = DEPTH_MAX;
    let ok = format!(
        "{}x{}",
        "![".repeat(depth),
        "](fs:event.list)".repeat(depth)
    );
    let all = commands(&ok).unwrap();
    assert!(all.iter().all(|item| !matches!(
        item.command.as_ref().map_err(MarkdownError::problem),
        Err(Problem::TooDeep)
    )));
    // Counted, not timed: the labels of a deep nest of long text hold at most DEPTH_MAX copies of the text in all.
    let text_len = 100_000;
    let deep = format!(
        "{}{}{}",
        "![".repeat(1000),
        "t".repeat(text_len),
        "](fs:event.list)".repeat(1000)
    );
    let all = commands(&deep).unwrap();
    let held: usize = all.iter().map(|item| item.label.len()).sum();
    assert!(held <= DEPTH_MAX * text_len, "held {held}");
}

#[test]
fn a_label_is_escaped_and_cut_to_show() {
    let a = one("[\u{202E}gnp.exe](fs:event.list)");
    assert_eq!(a.label, "\\u{202E}gnp.exe");
    let long = format!("[{}](fs:event.list)", "a".repeat(5000));
    assert_eq!(one(&long).label.len(), 256);
}

#[test]
fn a_standard_name_gives_the_same_bytes_as_our_word() {
    assert_eq!(
        bytes_of("[make one](fs:event.createItem?a=1)"),
        bytes_of("[make one](fs:event.create?a=1)")
    );
}
