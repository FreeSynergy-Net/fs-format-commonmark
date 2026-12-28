//! Reading the commands out of a markdown text.
//!
//! Pattern: Adapter (the events of a `CommonMark` reader; links and images only).

use fs_core_command::{Command, Mode};
use fs_core_format::label_to_show;
use fs_format_target::parse as parse_target;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};

use crate::error::{MarkdownError, Problem};

/// The longest text read, in bytes (a code ceiling).
pub const DOCUMENT_MAX: usize = 1 << 20;
/// The most `fs:` links read from one text (a code ceiling).
pub const FOUND_MAX: usize = 1024;

/// The deepest nesting of open links and images whose text is collected (a code ceiling). The text of every open item is
/// kept for its label, so an unbounded depth would cost depth times the text; a link nested deeper than this is read as one
/// refused item (`TooDeep`) and collects nothing.
pub const DEPTH_MAX: usize = 8;

/// The scheme of a command; lower case only, so `FS:` stays an ordinary link.
const SCHEME: &str = "fs:";

/// One `fs:` link of a text: its label and what it asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The label (the link text or the alt text); never part of the command.
    pub label: String,
    /// The command, or the refusal of its syntax.
    pub command: Result<Command, MarkdownError>,
}

/// Whether a destination names the scheme `fs:` in ANY case. URL schemes are case insensitive, so a destination such as
/// `FS:...` is not an ordinary link: an operating-system handler could open it as `fs:`. The target grammar then refuses
/// every spelling but the lower-case one.
fn is_command_scheme(destination: &str) -> bool {
    destination
        .as_bytes()
        .get(..SCHEME.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(SCHEME.as_bytes()))
}

/// The command a link destination gives for the mode of its link (`Act` for a link, `Render` for an image).
///
/// `Ok(None)` is an ordinary link (any other scheme).
///
/// # Errors
/// The syntax of the `fs:` target, or a bound of the command.
pub fn destination_command(
    destination: &str,
    mode: Mode,
) -> Result<Option<Command>, MarkdownError> {
    if !is_command_scheme(destination) {
        return Ok(None);
    }
    let (target, params) =
        parse_target(destination).map_err(|e| MarkdownError::new(Problem::Target(e)))?;
    Command::new(mode, target, params)
        .map(Some)
        .map_err(|e| MarkdownError::new(Problem::Command(e)))
}

/// Every `fs:` link and image of a text, in reading order (the order they start; a link inside the alt text of an
/// image is its own item, and the image keeps its place). An autolink `<fs:...>` is a link, so it is an act. Other links
/// are skipped. A bad `fs:` target is a
/// refused item, not a failure of the whole text, so the rest of the text still renders.
///
/// # Errors
/// The text is longer than [`DOCUMENT_MAX`] or holds more than [`FOUND_MAX`] `fs:` links.
pub fn commands(text: &str) -> Result<Vec<Found>, MarkdownError> {
    if text.len() > DOCUMENT_MAX {
        return Err(MarkdownError::new(Problem::DocumentTooLong));
    }
    // Links and images can nest (a link in the alt text of an image): a stack of the open ones, each with its place in
    // reading order, so the outer one is not lost and the items come out in the order they start.
    let mut open: Vec<(usize, Mode, String, String, bool)> = Vec::new();
    let mut started = 0_usize;
    let mut done: Vec<(usize, Found)> = Vec::new();
    for event in Parser::new(text) {
        match event {
            Event::Start(Tag::Link { dest_url, .. }) => {
                open.push((
                    started,
                    Mode::Act,
                    dest_url.to_string(),
                    String::new(),
                    false,
                ));
                started += 1;
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                open.push((
                    started,
                    Mode::Render,
                    dest_url.to_string(),
                    String::new(),
                    false,
                ));
                started += 1;
            }
            Event::Text(part) | Event::Code(part) => {
                // Only the first DEPTH_MAX open items collect text: the work is at most DEPTH_MAX times the text.
                for (_, _, _, label, _) in open.iter_mut().take(DEPTH_MAX) {
                    label.push_str(&part);
                }
            }
            Event::End(TagEnd::Link | TagEnd::Image) => {
                let too_deep = open.len() > DEPTH_MAX;
                let Some((order, mode, destination, label, nested)) = open.pop() else {
                    continue;
                };
                let command = match destination_command(&destination, mode) {
                    Ok(None) => continue,
                    Ok(Some(_)) if too_deep => Err(MarkdownError::new(Problem::TooDeep)),
                    Ok(Some(_)) if nested => Err(MarkdownError::new(Problem::NestedCommand)),
                    Ok(Some(command)) => Ok(command),
                    Err(error) => Err(error),
                };
                // An fs: item inside another fs: item: the outer one is refused as one item.
                for outer in &mut open {
                    if is_command_scheme(&outer.2) {
                        outer.4 = true;
                    }
                }
                if done.len() == FOUND_MAX {
                    return Err(MarkdownError::new(Problem::TooManyLinks));
                }
                let label = label_to_show(&label);
                done.push((order, Found { label, command }));
            }
            _ => {}
        }
    }
    done.sort_by_key(|(order, _)| *order);
    let found: Vec<Found> = done.into_iter().map(|(_, item)| item).collect();
    Ok(found)
}
