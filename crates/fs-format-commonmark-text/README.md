# fs-format-commonmark-text

The CommonMark reader of the format family: a markdown text becomes a pure tree (`TextDocument`, `TextBlock`, `Inline`, `Mark`) that the block `text-view` draws. It wraps the foreign parser `pulldown-cmark` (unchanged, no fork).

1. Headings, paragraphs, lists (bullet, numbered, task items, nested), quotes, code blocks with the language hint, tables with their alignment, rules; emphasis, strong, strike-through, code spans and links as marks over a run of text.
2. Mark positions are counted in characters (Unicode scalar values) of the run text, `start..end`, the end excluded.
3. Raw HTML, block or inline, is never passed on as markup: it is shown as written (inline: part of the run, block: a `Plain` block). An image is drawn as its alt text. A soft line break is a space, a hard one a line break.
4. A link of the scheme `fs:` is read by the one link reader of `fs-format-commonmark-links`: a well-formed command is `LinkKind::Command`, a refused one `LinkKind::Refused`; every other scheme is `LinkKind::Ordinary` data (the drawer decides what is clickable).
5. Bounds for untrusted text: the size of the text, the nesting depth, the number of blocks, the cells of a table and the marks over one run. A bound is a `TextProblem`, never a panic.

The tree depends on no frontend crate; the component crate maps from it into the slots of the block.

Prepared with the help of an AI assistant (Claude).
