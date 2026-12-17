---
name: user-docs
description: Write or edit the user guide in docs/user/. Use when adding or changing a user-facing feature's docs or rewriting a section of docs/user/.
---

# Write the user guide

`docs/user/` tells people how to use the product. It describes what they see and do, never how it
is built.

1. **Read the code, not your memory.** Every range, default, option and message comes from the
   code that defines it.
   <!-- onboarding:10-user-guide — where user-facing facts live in code: the files and the
   declarations to read for settings, defaults, commands and labels -->
2. **Give each component a heading** (screen, command, dialog, setting group) when it has two or
   more controls or options, then one or two sentences of prose: what it does and when to reach
   for it. Sibling headings for like items go in alphabetical order, as the product's menus or
   help list them; group unlike items under their own parent heading rather than interleaving
   them. Sections that follow a workflow (setting up, then using) keep that order.
3. **Choose the layout by the controls' shape.**
   - **Table** when every control or option has the same facts: a range, a default and an
     effect. Columns are always **Control | Range | Default | What it does**. The unit goes with
     the number (`1 – 60 s`), never its own column; a choice lists its options (`fast, safe`); a
     toggle reads `on / off`.
   - **Bullets** when they do not share a shape: a choice that reveals other controls, a picker,
     a button, a mode. One bullet per control; sub-bullets for its options or the controls it
     reveals, with range and default inline.
   - **Mixed:** a table for the uniform controls, then bullets for the rest.
4. **Keep notes out of cells.** Something that applies across rows goes in a short paragraph or
   list after the table. Mark a control with a condition (for example, only changeable while
   idle) with `*` after its name in the Control cell, and explain the mark once as a footnote at
   the bottom of the page, after a `---` rule, as print would; never earlier in the page.
5. **Describe a shared control once** and link to it from the others, giving only the defaults
   that differ.
6. **Keep the voice.** Plain second person, short sentences, **bold** for every UI label exactly
   as the user sees it, no internals (no type names, no implementation terms the product does not
   show).
7. **Stay in budget.** A file under `docs/user/` may have 300 lines
   (`crates/xtask/src/budget.rs`). When one would pass that, move a topic to
   `docs/user/<topic>.md` and leave a short paragraph and a link in its place; never raise the
   limit. Sweep for links to a moved heading.
8. **Check.** Run `cargo xtask check`. Then compare each table value with its source in the code
   once more, and ask the user to look over the rendered page on GitHub.

## Skeletons

A table, for uniform controls:

```markdown
## Autosave

Saves your work in the background.

| Control | Range | Default | What it does |
|---|---|---|---|
| **Interval*** | 1 – 60 min | 5 min | How often a copy is saved. |
| **Keep** | 1 – 50 | 10 | How many older copies are kept. |
```

Bullets, for controls that differ:

```markdown
## Export

Writes your work to a file.

- **Format** — one of:
  - **CSV**: **Separator**, comma or tab (default comma).
  - **JSON**: **Pretty-print** (default on).
- **Open when done** (default off) — opens the file once it is written.
```

Done when every control the component shows is listed with its range and default from the code,
`cargo xtask check` passes, and the user has been asked to review the rendered page.
