pub fn get_starter_template(template: &str, title: &str, theme: &str) -> Result<String, String> {
    let clean_title = if title.trim().is_empty() {
        "My Engineering Deck"
    } else {
        title.trim()
    };
    let clean_theme = if theme.trim().is_empty() {
        "obsidian"
    } else {
        theme.trim()
    };

    match template.trim().to_ascii_lowercase().as_str() {
        "tech-talk" | "talk" | "default" => Ok(format!(
            r#"---
title: {clean_title}
author: sagox
theme: {clean_theme}
footer: {clean_title} · Built offline with slide-deck-skill
---

<!-- layout: cover -->
# {clean_title}
### Deterministic single-file presentations from plain Markdown

- Zero external fonts, CDNs, or JavaScript frameworks
- Works offline in browsers, speaker view, and PDF print

???
Welcome everyone. Press S to toggle speaker notes, G for slide overview, and T to cycle through all 12 themes live.

---

## Why Single-File Markdown Decks?

- **Version controlled:** Plain `.md` diffs cleanly in Git PRs
- **Zero lock-in:** Compiles to one standalone `.html` file (`< 40 KB`)
- **Instant print:** Press `P` or `Cmd/Ctrl+P` for crisp 16:9 PDF export
- **Agent-ready:** Deterministic audit (`0-100`) catches wall-of-text slides

???
Highlight why plain Markdown + deterministic compilation beats heavy web bundlers and proprietary cloud slide editors.

---

<!-- layout: split -->
## Two-Column Architecture

Left column explains the core model:

1. Parse YAML frontmatter & `---` slides
2. Render clean semantic HTML & inline SVG charts
3. Embed keyboard navigation + 12 CSS themes

|||

```bash
# Build offline single-file HTML deck
slide-deck-skill build deck.md --theme {clean_theme} --out deck.html

# Audit deck quality (0-100) before sharing
slide-deck-skill audit deck.md --strict --min-score 80
```

???
Use ||| inside a split layout to place explanation on the left and runnable code on the right.

---

## Measured Performance

```chart
slide-deck-skill (Rust): 1.8 ms
Node Bundler Deck: 420.0 ms
Headless Chromium Export: 1850.0 ms
```

> [!TIP]
> Fenced `chart` blocks compile directly to crisp inline vector SVGs with zero JavaScript charting libraries.

???
Keep data visual and concrete. One clear chart communicates more than five bullet points.

---

<!-- layout: quote -->
> "Make the simple case effortless, keep the artifact self-contained, and let engineers inspect every byte."

— Engineering Design Principle

???
End or transition with a clear takeaway statement before Q&A.
"#
        )),
        "pitch" | "startup" => Ok(format!(
            r#"---
title: {clean_title}
author: Founder
theme: {clean_theme}
footer: {clean_title}
---

<!-- layout: cover -->
# {clean_title}
### Problem, Wedge, Traction, and Roadmap in 5 Crisp Slides

- Zero-setup demo · 100% offline artifact

???
Open with one crisp sentence explaining who this is for and what changes today.

---

<!-- layout: metrics -->
## Key Traction Snapshot

- **Binary Size:** 490 KB
- **Cold Start:** 1.8 ms
- **External Deps:** 0 crates
- **Themes Built-In:** 12 curated

???
Lead with concrete, verifiable metrics rather than adjectives.

---

<!-- layout: split -->
## Problem vs. Solution

**Today's Friction**
- Bloated slide tools require cloud accounts and manual formatting
- AI-generated slides break offline or leak corporate data

|||

**Our Wedge**
- One Markdown file compiles to a portable HTML/PDF deck in `< 2 ms`
- Built-in 8-check quality audit prevents text walls automatically

???
Keep the contrast crisp and direct.

---

## Competitive Landscape

| Capability | {clean_title} | Legacy Web Decks | Cloud AI Slides |
|---|---|---|---|
| Single-file offline HTML | Yes | Requires npm/vite | No |
| Zero external CDN calls | Yes | Often external fonts | No |
| Deterministic 0-100 audit | Yes | No | No |
| 16:9 clean PDF print | Yes | Partial | Export gated |

???
Show concrete capability rows that prospects can verify in 30 seconds.

---

<!-- layout: section -->
# Next Steps
### Try it in 10 seconds: `npx skills add sagox/slide-deck-skill`

???
Close with one unambiguous call to action.
"#
        )),
        "architecture" | "arch" | "rfc" => Ok(format!(
            r#"---
title: {clean_title}
author: Architecture Review
theme: {clean_theme}
footer: {clean_title} · RFC Review
---

<!-- layout: cover -->
# {clean_title}
### System Design, Data Flow, and Failure Modes

- RFC Review Deck · Generated from Markdown

???
Frame the architectural constraints and decision deadline upfront.

---

<!-- layout: split -->
## System Boundaries & Invariants

- **Parser:** Deterministic single-pass Markdown + YAML frontmatter
- **Renderer:** Escaped HTML5 + vector SVG charts (`connect-src 'none'`)
- **Budget:** `< 1 MB` native CLI, `< 300 KB` WASM studio

|||

```text
Markdown (.md)
   ├──▶ audit_deck()  ──▶ 0-100 Score + Fixes
   ├──▶ render_html() ──▶ Single-File Deck (.html)
   └──▶ render_svg()  ──▶ 16:9 Preview / Grid SVG
```

???
Walk through each boundary and its invariants.

---

## Latency & Footprint Budget

```chart
Core Parse + Render: 1.4 ms
8-Check Quality Audit: 0.4 ms
SVG Grid Preview: 0.9 ms
```

> [!IMPORTANT]
> Every external input is HTML-escaped before interpolation; zero external network requests are emitted.

???
Emphasize security and latency invariants.

---

## Open Tradeoffs & Non-Goals

- **Non-Goal:** WYSIWYG drag-and-drop canvas editing
- **Non-Goal:** Embedded video transcoding or proprietary PPTX macros
- **Tradeoff:** Fixed 12-theme token system guarantees legibility across projectors

???
Explicitly document non-goals so reviewers focus on the real design surface.
"#
        )),
        "demo" | "showcase" => Ok(format!(
            r#"---
title: {clean_title}
author: sagox
theme: {clean_theme}
footer: {clean_title} · Live Showcase
---

<!-- layout: cover -->
# {clean_title}
### Live Showcase Deck (Press `T` to Cycle 12 Themes)

- `←/→` Navigate · `S` Speaker Notes · `G` Overview Grid · `P` Print PDF

???
Welcome to the interactive showcase deck. Try pressing T right now to watch all 12 curated themes transform the presentation.

---

<!-- layout: metrics -->
## Built for Speed & Clarity

- **12 Themes:** Instant live switch (`T`)
- **8 Checks:** Anti-wall-of-text audit
- **0 CDNs:** Works offline on flights
- **1 File:** Share or archive anywhere

???
Each metric card renders automatically when using the metrics layout.

---

<!-- layout: split -->
## Code + Explanation Side-by-Side

1. Write normal Markdown separated by `---`
2. Add speaker notes below `???`
3. Render charts with fenced `chart` blocks

|||

```rust
let deck = parse_deck(markdown, None);
let report = audit_deck(&deck, &[]);
let html = render_deck_html(&deck, ThemeId::Obsidian);
```

???
Show how little code is needed to parse, audit, and render.

---

## Benchmarks That Render Automatically

```chart
Rust CLI Build: 1.8 ms
WASM Browser Render: 2.3 ms
Node Slide Bundler: 380.0 ms
```

> [!NOTE]
> Use `slide-deck-skill preview deck.md --mode both --out docs/gallery.svg` to generate adaptive dark/light SVG previews for your `README.md`.

???
Remind viewers they can generate SVG thumbnails straight into their README.
"#
        )),
        other => Err(format!(
            "unknown template '{other}' (expected tech-talk, pitch, architecture, or demo)"
        )),
    }
}
