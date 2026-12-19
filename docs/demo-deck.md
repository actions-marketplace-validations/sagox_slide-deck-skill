---
title: slide-deck-skill Showcase
author: sagox
theme: obsidian
footer: slide-deck-skill Showcase · Live Showcase
---

<!-- layout: cover -->
# slide-deck-skill Showcase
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
