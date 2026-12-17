# Fix the Markdown table of contents

This crate builds a table of contents for a Markdown document. It is split
across `src/heading.rs`, `src/slug.rs` and `src/toc.rs`. Users have reported
the bugs below. Find and fix them, wherever they are. Keep every public name
and signature.

**Bug reports**

1. "Comments in my code blocks, like `# install deps`, show up as headings."
2. "`#hashtag` at the start of a line is treated as a heading."
3. "`## my_function` gets the anchor `myfunction`; underscores should stay."
4. "The second heading called `Usage` should link to `#usage-1`, not
   `#usage-2`."
5. "When a document starts at `##`, the whole contents list is indented."
6. "With `max_level` set to 2, links after a skipped `### Usage` point to the
   wrong `Usage` heading."

**How it is supposed to work**

- `parse_headings`: a heading line starts with 1 to 6 `#` followed by a space
  or the end of the line. Its text is trimmed, and a closing run of `#` is
  dropped when a space comes before it (`## Title ##` → `Title`). Lines inside
  fenced code blocks, opened and closed by lines starting with three
  backticks, are never headings.
- `slugify` lowercases, keeps letters, digits, `-` and `_`, turns each space
  into `-` and drops everything else. A `Slugger` makes slugs unique: the
  first heading with a slug keeps it, later ones get `-1`, `-2`, and so on.
- `render_toc(markdown, max_level)` writes `- [text](#slug)` for every heading
  of level `max_level` or less, one per line, each line ending in a newline,
  indented by two spaces per level below the shallowest included heading.
  Every heading in the document gets a slug, included or not, so links match
  the document's anchors. No headings gives an empty string.
