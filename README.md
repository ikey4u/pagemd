# PageMD

## Introduction

PageMD converts Markdown into a SingleFile-style HTML document. It is designed for readable, portable documents with embedded styling, resources, syntax highlighting, diagrams, math rendering, and callout blocks.

Use it as a **Rust library** ([`pagemd-core`](crates/pagemd-core)) or via the `pagemd` CLI ([`client/cli`](client/cli)) — both share the same rendering engine.

```rust
use pagemd_core::{render_to_html, RenderOptions};

let html = render_to_html("# Hello", &RenderOptions::default())?;
```

Embedded Typst diagrams are no longer supported. Typst fences are displayed as
highlighted source code. Use Mermaid or `diagram html` for embedded figures;
Markdown, math, PlantUML, and resource embedding remain available. Builds no longer
include the Typst compiler, fonts, or bundled packages.

Browser extension documentation is available at `client/chrome/README.md`.

## Repository layout

| Path | Package | What it is |
| --- | --- | --- |
| `crates/pagemd-core` | `pagemd-core` | The rendering library: Markdown to self-contained HTML |
| `crates/pagemd-parser` | `pagemd-parser` | Shared Markdown parsing and the `Renderer` trait |
| `crates/pagemd-openapi` | `pagemd-openapi` | Display-only OpenAPI model shared by renderers |
| `crates/pagemd-json` | `pagemd-json` | Large-JSON tree index shared by the HTML page and native view |
| `crates/pagemd-gpui` | `pagemd-gpui` | Native GPUI renderer |
| `client/cli` | `pagemd` | The `pagemd` command-line client (convert, `view`, `browser`) |
| `client/chrome` | — | The Chrome extension (TypeScript + a wasm crate) |
| `bindings/` | `pagemd-bindings`, `pagemd-ios`, `pagemd-android` | iOS and Android bindings |

Everything except the extension's wasm crate is one Cargo workspace with one
`Cargo.lock`. `cargo build` and `cargo test` at the root cover the library, the
parser, the OpenAPI crate and the CLI. Use `--workspace` or `-p <package>` for the
GPUI renderer and the mobile bindings.

## Parsing and renderers

PageMD uses the shared [pagemd-parser](crates/pagemd-parser/README.md) library for
Markdown analysis and dialect preprocessing. Its immutable `ParsedDocument`
contains the AST, source-aware events and original source coordinates.

The `Renderer` trait separates parsing from output. Built-in backends are
`pagemd_core::HtmlRenderer` for the complete HTML pipeline and
[pagemd-gpui](crates/pagemd-gpui/README.md)'s `GpuiRenderer` for native text views.
PageMD's CLI and HTML export use the shared parser and HTML implementation.
Native applications depend directly on `pagemd-gpui`, so they
can retain native selection, editing and streaming without the HTML/browser
stack. `pagemd-core` also exports `pagemd_core::gpui` with its `gpui` feature.

Additional renderers implement `Renderer` and consume the same parsed document.
`pagemd_core::analyze_markdown` exposes the parsing entry point; `pagemd_core::parser`
exports the shared types and options.

## Fixture data

Tests and examples use synthetic text, identifiers, paths and reserved example domains. Do not copy live conversations, provider details, credentials or personal paths into fixtures; preserve only the syntax needed to reproduce a bug.

## Installation

Install the CLI from git. Pass `--locked` so Cargo uses the repository `Cargo.lock` instead of re-resolving crates:

```bash
cargo install --git https://github.com/ikey4u/pagemd --locked pagemd
```

Use `--locked` to build the tested parser and renderer dependency set. The HTML and GPUI backends share the stable Mermaid stack pinned in `Cargo.toml`.

From a local clone:

```bash
cargo install --path client/cli --locked
```

## Browser

`pagemd browser` drives Chrome over the Chrome DevTools Protocol. It has two subcommands:

### `dev` — interactive REPL

Author and tune extraction scripts with slash commands and optional Cursor agent tools.

```bash
pagemd browser dev --url https://example.com/article
pagemd browser dev --connect --port 9222    # attach to an existing Chrome
pagemd browser dev --clean --url https://example.com   # ephemeral profile
```

At a high level:

- **Page control** — navigate, reload, run JavaScript (`/goto`, `/reload`, `/eval`), with undo for DOM mutations.
- **Inspect & extract** — snapshot page structure (`/snap`), dump HTML or Markdown (`/html`, `/md`).
- **AI-assisted cleanup** — `/pretty` runs Cursor against a hidden sandbox copy of the page so the visible tab stays unchanged for comparison; cleaned output is saved per URL under `.pagemd/sessions/`.
- **Preview** — `/pmd` opens a live PageMD preview of the cleaned session Markdown; `/pmd --original` shows the unmodified baseline for side-by-side comparison.
- **Run scripts** — `/run file.pagemd.js` executes a validated script against the live tab.
- **Export scripts** — `/export` asks Cursor to save a validated `.pagemd.js` file (`clean` / `extract` / optional helpers) that you can load in the Chrome extension.

When Cursor is enabled, the REPL registers a local MCP bridge (`browser_snap`, `browser_clean`, `browser_eval`, `browser_save_markdown`, …). Use `/manual` and `/ai` to toggle whether free-form input is forwarded to the agent. See `pagemd browser dev --help` for flags such as `--no-ai`, `--port`, and profile options.

### `script` — one-shot runner

Run a `.pagemd.js` file from the CLI (no REPL): open Chrome, navigate to `--url`, loop clean/extract/navigate/stop, write Markdown, exit.

Scripts may declare `const defaultParams = { … }` and read `params` in hooks. Override from the command line with `--param KEY=VALUE` or `--params '{…}'`. Use `--usage` to dump the script's params without launching Chrome.

```bash
pagemd browser script example-docs.pagemd.js --usage

pagemd browser script example-docs.pagemd.js \
  --url https://docs.example.com/document/product/100/1 \
  -o example-docs \
  --param stopUrl=https://docs.example.com/document/product/100/2

pagemd browser script site.pagemd.js --url https://example.com/a --headless
```

Pages are written as `001-….md`, `002-….md`, … under the output directory (default `<script-stem>-run/`). Pass `-o out.md` only if you want one combined Markdown file.
See `client/chrome/README.md` for the `.pagemd.js` contract and a full worked example.

For day-to-day page extraction in the browser UI (Clean / Extract / Navigate / Stop tabs), use the Chrome extension documented in `client/chrome/README.md`. The `dev` REPL is the authoring and tuning environment; `script` and the extension are the portable runtimes for saved `.pagemd.js` scripts.

## Features

PageMD converts one or more Markdown files into a single HTML document, embeds the default stylesheet, inlines local and remote resources when possible, and rewrites common raw HTML resources such as `src`, `poster`, `<link href>`, and CSS `url(...)`.

- Generates SingleFile-style HTML by embedding styling and supported resources into one portable document.
- Supports common Markdown syntax, including headings, tables, task lists, footnotes, blockquotes, links, images, and fenced code blocks.
- Highlights code blocks with `syntect`.
- Renders inline and display math as embedded SVG.
- Renders `mermaid` / `mmd` diagrams as inline SVG with [bezel-mermaid](https://github.com/crabtalk/bezel/tree/main/crates/mermaid). Embedding applications can use the same engine through `pagemd_core::mermaid`.
- Figure fences accept `title="图 1 · 请求处理流程"` after the language for a centered caption below the figure. Mermaid frontmatter and diagram-specific titles also become captions below the image; an explicit fence title takes precedence. Titles are never drawn into the figure image. Images and diagram canvases are centered by default. Native hosts can use `pagemd_core::mermaid_figure::render` for title-free SVG plus a separate caption, and `pagemd_parser::figure::fence_title` for fence metadata.
- Fetches `plantuml` / `puml` / `uml` diagrams during conversion and embeds the returned SVG.
- Renders `diagram html` fenced blocks as styled HTML/SVG (Tailwind utilities supported; recommended for AI-generated diagrams).
- Supports GitHub-style callouts, fenced admonitions, indented admonitions, and collapsible `:::details` / `[!NOTE]-` folds.
- Live-preview Markdown in the browser with hot reload (`pagemd view`).
- Provides a full conversion fixture at `crates/pagemd-core/examples/BASIC.md`.

## Mobile bindings

`bindings/` builds `pagemd-core` for apps: `PageMD.xcframework` for iOS (C and
Swift) and `libpagemd.so` with a Kotlin `PageMD` class for Android. See
[bindings/README.md](bindings/README.md).

## Development

Build and run the CLI:

```bash
cargo run -- --input input.md --output output.html
```

Convert a whole directory of Markdown files into one SingleFile HTML document:

```bash
cargo run -- --input crates/pagemd-core/examples --output examples.html
# or
cargo run -- --dir docs -o docs.html
```

Convert the basic example into a demo HTML file:

```bash
cargo run -- --input crates/pagemd-core/examples/BASIC.md --output pagemd-basic.html
```

Preview the basic example in the default browser:

```bash
cargo run -- view --input crates/pagemd-core/examples/BASIC.md
```

Cross-compile release binaries (Linux glibc 2.17+, Windows, macOS). Linux links glibc 2.17 via Zig. The host OS builds natively. Release builds use an isolated cargo directory and strip personal paths out of the binary:

```bash
mise run release                  # every OS
mise run release:client:linux     # Linux x64 + arm64
mise run release:client:windows   # Windows x64 + arm64
mise run release:client:macos     # macOS x64 + arm64 + universal (on a Mac)
```

Artifacts are written under `dist/` as `pagemd-{os}-{arch}-{version}.zip`
(for example `pagemd-linux-x64-0.10.0.zip`).

`pagemd --version` prints the package version plus the git short hash (`0.10.0-abc1234`, or `…+dirty` when the tree is dirty).

Run validation checks:

```bash
cargo test               # library, parser, OpenAPI and CLI
cargo test --workspace   # also the GPUI renderer and the mobile bindings
cargo check
cargo +nightly fmt --all -- --check
```

## OpenAPI reference cards

Use an `openapi` fence containing an OpenAPI 3.0, 3.1 or 3.2 YAML/JSON document,
or an empty fence with `src="./api.yaml"` (public HTTPS sources are supported too).
The closing fence belongs on its own line. A source attribute and an inline body
are mutually exclusive.

Cards show **Method → Description → Request → Response**: the operation's
summary and description render as Markdown right below the route. Headers, parameters,
request fields and response fields are item lists. The cards contain no controls,
API execution, links, title/version banner or source footer. Empty operations,
unsupported versions, invalid input and unresolved references have visible states.

HTML sources resolve relative to the Markdown document folder. The native renderer
supports inline fences by default; call `MarkdownView::openapi_base(folder)` for
file sources, or register `OpenApiPlugin::new(namespace, base, reader)` for a
host-owned asynchronous reader (for example, a remote workspace). Source reads
are bounded to 2 MiB per document, 32 external reference documents and 8 MiB total;
file readers stay within the configured folder and HTTPS reads omit credentials.
The `pagemd-openapi` crate exposes the same serializable projection to web/WASM
hosts; `render_html` and `render_openapi_document` render the shared model.

## JSON tree viewer

`pagemd -i data.json` writes `data.html`, a self-contained tree page for one JSON
document; JSON must be the only input. The native view is
`pagemd_gpui::JsonView` (`load_path` for files, `set_text` for editor contents).
Both use the same single-pass index: values decode lazily from the original
text, so a 150 MB export indexes in well under a second.

Search starts as a button; it expands on click, ⌘F or `/`, and Esc clears and
collapses it (an empty box also collapses when it loses focus).

Containers with more than 100 children are grouped into nested ranges whose
size grows by powers of ten, so every level shows at most 100 rows. Search
matches keys and scalar values case-insensitively; a query starting with `$`
resolves a path such as `$.orders[2]["first name"]`. The inspector opens by
default and shows the selected value's type, size, depth, byte offset and a
bounded pretty preview; its × closes it and the selected row's inspect button
reopens it. Drag its left edge to resize it (double-click restores the
default width). Its toolbar copies the path or value, opens a container as
the root, and closes it; rows and the preview have the same copies in their
right-click menu. In a short window the facts scroll on their own and the
preview keeps a minimum height; both start at the top for each selection.
Reloading keeps expanded, selected
and root paths.

Hosts with their own header row call `set_toolbar(false)`, place
`JsonView::header(&view, cx)` (path and search) in that row and provide
`expand_level`/`collapse_all` buttons. Icons such as `Hash`, `Scan` and
`ChevronsDownUp` need the complete icon set (`gpui_kit::assets::AllAssets`).

Render native screenshots headlessly with
`cargo run -p pagemd-gpui --example json_capture -- data.json OUT_DIR`, or open
a window with the `json_view` example.

### Document metadata

Leading YAML (`---` … `---` or `...`), TOML (`+++` … `+++`), and JSON objects are displayed as recursive field/value layouts in HTML and native GPUI views. Nested mappings, lists, booleans, numbers, nulls, multiline strings, comments, and author formatting remain literal; metadata is never interpreted as Markdown or executable configuration. Ordinary fenced `yaml`/`yml`, `toml`, and `json` code continues to work.

Recognition requires a complete valid mapping/object at the start of the document (an optional UTF-8 BOM is accepted). Invalid or unfinished input remains ordinary Markdown, so thematic breaks and streaming updates cannot silently hide content. The shared GFM options enable this behavior; set `constructs.frontmatter = false` to disable it. The AST exposes these blocks as `Code` with the serialization language and `meta = "frontmatter"`; `frontmatter::detect` provides the original block and value byte ranges. Selection, search and source editing use the original document. The explicit `strip_yaml_frontmatter` helper remains available for consumers that intentionally omit metadata; normal rendering no longer calls it.

Format references: [Hugo front matter](https://gohugo.io/content-management/front-matter/), [Jekyll front matter](https://jekyllrb.com/docs/front-matter/).

Front matter now renders as recursive field/value layouts in native views and semantic definition lists in HTML; ordinary fenced serialization remains code. Values are plain text, never executable Markdown or HTML. Source editing from the rendered view is enabled only when all field strings can be mapped unambiguously to their exact original bytes. Repeated or escaped values must be edited in source mode; complete source copying remains available.
