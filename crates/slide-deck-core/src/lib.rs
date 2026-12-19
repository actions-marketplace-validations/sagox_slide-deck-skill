pub mod audit;
pub mod json;
pub mod parser;
pub mod render_html;
pub mod render_svg;
pub mod templates;
pub mod theme;

pub use audit::{audit_deck, AuditFinding, DeckAuditReport};
pub use parser::{parse_deck, Deck, DeckMeta, Slide, SlideLayout};
pub use render_html::render_deck_html;
pub use render_svg::{render_grid_svg, render_hero_svg, render_slide_svg};
pub use templates::get_starter_template;
pub use theme::{themes_json, ThemeId, ThemePalette, ALL_THEMES};

pub fn render_picture_snippet(dark_rel: &str, light_rel: &str, alt: &str) -> String {
    format!(
        "<picture>\n  <source media=\"(prefers-color-scheme: dark)\" srcset=\"{dark_rel}\" />\n  <source media=\"(prefers-color-scheme: light)\" srcset=\"{light_rel}\" />\n  <img alt=\"{alt}\" src=\"{dark_rel}\" width=\"100%\" />\n</picture>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_frontmatter_and_fenced_hr() {
        let md = r#"---
title: Test Talk
author: sagox
theme: blueprint
---

# Slide One

```markdown
---
not-a-slide-break
---
```

???
Note one

---

## Slide Two
- Alpha
- Beta
"#;
        let deck = parse_deck(md, None);
        assert_eq!(deck.meta.title, "Test Talk");
        assert_eq!(deck.meta.theme.as_deref(), Some("blueprint"));
        assert_eq!(deck.slides.len(), 2);
        assert_eq!(deck.slides[0].notes, "Note one");
    }

    #[test]
    fn renders_all_12_themes_and_escapes_xss() {
        let md = "# [Bad](javascript:alert(1)) <script>x</script>\n\n- Item `ok`\n\n---\n\n## Slide 2\n\n```chart\nRust: 1.8 ms\nNode: 42.0 ms\n```";
        let deck = parse_deck(md, None);
        for t in ALL_THEMES {
            let html = render_deck_html(&deck, t.id);
            assert!(html.contains(&format!("data-theme=\"{}\"", t.slug)));
            assert!(!html.contains("javascript:alert(1)"));
            assert!(!html.contains("<script>x</script>"));
            assert!(html.contains("&lt;script&gt;x&lt;/script&gt;"));
            let grid = render_grid_svg(&deck, t.id);
            assert!(grid.starts_with("<svg "));
            assert!(grid.ends_with("</svg>"));
        }
    }

    #[test]
    fn audit_catches_wall_of_text_and_passes_good_deck() {
        let good = get_starter_template("tech-talk", "Good Deck", "obsidian").unwrap();
        let good_deck = parse_deck(&good, None);
        let good_rep = audit_deck(&good_deck, &[]);
        assert_eq!(good_rep.score, 100, "findings: {:?}", good_rep.findings);

        let wall_words = vec!["word"; 190].join(" ");
        let bad = format!("# Giant Slide\n\n{wall_words}\n\n- 🚀 Blazing fast\n- ✨ Magic\n");
        let bad_deck = parse_deck(&bad, None);
        let bad_rep = audit_deck(&bad_deck, &[]);
        assert!(bad_rep.score < 50);
    }

    #[test]
    fn split_layout_and_metrics_render_cleanly() {
        let md = r#"<!-- layout: split -->
## Left vs Right

- Point A

|||

```rust
fn main() {}
```

---

<!-- layout: metrics -->
## Numbers

- **Speed:** 1.8 ms
- **Binary:** 520 KB
"#;
        let deck = parse_deck(md, None);
        assert_eq!(deck.slides[0].layout, SlideLayout::Split);
        assert_eq!(deck.slides[1].layout, SlideLayout::Metrics);
        let html = render_deck_html(&deck, ThemeId::Swiss);
        assert!(html.contains("class=\"columns\""));
        assert!(html.contains("class=\"metrics-grid\""));
    }

    #[test]
    fn audit_detects_broken_local_links() {
        let md = "# Deck\n\n![Missing](docs/missing.svg)\n\n---\n\n## Two\n\n- ok\n\n---\n\n## Three\n\n- ok\n";
        let deck = parse_deck(md, None);
        let rep = audit_deck(&deck, &["README.md".to_string()]);
        assert_eq!(rep.broken_links.len(), 1);
        assert_eq!(rep.broken_links[0].1, "docs/missing.svg");
    }
}
