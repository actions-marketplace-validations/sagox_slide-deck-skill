---
name: slide-deck-skill
description: Build and audit single-file 12-theme HTML/PDF slide decks and 16:9 SVG previews from plain Markdown in ~3 ms offline via CLI or MCP.
---

# slide-deck-skill

Use `slide-deck-skill` when the user wants to generate a presentation deck, pitch deck, architecture RFC deck, or visual slide preview from Markdown or a prompt without cloud slide tools or JS bundlers.

## Quick Workflow

1. **Scaffold a starter deck (optional):**
   ```bash
   slide-deck-skill init "Quarterly Engineering Review" --template tech-talk --theme obsidian --out deck.md
   ```
   Templates: `tech-talk`, `pitch`, `architecture`, `demo`.
2. **Author concise slides in Markdown (`deck.md`):**
   - Separate slides with `---`
   - Add presenter talking points after `???`
   - Use `<!-- layout: cover|split|metrics|quote|section -->` and `|||` for two-column splits
   - Use ```` ```chart ```` blocks (`Label: 1.8 ms`) for crisp inline vector bar charts
3. **Audit before building (0-100 across 8 checks):**
   ```bash
   slide-deck-skill audit deck.md --strict --min-score 80
   ```
4. **Compile single-file offline HTML5 deck (12 themes + speaker notes + grid + PDF print):**
   ```bash
   slide-deck-skill build deck.md --theme obsidian --out deck.html
   ```
   Themes: `obsidian`, `swiss`, `editorial`, `terminal`, `blueprint`, `paper`, `bauhaus`, `slate`, `executive`, `terracotta`, `nordic`, `contrast`.
5. **Generate adaptive dark/light SVG gallery previews for `README.md`:**
   ```bash
   slide-deck-skill preview deck.md --mode both --out docs/gallery.svg --picture
   ```

## MCP Tools (`slide-deck-skill mcp`)

- `init_deck(template, title, theme)` -> starter Markdown
- `audit_deck(markdown)` -> JSON audit report (0-100)
- `build_deck(markdown, theme, title)` -> standalone single-file HTML5 presentation
- `preview_svg(markdown, theme, slide)` -> 1200x650 6-slide grid or 1200x675 single-slide SVG
- `list_themes()` -> all 12 curated themes
