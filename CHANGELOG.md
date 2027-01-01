# Changelog

## 0.1.1

Released 01.01.2027.

- `fs-format-commonmark-links` is unchanged; the version moves with the workspace (both crates carry one version).
- NEW crate `fs-format-commonmark-text`: the CommonMark reader of the format family. A markdown text becomes the pure tree `TextDocument` / `TextBlock` / `Inline` / `Mark` that the block `text-view` draws (over the foreign parser `pulldown-cmark`, unchanged, no default features): headings, paragraphs, lists (numbered, task items, nested), quotes, code with its language hint, tables with their alignment, rules; emphasis, strong, strike-through, code spans and links as marks counted in characters. Raw HTML is never passed on as markup (shown as written); an image is drawn as its alt text; `fs:` links are read by the one link reader of `fs-format-commonmark-links`; the bounds (size, depth, blocks, table cells, marks) are `TextProblem` refusals, never panics. Prepared with the help of an AI assistant (Claude Sonnet 5.5).

## 0.1.0

Working version, only lightly tested, may change.

- First version under this name: `fs-format-commonmark-links`, moved unchanged from the `fs-core-format` workspace (package, library names and texts renamed; behaviour and rows unchanged). The detailed history is in that repo.
