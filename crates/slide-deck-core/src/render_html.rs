use crate::parser::{
    escape_html, is_safe_url, strip_inline_md, Block, ChartBar, Deck, Slide, SlideLayout,
};
use crate::theme::{ThemeId, ALL_THEMES};

pub fn render_deck_html(deck: &Deck, default_theme: ThemeId) -> String {
    let theme = default_theme.palette();
    let total = deck.slides.len();

    let mut theme_css = String::new();
    let mut theme_slugs = Vec::new();
    for t in ALL_THEMES {
        theme_slugs.push(format!("\"{}\"", t.slug));
        theme_css.push_str(&format!(
            "html[data-theme=\"{slug}\"] {{\n\
             --bg: {bg}; --surface: {surface}; --surface-alt: {surface_alt};\n\
             --text: {text}; --muted: {muted}; --border: {border};\n\
             --accent: {accent}; --accent-soft: {accent_soft}; --accent-text: {accent_text};\n\
             --code-bg: {code_bg}; --code-text: {code_text};\n\
             --font-sans: {font_sans}; --font-heading: {font_heading}; --font-mono: {font_mono};\n\
             }}\n",
            slug = t.slug,
            bg = t.bg,
            surface = t.surface,
            surface_alt = t.surface_alt,
            text = t.text,
            muted = t.muted,
            border = t.border,
            accent = t.accent,
            accent_soft = t.accent_soft,
            accent_text = t.accent_text,
            code_bg = t.code_bg,
            code_text = t.code_text,
            font_sans = t.font_sans,
            font_heading = t.font_heading,
            font_mono = t.font_mono,
        ));
    }

    let mut slides_html = String::new();
    let mut grid_html = String::new();
    for slide in &deck.slides {
        slides_html.push_str(&render_slide_section(slide, &deck.meta.footer, total));
        let card_title = if slide.title.is_empty() {
            format!("Slide {}", slide.index)
        } else {
            slide.title.clone()
        };
        grid_html.push_str(&format!(
            "<button class=\"grid-card\" type=\"button\" data-goto=\"{idx}\">\
             <div class=\"grid-num\">#{idx} · {layout}</div>\
             <div class=\"grid-title\">{title}</div>\
             <div class=\"grid-meta\">{words} words{has_notes}</div>\
             </button>\n",
            idx = slide.index,
            layout = slide.layout.as_str(),
            title = escape_html(&card_title),
            words = slide.word_count,
            has_notes = if slide.notes.trim().is_empty() {
                ""
            } else {
                " · notes"
            },
        ));
    }

    let mut theme_options = String::new();
    for t in ALL_THEMES {
        let sel = if t.id == theme.id { " selected" } else { "" };
        theme_options.push_str(&format!(
            "<option value=\"{}\"{}>{}</option>",
            t.slug,
            sel,
            escape_html(t.name)
        ));
    }

    let doc_title = escape_html(&deck.meta.title);

    format!(
        r##"<!doctype html>
<html lang="en" data-theme="{default_slug}">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'none';" />
<title>{doc_title}</title>
<style>
{theme_css}
* {{ box-sizing: border-box; }}
html, body {{ margin: 0; padding: 0; width: 100%; height: 100%; background: var(--bg); color: var(--text); font-family: var(--font-sans); overflow: hidden; }}
.progress {{ position: fixed; top: 0; left: 0; height: 3px; background: var(--accent); width: 0%; transition: width 180ms ease; z-index: 40; }}
.stage {{ position: relative; width: 100vw; height: 100vh; display: flex; align-items: center; justify-content: center; padding: 28px 36px 64px; }}
.slide {{ display: none; width: min(1160px, 100%); height: min(680px, 100%); background: var(--surface); border: 1px solid var(--border); border-radius: 14px; padding: 44px 54px 36px; flex-direction: column; justify-content: space-between; box-shadow: 0 20px 50px rgba(0, 0, 0, 0.22); overflow-y: auto; }}
.slide.active {{ display: flex; }}
.slide-body {{ flex: 1; display: flex; flex-direction: column; justify-content: center; gap: 16px; }}
.slide.layout-cover .slide-body, .slide.layout-section .slide-body {{ align-items: flex-start; justify-content: center; padding: 20px 8px; }}
.slide.layout-cover h1 {{ font-size: clamp(2.2rem, 4.4vw, 3.6rem); line-height: 1.08; margin: 0 0 12px; letter-spacing: -0.025em; }}
.slide.layout-section h1 {{ font-size: clamp(2rem, 4vw, 3.1rem); border-left: 5px solid var(--accent); padding-left: 18px; margin: 0 0 10px; }}
.slide.layout-quote .slide-body {{ align-items: center; text-align: center; padding: 24px 40px; }}
.slide.layout-quote blockquote {{ font-family: var(--font-heading); font-size: clamp(1.35rem, 2.5vw, 2.05rem); line-height: 1.4; border-left: none; border-top: 3px solid var(--accent); border-bottom: 3px solid var(--accent); padding: 24px 12px; background: transparent; max-width: 820px; }}
h1, h2, h3 {{ font-family: var(--font-heading); color: var(--text); margin: 0; }}
h2 {{ font-size: clamp(1.55rem, 2.6vw, 2.25rem); letter-spacing: -0.02em; padding-bottom: 10px; border-bottom: 2px solid var(--accent-soft); margin-bottom: 6px; }}
h3 {{ font-size: clamp(1.1rem, 1.7vw, 1.4rem); color: var(--muted); font-weight: 500; }}
p, li {{ font-size: clamp(1rem, 1.35vw, 1.22rem); line-height: 1.55; margin: 4px 0; }}
ul, ol {{ margin: 6px 0; padding-left: 26px; display: flex; flex-direction: column; gap: 8px; }}
li::marker {{ color: var(--accent); font-weight: 700; }}
code {{ font-family: var(--font-mono); font-size: 0.9em; background: var(--accent-soft); color: var(--accent); padding: 2px 6px; border-radius: 5px; }}
pre {{ margin: 8px 0; background: var(--code-bg); color: var(--code-text); border: 1px solid var(--border); border-radius: 10px; padding: 16px 18px; overflow-x: auto; font-family: var(--font-mono); font-size: 0.9rem; line-height: 1.48; position: relative; }}
pre code {{ background: transparent; color: inherit; padding: 0; font-size: inherit; }}
.code-lang {{ font-size: 0.7rem; text-transform: uppercase; letter-spacing: 0.08em; color: var(--accent); font-family: var(--font-mono); margin-bottom: 6px; display: block; }}
a {{ color: var(--accent); text-decoration: underline; text-underline-offset: 3px; }}
.columns {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 28px; align-items: start; }}
.col {{ display: flex; flex-direction: column; gap: 12px; min-width: 0; }}
.metrics-grid {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 16px; margin-top: 8px; }}
.metric-card {{ background: var(--surface-alt); border: 1px solid var(--border); border-top: 3px solid var(--accent); border-radius: 10px; padding: 18px 20px; display: flex; flex-direction: column; gap: 6px; }}
.metric-label {{ font-size: 0.85rem; text-transform: uppercase; letter-spacing: 0.06em; color: var(--muted); font-weight: 600; }}
.metric-value {{ font-size: 1.65rem; font-weight: 800; font-family: var(--font-heading); color: var(--text); }}
table {{ width: 100%; border-collapse: collapse; margin: 8px 0; font-size: 0.96rem; }}
th, td {{ border: 1px solid var(--border); padding: 10px 14px; text-align: left; }}
th {{ background: var(--surface-alt); color: var(--text); font-weight: 700; border-bottom: 2px solid var(--accent); }}
blockquote {{ margin: 8px 0; padding: 12px 18px; border-left: 4px solid var(--accent); background: var(--accent-soft); border-radius: 0 8px 8px 0; }}
.callout-tag {{ display: inline-block; font-size: 0.72rem; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; color: var(--accent); margin-bottom: 4px; }}
.chart-svg {{ width: 100%; max-height: 280px; border: 1px solid var(--border); border-radius: 10px; background: var(--surface-alt); padding: 10px; }}
.slide-foot {{ display: flex; justify-content: space-between; align-items: center; padding-top: 14px; border-top: 1px solid var(--border); font-size: 0.82rem; color: var(--muted); font-family: var(--font-mono); }}
.hud {{ position: fixed; bottom: 14px; left: 50%; transform: translateX(-50%); display: flex; align-items: center; gap: 8px; background: var(--surface); border: 1px solid var(--border); border-radius: 999px; padding: 6px 12px; box-shadow: 0 8px 24px rgba(0, 0, 0, 0.22); z-index: 50; font-size: 0.82rem; }}
.hud button, .hud select {{ background: var(--surface-alt); color: var(--text); border: 1px solid var(--border); border-radius: 999px; padding: 5px 10px; cursor: pointer; font-size: 0.8rem; font-family: var(--font-sans); }}
.hud button:hover {{ border-color: var(--accent); color: var(--accent); }}
.hud .counter {{ font-family: var(--font-mono); color: var(--muted); padding: 0 6px; }}
.notes-drawer {{ position: fixed; right: 18px; bottom: 68px; width: min(440px, calc(100vw - 36px)); max-height: 36vh; overflow-y: auto; background: var(--surface); border: 1px solid var(--accent); border-radius: 12px; padding: 14px 18px; box-shadow: 0 14px 36px rgba(0, 0, 0, 0.35); z-index: 55; display: none; }}
.notes-drawer.open {{ display: block; }}
.notes-head {{ font-size: 0.75rem; font-family: var(--font-mono); text-transform: uppercase; letter-spacing: 0.08em; color: var(--accent); margin-bottom: 6px; display: flex; justify-content: space-between; }}
.notes-body {{ font-size: 0.94rem; line-height: 1.5; white-space: pre-wrap; color: var(--text); }}
.grid-modal {{ position: fixed; inset: 0; background: rgba(0, 0, 0, 0.78); z-index: 60; display: none; align-items: center; justify-content: center; padding: 28px; }}
.grid-modal.open {{ display: flex; }}
.grid-panel {{ width: min(1100px, 100%); max-height: 86vh; overflow-y: auto; background: var(--surface); border: 1px solid var(--border); border-radius: 14px; padding: 22px; }}
.grid-head {{ display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px; }}
.grid-cards {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 12px; }}
.grid-card {{ text-align: left; background: var(--surface-alt); color: var(--text); border: 1px solid var(--border); border-radius: 10px; padding: 14px; cursor: pointer; display: flex; flex-direction: column; gap: 6px; }}
.grid-card:hover, .grid-card.current {{ border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }}
.grid-num {{ font-size: 0.74rem; font-family: var(--font-mono); color: var(--accent); }}
.grid-title {{ font-weight: 700; font-size: 0.96rem; line-height: 1.3; }}
.grid-meta {{ font-size: 0.76rem; color: var(--muted); }}
@media (max-width: 780px) {{
  .stage {{ padding: 12px 12px 68px; }}
  .slide {{ padding: 24px 20px; }}
  .columns {{ grid-template-columns: 1fr; }}
}}
@media print {{
  @page {{ size: 16in 9in; margin: 0; }}
  html, body {{ overflow: visible; height: auto; }}
  .progress, .hud, .notes-drawer, .grid-modal {{ display: none !important; }}
  .stage {{ display: block; padding: 0; width: auto; height: auto; }}
  .slide {{ display: flex !important; width: 100vw; height: 100vh; page-break-after: always; break-after: page; border-radius: 0; box-shadow: none; border: none; }}
}}
</style>
</head>
<body>
<div class="progress" id="progress"></div>
<main class="stage" id="stage">
{slides_html}
</main>
<aside class="notes-drawer" id="notes-drawer" aria-live="polite">
  <div class="notes-head"><span>Speaker Notes (S)</span><span id="notes-slide-label">Slide 1</span></div>
  <div class="notes-body" id="notes-body"></div>
</aside>
<div class="grid-modal" id="grid-modal" role="dialog" aria-modal="true" aria-label="Slide Overview">
  <div class="grid-panel">
    <div class="grid-head">
      <strong>Slide Overview ({total} slides · Esc to close)</strong>
      <button type="button" id="btn-grid-close">Close</button>
    </div>
    <div class="grid-cards">{grid_html}</div>
  </div>
</div>
<nav class="hud" aria-label="Presentation Controls">
  <button type="button" id="btn-prev" title="Previous (Left Arrow)">Prev</button>
  <span class="counter" id="counter">1 / {total}</span>
  <button type="button" id="btn-next" title="Next (Right Arrow / Space)">Next</button>
  <button type="button" id="btn-notes" title="Speaker Notes (S)">Notes</button>
  <button type="button" id="btn-grid" title="Overview Grid (G)">Grid</button>
  <select id="theme-select" title="Switch Theme (T)">{theme_options}</select>
  <button type="button" id="btn-print" title="Print / Export 16:9 PDF (P)">PDF</button>
  <button type="button" id="btn-full" title="Fullscreen (F)">Full</button>
</nav>
<script>
(function () {{
  var slides = Array.prototype.slice.call(document.querySelectorAll('.slide'));
  var total = slides.length;
  var current = 0;
  var themes = [{theme_slugs}];
  var progress = document.getElementById('progress');
  var counter = document.getElementById('counter');
  var notesDrawer = document.getElementById('notes-drawer');
  var notesBody = document.getElementById('notes-body');
  var notesLabel = document.getElementById('notes-slide-label');
  var gridModal = document.getElementById('grid-modal');
  var themeSelect = document.getElementById('theme-select');

  function readHash() {{
    var m = /slide=(\d+)/.exec(window.location.hash || '');
    if (m) {{
      var n = parseInt(m[1], 10) - 1;
      if (!isNaN(n) && n >= 0 && n < total) return n;
    }}
    return 0;
  }}

  function show(idx) {{
    if (total === 0) return;
    current = Math.max(0, Math.min(total - 1, idx));
    slides.forEach(function (el, i) {{
      el.classList.toggle('active', i === current);
    }});
    var pct = ((current + 1) / total) * 100;
    progress.style.width = pct + '%';
    counter.textContent = (current + 1) + ' / ' + total;
    var note = slides[current].getAttribute('data-notes') || 'No speaker notes for this slide.';
    notesBody.textContent = note;
    notesLabel.textContent = 'Slide ' + (current + 1);
    document.querySelectorAll('.grid-card').forEach(function (c, i) {{
      c.classList.toggle('current', i === current);
    }});
    try {{
      history.replaceState(null, '', '#slide=' + (current + 1));
    }} catch (e) {{}}
  }}

  function cycleTheme() {{
    var cur = document.documentElement.getAttribute('data-theme') || themes[0];
    var idx = themes.indexOf(cur);
    var next = themes[(idx + 1) % themes.length];
    document.documentElement.setAttribute('data-theme', next);
    themeSelect.value = next;
  }}

  document.getElementById('btn-prev').addEventListener('click', function () {{ show(current - 1); }});
  document.getElementById('btn-next').addEventListener('click', function () {{ show(current + 1); }});
  document.getElementById('btn-notes').addEventListener('click', function () {{ notesDrawer.classList.toggle('open'); }});
  document.getElementById('btn-grid').addEventListener('click', function () {{ gridModal.classList.toggle('open'); }});
  document.getElementById('btn-grid-close').addEventListener('click', function () {{ gridModal.classList.remove('open'); }});
  document.getElementById('btn-print').addEventListener('click', function () {{ window.print(); }});
  document.getElementById('btn-full').addEventListener('click', function () {{
    if (!document.fullscreenElement) document.documentElement.requestFullscreen && document.documentElement.requestFullscreen();
    else document.exitFullscreen && document.exitFullscreen();
  }});
  themeSelect.addEventListener('change', function () {{
    document.documentElement.setAttribute('data-theme', themeSelect.value);
  }});
  document.querySelectorAll('.grid-card').forEach(function (btn) {{
    btn.addEventListener('click', function () {{
      var target = parseInt(btn.getAttribute('data-goto'), 10) - 1;
      gridModal.classList.remove('open');
      show(target);
    }});
  }});

  document.addEventListener('keydown', function (ev) {{
    if (ev.target && (ev.target.tagName === 'INPUT' || ev.target.tagName === 'TEXTAREA' || ev.target.tagName === 'SELECT')) return;
    if (ev.key === 'ArrowRight' || ev.key === ' ' || ev.key === 'ArrowDown' || ev.key === 'j') {{ ev.preventDefault(); show(current + 1); }}
    else if (ev.key === 'ArrowLeft' || ev.key === 'ArrowUp' || ev.key === 'k') {{ ev.preventDefault(); show(current - 1); }}
    else if (ev.key === 'Home') {{ show(0); }}
    else if (ev.key === 'End') {{ show(total - 1); }}
    else if (ev.key === 's' || ev.key === 'S') {{ notesDrawer.classList.toggle('open'); }}
    else if (ev.key === 'g' || ev.key === 'G') {{ gridModal.classList.toggle('open'); }}
    else if (ev.key === 't' || ev.key === 'T') {{ cycleTheme(); }}
    else if (ev.key === 'p' || ev.key === 'P') {{ window.print(); }}
    else if (ev.key === 'f' || ev.key === 'F') {{
      if (!document.fullscreenElement) document.documentElement.requestFullscreen && document.documentElement.requestFullscreen();
      else document.exitFullscreen && document.exitFullscreen();
    }}
    else if (ev.key === 'Escape') {{ gridModal.classList.remove('open'); notesDrawer.classList.remove('open'); }}
  }});

  window.addEventListener('hashchange', function () {{ show(readHash()); }});
  show(readHash());
}})();
</script>
</body>
</html>
"##,
        default_slug = theme.slug,
        doc_title = doc_title,
        theme_css = theme_css,
        slides_html = slides_html,
        total = total,
        grid_html = grid_html,
        theme_options = theme_options,
        theme_slugs = theme_slugs.join(","),
    )
}

fn render_slide_section(slide: &Slide, footer: &str, total: usize) -> String {
    let layout_class = format!("layout-{}", slide.layout.as_str());
    let active_class = if slide.index == 1 { " active" } else { "" };
    let notes_attr = escape_html(&slide.notes);

    let body_html = if slide.layout == SlideLayout::Split && slide.columns.len() >= 2 {
        let mut out = String::new();
        // If first column starts with a Heading, lift it above the 2-column grid for crisp layout
        let mut left_blocks = slide.columns[0].as_slice();
        if let Some(Block::Heading { level, text }) = left_blocks.first() {
            if *level <= 2 {
                out.push_str(&format!("<h{level}>{}</h{level}>\n", render_inline(text)));
                left_blocks = &left_blocks[1..];
            }
        }
        out.push_str("<div class=\"columns\">\n<div class=\"col\">\n");
        for b in left_blocks {
            out.push_str(&render_block(b, SlideLayout::Default));
        }
        out.push_str("</div>\n<div class=\"col\">\n");
        for b in &slide.columns[1] {
            out.push_str(&render_block(b, SlideLayout::Default));
        }
        out.push_str("</div>\n</div>\n");
        out
    } else {
        let mut out = String::new();
        for col in &slide.columns {
            for b in col {
                out.push_str(&render_block(b, slide.layout));
            }
        }
        out
    };

    format!(
        "<section class=\"slide {layout_class}{active_class}\" data-index=\"{idx}\" data-notes=\"{notes_attr}\">\n\
         <div class=\"slide-body\">\n{body_html}</div>\n\
         <footer class=\"slide-foot\"><span>{footer}</span><span>{idx} / {total}</span></footer>\n\
         </section>\n",
        layout_class = layout_class,
        active_class = active_class,
        idx = slide.index,
        notes_attr = notes_attr,
        body_html = body_html,
        footer = escape_html(footer),
        total = total,
    )
}

fn render_block(block: &Block, layout: SlideLayout) -> String {
    match block {
        Block::Heading { level, text } => {
            let lvl = (*level).clamp(1, 3);
            format!("<h{lvl}>{}</h{lvl}>\n", render_inline(text))
        }
        Block::Paragraph(p) => format!("<p>{}</p>\n", render_inline(p)),
        Block::List { ordered, items } => {
            if layout == SlideLayout::Metrics && !ordered {
                let mut cards = String::from("<div class=\"metrics-grid\">\n");
                for item in items {
                    let clean = strip_inline_md(item);
                    let (label, val) = if let Some((l, v)) = clean.split_once(':') {
                        (l.trim(), v.trim())
                    } else {
                        ("Metric", clean.trim())
                    };
                    cards.push_str(&format!(
                        "<div class=\"metric-card\"><span class=\"metric-label\">{}</span><span class=\"metric-value\">{}</span></div>\n",
                        escape_html(label),
                        escape_html(val)
                    ));
                }
                cards.push_str("</div>\n");
                cards
            } else {
                let tag = if *ordered { "ol" } else { "ul" };
                let mut out = format!("<{tag}>\n");
                for item in items {
                    out.push_str(&format!("<li>{}</li>\n", render_inline(item)));
                }
                out.push_str(&format!("</{tag}>\n"));
                out
            }
        }
        Block::Code { lang, code } => {
            let lang_tag = if lang.is_empty() {
                String::new()
            } else {
                format!("<span class=\"code-lang\">{}</span>", escape_html(lang))
            };
            format!("<pre>{lang_tag}<code>{}</code></pre>\n", escape_html(code))
        }
        Block::Chart { bars } => render_inline_chart_svg(bars),
        Block::Table { headers, rows } => {
            let mut out = String::from("<table><thead><tr>");
            for h in headers {
                out.push_str(&format!("<th>{}</th>", render_inline(h)));
            }
            out.push_str("</tr></thead><tbody>");
            for row in rows {
                out.push_str("<tr>");
                for cell in row {
                    out.push_str(&format!("<td>{}</td>", render_inline(cell)));
                }
                out.push_str("</tr>");
            }
            out.push_str("</tbody></table>\n");
            out
        }
        Block::Quote { callout, lines } => {
            let tag = callout
                .as_ref()
                .map(|c| format!("<div class=\"callout-tag\">{}</div>", escape_html(c)))
                .unwrap_or_default();
            let body: Vec<String> = lines
                .iter()
                .map(|l| format!("<p>{}</p>", render_inline(l)))
                .collect();
            format!("<blockquote>{tag}{}</blockquote>\n", body.join("\n"))
        }
    }
}

fn render_inline_chart_svg(bars: &[ChartBar]) -> String {
    let max_val = bars
        .iter()
        .map(|b| b.value)
        .fold(0.0_f64, f64::max)
        .max(1e-6);
    let row_h = 44usize;
    let height = 24 + bars.len() * row_h;
    let mut rows = String::new();
    for (idx, b) in bars.iter().enumerate() {
        let y = 16 + idx * row_h;
        let bar_w = ((b.value / max_val) * 380.0).round().max(12.0) as usize;
        let val_str = if b.value.fract() == 0.0 {
            format!("{:.0}", b.value)
        } else {
            format!("{:.1}", b.value)
        };
        let unit_str = if b.unit.is_empty() {
            String::new()
        } else {
            format!(" {}", b.unit)
        };
        rows.push_str(&format!(
            "<text x=\"12\" y=\"{ty}\" fill=\"var(--text)\" font-size=\"14\" font-weight=\"600\">{label}</text>\
             <rect x=\"250\" y=\"{ry}\" width=\"{bar_w}\" height=\"24\" rx=\"6\" fill=\"var(--accent)\" fill-opacity=\"{op}\"/>\
             <text x=\"{vx}\" y=\"{ty}\" fill=\"var(--text)\" font-size=\"13\" font-family=\"var(--font-mono)\">{val}{unit}</text>",
            ty = y + 17,
            ry = y,
            bar_w = bar_w,
            op = if idx == 0 { "1.0" } else { "0.72" },
            vx = 260 + bar_w,
            label = escape_html(&b.label),
            val = escape_html(&val_str),
            unit = escape_html(&unit_str),
        ));
    }
    format!(
        "<svg class=\"chart-svg\" viewBox=\"0 0 760 {height}\" xmlns=\"http://www.w3.org/2000/svg\" role=\"img\" aria-label=\"Bar Chart\">{rows}</svg>\n"
    )
}

fn render_inline(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < chars.len() {
        // Inline code `...`
        if chars[i] == '`' {
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == '`') {
                let code: String = chars[i + 1..i + 1 + end].iter().collect();
                out.push_str(&format!("<code>{}</code>", escape_html(&code)));
                i = i + 1 + end + 1;
                continue;
            }
        }

        // Bold **...**
        if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            if let Some(end) = find_double_star(&chars[i + 2..]) {
                let inner: String = chars[i + 2..i + 2 + end].iter().collect();
                out.push_str(&format!("<strong>{}</strong>", render_inline(&inner)));
                i = i + 2 + end + 2;
                continue;
            }
        }

        // Italic *...*
        if chars[i] == '*' {
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == '*') {
                if end > 0 {
                    let inner: String = chars[i + 1..i + 1 + end].iter().collect();
                    out.push_str(&format!("<em>{}</em>", render_inline(&inner)));
                    i = i + 1 + end + 1;
                    continue;
                }
            }
        }

        // Image ![alt](url) or Link [label](url)
        let is_img = chars[i] == '!' && i + 1 < chars.len() && chars[i + 1] == '[';
        let bracket_start = if is_img { i + 1 } else { i };
        if chars[bracket_start] == '[' {
            if let Some(close_b) = chars[bracket_start + 1..].iter().position(|&c| c == ']') {
                let b_end = bracket_start + 1 + close_b;
                if b_end + 1 < chars.len() && chars[b_end + 1] == '(' {
                    if let Some(close_p) = chars[b_end + 2..].iter().position(|&c| c == ')') {
                        let label: String = chars[bracket_start + 1..b_end].iter().collect();
                        let url: String = chars[b_end + 2..b_end + 2 + close_p].iter().collect();
                        if is_safe_url(&url) {
                            if is_img {
                                out.push_str(&format!(
                                    "<img src=\"{}\" alt=\"{}\" style=\"max-width:100%;max-height:320px;border-radius:8px;\" />",
                                    escape_html(url.trim()),
                                    escape_html(&label)
                                ));
                            } else {
                                out.push_str(&format!(
                                    "<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">{}</a>",
                                    escape_html(url.trim()),
                                    escape_html(&label)
                                ));
                            }
                        } else {
                            out.push_str(&escape_html(&label));
                        }
                        i = b_end + 2 + close_p + 1;
                        continue;
                    }
                }
            }
        }

        let ch = chars[i];
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
        i += 1;
    }

    out
}

fn find_double_star(chars: &[char]) -> Option<usize> {
    let mut i = 0;
    while i + 1 < chars.len() {
        if chars[i] == '*' && chars[i + 1] == '*' {
            return Some(i);
        }
        i += 1;
    }
    None
}
