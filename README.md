EN | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-slide--deck--skill-blue)](https://skills.sh/sagox/slide-deck-skill/slide-deck-skill) [![CI](https://github.com/sagox/slide-deck-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/slide-deck-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

# slide-deck-skill

[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-slide-deck-skill-a4a2ec17/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-slide-deck-skill-a4a2ec17)

**566 KB zero-dependency Rust Agent Skill, CLI, offline MCP server, and WASM studio turning Markdown into single-file 12-theme HTML/PDF decks and 16:9 SVG previews in 3.09 ms.**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="slide-deck-skill hero banner" src="docs/hero-dark.svg" width="100%" />
</picture>

```bash
# Agent Skill (Claude Code, Codex, Cursor, OpenCode, Antigravity)
npx skills add sagox/slide-deck-skill
```

[Live Rust-WASM Studio](https://sagox.github.io/slide-deck-skill/) · [Agent Skill](skills/slide-deck-skill/SKILL.md) · [Benchmark Script](bench/run_bench.sh)

### Theme & Slide Output Gallery (Generated Offline by `slide-deck-skill`)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gallery-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/gallery-light.svg" />
  <img alt="slide-deck-skill 6-slide overview gallery" src="docs/gallery-dark.svg" width="100%" />
</picture>

| `blueprint` Theme (`--slide 2`) | `editorial` Theme (`--slide 3`) |
|---|---|
| ![Blueprint Theme Slide Preview](docs/slide-blueprint.svg) | ![Editorial Theme Slide Preview](docs/slide-editorial.svg) |

### Measured Performance (`./bench/run_bench.sh`)

| Workload | `slide-deck-skill` (566 KB binary) | Throughput | Python3 Stdlib CLI Baseline | External Deps |
|---|---:|---:|---:|---:|
| `build` (single-file 12-theme HTML5 deck) | **3.09 ms** | **324 ops/s** | 36.24 ms (**11.74x** faster) | **0 crates** |
| `audit` (8-check anti-wall-of-text scorer) | **2.77 ms** | **361 ops/s** | — | **0 crates** |
| `preview` (6-slide overview grid SVG) | **2.78 ms** | **359 ops/s** | — | **0 crates** |
| `preview --slide 2` (1200×675 16:9 SVG) | **2.73 ms** | **366 ops/s** | — | **0 crates** |

*Methodology: Median of 15 cold-process invocations on Linux x86_64 (`bench/run_bench.sh`) over `docs/demo-deck.md`. The Python3 baseline only splits `---` and escapes HTML, whereas `slide-deck-skill` parses YAML frontmatter, layouts, inline SVGs, speaker notes, and embeds all 12 CSS themes.*

---

## Install

```bash
# 1. Agent Skill (Claude Code, Codex, Cursor, OpenCode, Antigravity)
npx skills add sagox/slide-deck-skill

# 2. Homebrew (macOS & Linux)
brew install sagox/tap/slide-deck-skill

# 3. Linux / macOS static release binary (verifies SHA-256)
curl -fsSL https://raw.githubusercontent.com/sagox/slide-deck-skill/main/install.sh | sh

# 4. Build from source (0 external crates — compiles offline with Cargo)
cargo install --git https://github.com/sagox/slide-deck-skill
```

---

## CLI Usage

```bash
# 1. Scaffold a starter Markdown deck (tech-talk | pitch | architecture | demo)
slide-deck-skill init "Quarterly Review" --template tech-talk --theme obsidian --out deck.md

# 2. Audit deck quality (0-100 across 8 checks) and fail CI below 80
slide-deck-skill audit deck.md --strict --min-score 80

# 3. Compile a self-contained single-file offline HTML5 deck (12 live-switchable themes)
slide-deck-skill build deck.md --theme obsidian --out deck.html

# 4. Render adaptive dark/light SVG previews + <picture> snippet for README.md
slide-deck-skill preview deck.md --mode both --out docs/gallery.svg --picture

# 5. List all 12 curated themes
slide-deck-skill themes

# 6. Shell completions
slide-deck-skill completion bash
```

### Interactive Controls Inside Every Compiled `deck.html`

- `→` / `Space` / `j` and `←` / `k`: navigate slides (`#slide=N` URL fragment sync)
- `S`: toggle **Speaker Notes** drawer (authored below `???` in Markdown)
- `G`: open **Slide Overview Grid** (`Esc` closes)
- `T`: cycle live across all **12 curated themes**
- `P`: print or export clean **16:9 PDF** via `@media print`
- `F`: toggle fullscreen

### 12 Built-In Offline Themes

| Dark Themes | Light Themes |
|---|---|
| `obsidian` — Deep slate + cyan | `swiss` — International grid + vermilion |
| `terminal` — Phosphor green + amber | `editorial` — Warm serif + forest green |
| `blueprint` — Midnight navy + mint | `paper` — Print-ready ivory + cobalt |
| `slate` — Graphite + soft indigo | `bauhaus` — Stone + geometric amber |
| `executive` — Boardroom navy + gold | `terracotta` — Sandstone + burnt sienna |
| `contrast` — Pure black + acid lime | `nordic` — Fjord ice + deep teal |

### Markdown Slide Syntax Highlights

- **Slide Break:** `---` on its own line (ignored inside fenced code blocks)
- **Layouts:** `<!-- layout: cover|section|split|metrics|quote|default -->`
- **Two Columns:** separate left and right panes with `|||`
- **Vector Bar Charts:** fenced ```` ```chart ```` blocks (`Rust CLI: 1.8 ms`) compile directly to inline SVG
- **Speaker Notes:** place presenter talking points below `???` on any slide

### 8 Audit Checks (100 Points)

1. `slide_count` (15 pts) — 3 to 30 focused slides
2. `concise_slides` (15 pts) — average `<= 95` words/slide and densest slide `<= 160` words
3. `bullet_discipline` (10 pts) — at most 7 list items per slide
4. `visual_diversity` (15 pts) — `>= 30%` of body slides include charts, tables, code, quotes, or `|||` splits
5. `title_coverage` (10 pts) — every non-quote slide has a clear heading
6. `speaker_notes` (10 pts) — `>= 40%` of slides have `???` speaker notes
7. `emoji_discipline` (10 pts) — `<= 3` emojis total and zero emoji-bullet spam
8. `no_broken_local_links` (15 pts) — checks relative Markdown asset paths on disk

---

## Four Surfaces, One Pure-Rust `std` Core

1. **Native CLI (`slide-deck-skill`)**: 566 KB stripped binary compiled offline with zero third-party crates.
2. **Strict-CSP WASM Studio ([GitHub Pages](https://sagox.github.io/slide-deck-skill/))**: Runs in browser RAM (`connect-src 'self'`, zero uploads) with live 12-theme preview, real-time 0–100 deck audit, 1-click `deck.html` / `.svg` export, and `#deck=` URL sharing.
3. **Dual-Framed MCP Server (`slide-deck-skill mcp`)**: Supports both `Content-Length` and newline-delimited JSON-RPC 2.0 over stdio, packaged for Claude Code (`.claude-plugin/plugin.json`), Codex (`.codex-plugin/plugin.json`), Cursor (`.cursor-plugin/plugin.json`), and Antigravity (`mcp_config.json`, `.agents/skills/`).
   ```json
   {
     "mcpServers": {
       "slide-deck-skill": {
         "command": "slide-deck-skill",
         "args": ["mcp"]
       }
     }
   }
   ```
   Or run via unprivileged Docker (`USER nobody`):
   ```bash
   docker build -t slide-deck-skill . && docker run -i --rm slide-deck-skill
   ```
4. **GitHub Action (`action.yml`)**: Audits Markdown decks on pull requests and builds single-file HTML artifacts in CI.

---

## Limitations & Non-Goals

- **No WYSIWYG drag-and-drop canvas or `.pptx` binary export:** `slide-deck-skill` treats Markdown as the single source of truth and targets standalone HTML5, 16:9 browser PDF print, and SVG previews.
- **System font stacks only:** Compiled HTML and SVG outputs intentionally avoid external Google Fonts or CDNs so decks open identically offline and behind strict corporate firewalls.
- **Static chart blocks:** ```` ```chart ```` renders horizontal comparison bar charts; complex multi-series or network diagrams should be embedded as pre-rendered `.svg` assets.

## Related Local-First Tools

- **[readme-visual-skill](https://github.com/sagox/readme-visual-skill)** — Audit READMEs (0–100) and generate adaptive dark/light SVG heroes, zero-DSL stack-icon flows, and benchmark cards
- **[devpad](https://github.com/sagox/devpad)** — 7.2 MB Go single-binary offline developer workbench (`pbpaste | devpad`, MCP/SSE/JWT inspectors & Go-WASM UI)
- **[thinkxray](https://github.com/sagox/thinkxray)** — Zero-config X-Ray, `PreToolUse` duplicate-read guard & 30-day salvage for local `~/.claude`, `~/.codex`, and `~/.gemini` sessions
- **[planpeek](https://github.com/sagox/planpeek)** — Offline SQL migration auditor, `EXPLAIN ANALYZE` flamegraph, visual diff SVG & `CREATE INDEX` advisor

## License

MIT — see [LICENSE](LICENSE).
