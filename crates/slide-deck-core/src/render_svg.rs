use crate::parser::{escape_html, strip_inline_md, Block, Deck, Slide, SlideLayout};
use crate::theme::{ThemeId, ThemePalette};

pub fn render_slide_svg(deck: &Deck, slide_index_1based: usize, theme_id: ThemeId) -> String {
    let p = theme_id.palette();
    let idx = slide_index_1based
        .saturating_sub(1)
        .min(deck.slides.len().saturating_sub(1));
    let slide = &deck.slides[idx];

    let mut body = String::new();
    render_slide_content_into(&mut body, slide, p, 64, 108, 1072, 1.0);

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1200 675\" width=\"1200\" height=\"675\" role=\"img\" aria-label=\"{aria}\">\n\
         <rect width=\"1200\" height=\"675\" fill=\"{bg}\"/>\n\
         <rect x=\"28\" y=\"28\" width=\"1144\" height=\"619\" rx=\"18\" fill=\"{surface}\" stroke=\"{border}\" stroke-width=\"1.5\"/>\n\
         <rect x=\"28\" y=\"28\" width=\"1144\" height=\"6\" rx=\"3\" fill=\"{accent}\"/>\n\
         <text x=\"64\" y=\"68\" fill=\"{accent}\" font-family=\"{mono}\" font-size=\"13\" font-weight=\"700\" letter-spacing=\"1.2\">{theme_badge} · {layout_badge}</text>\n\
         {body}\n\
         <line x1=\"64\" y1=\"596\" x2=\"1136\" y2=\"596\" stroke=\"{border}\" stroke-width=\"1\"/>\n\
         <text x=\"64\" y=\"624\" fill=\"{muted}\" font-family=\"{mono}\" font-size=\"14\">{footer}</text>\n\
         <text x=\"1136\" y=\"624\" text-anchor=\"end\" fill=\"{muted}\" font-family=\"{mono}\" font-size=\"14\">{num} / {total}</text>\n\
         </svg>",
        aria = escape_html(&slide.title),
        bg = p.bg,
        surface = p.surface,
        border = p.border,
        accent = p.accent,
        mono = p.font_mono,
        theme_badge = escape_html(&p.name.to_ascii_uppercase()),
        layout_badge = escape_html(&slide.layout.as_str().to_ascii_uppercase()),
        body = body,
        muted = p.muted,
        footer = escape_html(&truncate(&deck.meta.footer, 64)),
        num = slide.index,
        total = deck.slides.len(),
    )
}

pub fn render_grid_svg(deck: &Deck, theme_id: ThemeId) -> String {
    let p = theme_id.palette();
    let max_cards = 6usize;
    let shown = deck.slides.len().min(max_cards);

    let mut cards = String::new();
    for (i, slide) in deck.slides.iter().enumerate().take(shown) {
        let col = i % 3;
        let row = i / 3;
        let cx = 44 + col * 376;
        let cy = 112 + row * 252;
        let cw = 356;
        let ch = 228;

        cards.push_str(&format!(
            "<rect x=\"{cx}\" y=\"{cy}\" width=\"{cw}\" height=\"{ch}\" rx=\"12\" fill=\"{surface}\" stroke=\"{border}\" stroke-width=\"1.5\"/>\n\
             <rect x=\"{cx}\" y=\"{cy}\" width=\"{cw}\" height=\"5\" rx=\"2\" fill=\"{accent}\"/>\n\
             <text x=\"{tx}\" y=\"{ty}\" fill=\"{accent}\" font-family=\"{mono}\" font-size=\"11\" font-weight=\"700\">SLIDE {num} · {layout}</text>\n",
            surface = p.surface,
            border = p.border,
            accent = p.accent,
            mono = p.font_mono,
            tx = cx + 18,
            ty = cy + 28,
            num = slide.index,
            layout = slide.layout.as_str().to_ascii_uppercase(),
        ));

        render_mini_card_content(&mut cards, slide, p, cx + 18, cy + 56, cw - 36);
    }

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1200 650\" width=\"1200\" height=\"650\" role=\"img\" aria-label=\"{title}\">\n\
         <rect width=\"1200\" height=\"650\" rx=\"16\" fill=\"{bg}\"/>\n\
         <rect x=\"1\" y=\"1\" width=\"1198\" height=\"648\" rx=\"15\" fill=\"none\" stroke=\"{border}\" stroke-width=\"1.5\"/>\n\
         <text x=\"44\" y=\"48\" fill=\"{accent}\" font-family=\"{mono}\" font-size=\"13\" font-weight=\"700\" letter-spacing=\"1.4\">SLIDE-DECK-SKILL · THEME: {theme_name}</text>\n\
         <text x=\"44\" y=\"82\" fill=\"{text}\" font-family=\"{sans}\" font-size=\"28\" font-weight=\"800\">{title}</text>\n\
         <text x=\"1156\" y=\"80\" text-anchor=\"end\" fill=\"{muted}\" font-family=\"{mono}\" font-size=\"14\">{total} slides · offline HTML + PDF + SVG</text>\n\
         {cards}\n\
         <text x=\"44\" y=\"626\" fill=\"{muted}\" font-family=\"{mono}\" font-size=\"13\">12 curated offline themes · S speaker notes · G overview · T live theme switch · P PDF print</text>\n\
         </svg>",
        title = escape_html(&truncate(&deck.meta.title, 54)),
        bg = p.bg,
        border = p.border,
        accent = p.accent,
        mono = p.font_mono,
        sans = p.font_sans,
        text = p.text,
        muted = p.muted,
        theme_name = escape_html(&p.name.to_ascii_uppercase()),
        total = deck.slides.len(),
        cards = cards,
    )
}

pub fn render_hero_svg(theme_id: ThemeId) -> String {
    let p = theme_id.palette();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1200 400\" width=\"1200\" height=\"400\" role=\"img\" aria-label=\"slide-deck-skill hero banner\">\n\
         <rect width=\"1200\" height=\"400\" rx=\"18\" fill=\"{bg}\"/>\n\
         <rect x=\"1\" y=\"1\" width=\"1198\" height=\"398\" rx=\"17\" fill=\"none\" stroke=\"{border}\" stroke-width=\"1.5\"/>\n\
         <rect x=\"48\" y=\"48\" width=\"72\" height=\"6\" rx=\"3\" fill=\"{accent}\"/>\n\
         <text x=\"134\" y=\"55\" fill=\"{accent}\" font-family=\"{mono}\" font-size=\"13\" font-weight=\"700\" letter-spacing=\"1.5\">ZERO-DEPENDENCY AGENT SKILL · CLI · WASM · MCP</text>\n\
         <text x=\"48\" y=\"122\" fill=\"{text}\" font-family=\"{sans}\" font-size=\"54\" font-weight=\"800\" letter-spacing=\"-1\">slide-deck-skill</text>\n\
         <text x=\"48\" y=\"166\" fill=\"{muted}\" font-family=\"{sans}\" font-size=\"22\">Turn Markdown into single-file 12-theme HTML/PDF decks &amp; 16:9 SVG previews in &lt;2 ms offline.</text>\n\
         <g font-family=\"{mono}\" font-size=\"13\" font-weight=\"600\">\n\
           <rect x=\"48\" y=\"204\" width=\"148\" height=\"34\" rx=\"8\" fill=\"{surface}\" stroke=\"{border}\"/><text x=\"122\" y=\"226\" text-anchor=\"middle\" fill=\"{text}\">0 External Crates</text>\n\
           <rect x=\"208\" y=\"204\" width=\"136\" height=\"34\" rx=\"8\" fill=\"{surface}\" stroke=\"{border}\"/><text x=\"276\" y=\"226\" text-anchor=\"middle\" fill=\"{text}\">12 Curated Themes</text>\n\
           <rect x=\"356\" y=\"204\" width=\"142\" height=\"34\" rx=\"8\" fill=\"{surface}\" stroke=\"{border}\"/><text x=\"427\" y=\"226\" text-anchor=\"middle\" fill=\"{text}\">8-Check Auditor</text>\n\
           <rect x=\"510\" y=\"204\" width=\"146\" height=\"34\" rx=\"8\" fill=\"{surface}\" stroke=\"{border}\"/><text x=\"583\" y=\"226\" text-anchor=\"middle\" fill=\"{text}\">Strict-CSP WASM</text>\n\
         </g>\n\
         <rect x=\"48\" y=\"276\" width=\"608\" height=\"64\" rx=\"10\" fill=\"{code_bg}\" stroke=\"{border}\"/>\n\
         <text x=\"70\" y=\"304\" fill=\"{accent}\" font-family=\"{mono}\" font-size=\"14\">$ npx skills add sagox/slide-deck-skill</text>\n\
         <text x=\"70\" y=\"326\" fill=\"{code_text}\" font-family=\"{mono}\" font-size=\"14\">$ slide-deck-skill build deck.md --theme obsidian --out deck.html</text>\n\
         <g transform=\"translate(706,48)\">\n\
           <rect x=\"0\" y=\"0\" width=\"446\" height=\"292\" rx=\"14\" fill=\"{surface}\" stroke=\"{border}\" stroke-width=\"1.5\"/>\n\
           <rect x=\"0\" y=\"0\" width=\"446\" height=\"6\" rx=\"3\" fill=\"{accent}\"/>\n\
           <text x=\"24\" y=\"34\" fill=\"{accent}\" font-family=\"{mono}\" font-size=\"11\" font-weight=\"700\">SINGLE-FILE DECK PREVIEW · #slide=1</text>\n\
           <text x=\"24\" y=\"70\" fill=\"{text}\" font-family=\"{sans}\" font-size=\"22\" font-weight=\"800\">Architecture Review</text>\n\
           <rect x=\"24\" y=\"92\" width=\"190\" height=\"76\" rx=\"8\" fill=\"{surface_alt}\" stroke=\"{border}\"/>\n\
           <text x=\"38\" y=\"118\" fill=\"{muted}\" font-family=\"{mono}\" font-size=\"11\">BUILD LATENCY</text>\n\
           <text x=\"38\" y=\"148\" fill=\"{text}\" font-family=\"{sans}\" font-size=\"24\" font-weight=\"800\">1.8 ms</text>\n\
           <rect x=\"230\" y=\"92\" width=\"192\" height=\"76\" rx=\"8\" fill=\"{surface_alt}\" stroke=\"{border}\"/>\n\
           <text x=\"244\" y=\"118\" fill=\"{muted}\" font-family=\"{mono}\" font-size=\"11\">AUDIT SCORE</text>\n\
           <text x=\"244\" y=\"148\" fill=\"{accent}\" font-family=\"{sans}\" font-size=\"24\" font-weight=\"800\">100 / 100</text>\n\
           <rect x=\"24\" y=\"186\" width=\"398\" height=\"74\" rx=\"8\" fill=\"{code_bg}\" stroke=\"{border}\"/>\n\
           <text x=\"38\" y=\"214\" fill=\"{code_text}\" font-family=\"{mono}\" font-size=\"12\">←/→ nav · S speaker notes · G grid · T 12 themes · P PDF</text>\n\
           <text x=\"38\" y=\"238\" fill=\"{accent}\" font-family=\"{mono}\" font-size=\"12\">Zero CDN · Zero Node · 100% offline HTML5</text>\n\
         </g>\n\
         </svg>",
        bg = p.bg,
        border = p.border,
        accent = p.accent,
        mono = p.font_mono,
        sans = p.font_sans,
        text = p.text,
        muted = p.muted,
        surface = p.surface,
        surface_alt = p.surface_alt,
        code_bg = p.code_bg,
        code_text = p.code_text,
    )
}

fn render_mini_card_content(
    out: &mut String,
    slide: &Slide,
    p: &ThemePalette,
    x: usize,
    mut y: usize,
    _w: usize,
) {
    let title = if slide.title.is_empty() {
        format!("Slide {}", slide.index)
    } else {
        slide.title.clone()
    };
    out.push_str(&format!(
        "<text x=\"{x}\" y=\"{y}\" fill=\"{text}\" font-family=\"{sans}\" font-size=\"17\" font-weight=\"800\">{title}</text>\n",
        text = p.text,
        sans = p.font_sans,
        title = escape_html(&truncate(&title, 34)),
    ));
    y += 24;

    let mut lines_left = 4usize;
    for col in &slide.columns {
        for b in col {
            if lines_left == 0 {
                break;
            }
            match b {
                Block::Heading { level, .. } if *level <= 2 => {}
                Block::Heading { text, .. } | Block::Paragraph(text) => {
                    out.push_str(&format!(
                        "<text x=\"{x}\" y=\"{y}\" fill=\"{muted}\" font-family=\"{sans}\" font-size=\"12\">{t}</text>\n",
                        muted = p.muted,
                        sans = p.font_sans,
                        t = escape_html(&truncate(&strip_inline_md(text), 44)),
                    ));
                    y += 20;
                    lines_left -= 1;
                }
                Block::List { items, .. } => {
                    for item in items.iter().take(lines_left) {
                        out.push_str(&format!(
                            "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"2.5\" fill=\"{accent}\"/><text x=\"{tx}\" y=\"{y}\" fill=\"{muted}\" font-family=\"{sans}\" font-size=\"12\">{t}</text>\n",
                            cx = x + 4,
                            cy = y - 4,
                            tx = x + 14,
                            accent = p.accent,
                            muted = p.muted,
                            sans = p.font_sans,
                            t = escape_html(&truncate(&strip_inline_md(item), 40)),
                        ));
                        y += 20;
                        lines_left -= 1;
                    }
                }
                Block::Code { lang, .. } => {
                    out.push_str(&format!(
                        "<rect x=\"{x}\" y=\"{ry}\" width=\"318\" height=\"32\" rx=\"6\" fill=\"{code_bg}\"/>\n\
                         <text x=\"{tx}\" y=\"{ty}\" fill=\"{code_text}\" font-family=\"{mono}\" font-size=\"11\">[{lang}] code block</text>\n",
                        ry = y - 12,
                        tx = x + 10,
                        ty = y + 8,
                        code_bg = p.code_bg,
                        code_text = p.code_text,
                        mono = p.font_mono,
                        lang = if lang.is_empty() { "code" } else { lang.as_str() },
                    ));
                    y += 38;
                    lines_left = lines_left.saturating_sub(2);
                }
                Block::Chart { bars } => {
                    for bar in bars.iter().take(2) {
                        out.push_str(&format!(
                            "<rect x=\"{x}\" y=\"{ry}\" width=\"180\" height=\"12\" rx=\"3\" fill=\"{accent}\" fill-opacity=\"0.85\"/>\n\
                             <text x=\"{tx}\" y=\"{y}\" fill=\"{muted}\" font-family=\"{mono}\" font-size=\"10\">{lbl}</text>\n",
                            ry = y - 10,
                            tx = x + 190,
                            accent = p.accent,
                            muted = p.muted,
                            mono = p.font_mono,
                            lbl = escape_html(&truncate(&bar.label, 18)),
                        ));
                        y += 18;
                        lines_left = lines_left.saturating_sub(1);
                    }
                }
                Block::Table { headers, .. } => {
                    out.push_str(&format!(
                        "<rect x=\"{x}\" y=\"{ry}\" width=\"318\" height=\"26\" rx=\"5\" fill=\"{alt}\" stroke=\"{border}\"/>\n\
                         <text x=\"{tx}\" y=\"{ty}\" fill=\"{text}\" font-family=\"{mono}\" font-size=\"11\">Table: {cols}</text>\n",
                        ry = y - 12,
                        tx = x + 10,
                        ty = y + 5,
                        alt = p.surface_alt,
                        border = p.border,
                        text = p.text,
                        mono = p.font_mono,
                        cols = escape_html(&truncate(&headers.join(" | "), 32)),
                    ));
                    y += 32;
                    lines_left = lines_left.saturating_sub(2);
                }
                Block::Quote { lines, .. } => {
                    if let Some(first) = lines.first() {
                        out.push_str(&format!(
                            "<text x=\"{x}\" y=\"{y}\" fill=\"{accent}\" font-family=\"{sans}\" font-size=\"12\" font-style=\"italic\">\"{t}\"</text>\n",
                            accent = p.accent,
                            sans = p.font_sans,
                            t = escape_html(&truncate(&strip_inline_md(first), 40)),
                        ));
                        y += 20;
                        lines_left -= 1;
                    }
                }
            }
        }
    }
}

fn render_slide_content_into(
    out: &mut String,
    slide: &Slide,
    p: &ThemePalette,
    x: usize,
    mut y: usize,
    w: usize,
    _scale: f64,
) {
    let max_y = 565usize;

    if slide.layout == SlideLayout::Split && slide.columns.len() >= 2 {
        let mut left = slide.columns[0].as_slice();
        if let Some(Block::Heading { text, .. }) = left.first() {
            out.push_str(&format!(
                "<text x=\"{x}\" y=\"{y}\" fill=\"{text_c}\" font-family=\"{sans}\" font-size=\"32\" font-weight=\"800\">{t}</text>\n",
                text_c = p.text,
                sans = p.font_sans,
                t = escape_html(&truncate(&strip_inline_md(text), 56)),
            ));
            y += 46;
            left = &left[1..];
        }
        let col_w = (w - 36) / 2;
        let mut ly = y;
        for b in left {
            if ly >= max_y {
                break;
            }
            ly = render_svg_block(out, b, p, x, ly, col_w, max_y, slide.layout);
        }
        let mut ry = y;
        let rx = x + col_w + 36;
        for b in &slide.columns[1] {
            if ry >= max_y {
                break;
            }
            ry = render_svg_block(out, b, p, rx, ry, col_w, max_y, slide.layout);
        }
        return;
    }

    for col in &slide.columns {
        for b in col {
            if y >= max_y {
                break;
            }
            y = render_svg_block(out, b, p, x, y, w, max_y, slide.layout);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_svg_block(
    out: &mut String,
    b: &Block,
    p: &ThemePalette,
    x: usize,
    mut y: usize,
    w: usize,
    max_y: usize,
    layout: SlideLayout,
) -> usize {
    match b {
        Block::Heading { level, text } => {
            let size = match level {
                1 => {
                    if layout == SlideLayout::Cover {
                        44
                    } else {
                        36
                    }
                }
                2 => 30,
                _ => 22,
            };
            let color = if *level == 3 { p.muted } else { p.text };
            out.push_str(&format!(
                "<text x=\"{x}\" y=\"{y}\" fill=\"{color}\" font-family=\"{sans}\" font-size=\"{size}\" font-weight=\"800\">{t}</text>\n",
                sans = p.font_sans,
                t = escape_html(&truncate(&strip_inline_md(text), 64)),
            ));
            y + size + 16
        }
        Block::Paragraph(text) => {
            let clean = strip_inline_md(text);
            for line in wrap_text(&clean, (w / 10).max(28)).into_iter().take(4) {
                if y >= max_y {
                    break;
                }
                out.push_str(&format!(
                    "<text x=\"{x}\" y=\"{y}\" fill=\"{text_c}\" font-family=\"{sans}\" font-size=\"20\">{l}</text>\n",
                    text_c = p.text,
                    sans = p.font_sans,
                    l = escape_html(&line),
                ));
                y += 30;
            }
            y + 8
        }
        Block::List { ordered, items } => {
            for (idx, item) in items.iter().enumerate() {
                if y >= max_y {
                    break;
                }
                let prefix = if *ordered {
                    format!("{}.", idx + 1)
                } else {
                    "•".to_string()
                };
                out.push_str(&format!(
                    "<text x=\"{x}\" y=\"{y}\" fill=\"{accent}\" font-family=\"{sans}\" font-size=\"20\" font-weight=\"700\">{prefix}</text>\n\
                     <text x=\"{tx}\" y=\"{y}\" fill=\"{text_c}\" font-family=\"{sans}\" font-size=\"20\">{t}</text>\n",
                    accent = p.accent,
                    sans = p.font_sans,
                    tx = x + 22,
                    text_c = p.text,
                    t = escape_html(&truncate(&strip_inline_md(item), (w / 10).max(28))),
                ));
                y += 32;
            }
            y + 8
        }
        Block::Code { lang, code } => {
            let lines: Vec<&str> = code.lines().take(6).collect();
            let box_h = 34 + lines.len() * 22;
            if y + box_h > max_y {
                return max_y;
            }
            out.push_str(&format!(
                "<rect x=\"{x}\" y=\"{ry}\" width=\"{w}\" height=\"{box_h}\" rx=\"10\" fill=\"{code_bg}\" stroke=\"{border}\"/>\n",
                ry = y - 16,
                code_bg = p.code_bg,
                border = p.border,
            ));
            if !lang.is_empty() {
                out.push_str(&format!(
                    "<text x=\"{lx}\" y=\"{ly}\" fill=\"{accent}\" font-family=\"{mono}\" font-size=\"11\" font-weight=\"700\">{lang}</text>\n",
                    lx = x + 16,
                    ly = y + 2,
                    accent = p.accent,
                    mono = p.font_mono,
                    lang = escape_html(&lang.to_ascii_uppercase()),
                ));
            }
            let mut cy = y + 22;
            for line in lines {
                out.push_str(&format!(
                    "<text x=\"{lx}\" y=\"{cy}\" fill=\"{code_text}\" font-family=\"{mono}\" font-size=\"15\">{l}</text>\n",
                    lx = x + 16,
                    code_text = p.code_text,
                    mono = p.font_mono,
                    l = escape_html(&truncate(line, (w / 9).max(32))),
                ));
                cy += 22;
            }
            y + box_h + 12
        }
        Block::Chart { bars } => {
            let max_val = bars
                .iter()
                .map(|b| b.value)
                .fold(0.0_f64, f64::max)
                .max(1e-6);
            let box_h = 24 + bars.len() * 40;
            out.push_str(&format!(
                "<rect x=\"{x}\" y=\"{ry}\" width=\"{w}\" height=\"{box_h}\" rx=\"10\" fill=\"{alt}\" stroke=\"{border}\"/>\n",
                ry = y - 14,
                alt = p.surface_alt,
                border = p.border,
            ));
            let bar_area_w = (w.saturating_sub(280)) as f64;
            for (idx, bar) in bars.iter().take(5).enumerate() {
                let by = y + idx * 40;
                let bw = ((bar.value / max_val) * bar_area_w).round().max(12.0) as usize;
                out.push_str(&format!(
                    "<text x=\"{lx}\" y=\"{ty}\" fill=\"{text_c}\" font-family=\"{sans}\" font-size=\"15\" font-weight=\"600\">{lbl}</text>\n\
                     <rect x=\"{bx}\" y=\"{by}\" width=\"{bw}\" height=\"22\" rx=\"5\" fill=\"{accent}\"/>\n\
                     <text x=\"{vx}\" y=\"{ty}\" fill=\"{muted}\" font-family=\"{mono}\" font-size=\"14\">{val} {unit}</text>\n",
                    lx = x + 16,
                    ty = by + 16,
                    bx = x + 210,
                    vx = x + 220 + bw,
                    text_c = p.text,
                    sans = p.font_sans,
                    accent = p.accent,
                    muted = p.muted,
                    mono = p.font_mono,
                    lbl = escape_html(&truncate(&bar.label, 22)),
                    val = bar.value,
                    unit = escape_html(&bar.unit),
                ));
            }
            y + box_h + 14
        }
        Block::Table { headers, rows } => {
            let row_cnt = 1 + rows.len().min(4);
            let box_h = row_cnt * 34;
            out.push_str(&format!(
                "<rect x=\"{x}\" y=\"{ry}\" width=\"{w}\" height=\"{box_h}\" rx=\"8\" fill=\"{alt}\" stroke=\"{border}\"/>\n\
                 <text x=\"{lx}\" y=\"{y}\" fill=\"{accent}\" font-family=\"{mono}\" font-size=\"14\" font-weight=\"700\">{hdr}</text>\n",
                ry = y - 20,
                alt = p.surface_alt,
                border = p.border,
                lx = x + 16,
                accent = p.accent,
                mono = p.font_mono,
                hdr = escape_html(&truncate(&headers.join("  |  "), 72)),
            ));
            let mut ry = y + 32;
            for r in rows.iter().take(4) {
                out.push_str(&format!(
                    "<text x=\"{lx}\" y=\"{ry}\" fill=\"{text_c}\" font-family=\"{mono}\" font-size=\"14\">{row}</text>\n",
                    lx = x + 16,
                    text_c = p.text,
                    mono = p.font_mono,
                    row = escape_html(&truncate(&r.join("  |  "), 72)),
                ));
                ry += 32;
            }
            y + box_h + 10
        }
        Block::Quote { lines, .. } => {
            let text = lines.join(" ");
            out.push_str(&format!(
                "<rect x=\"{x}\" y=\"{ry}\" width=\"4\" height=\"36\" fill=\"{accent}\"/>\n\
                 <text x=\"{tx}\" y=\"{y}\" fill=\"{muted}\" font-family=\"{sans}\" font-size=\"20\" font-style=\"italic\">{q}</text>\n",
                ry = y - 22,
                tx = x + 18,
                accent = p.accent,
                muted = p.muted,
                sans = p.font_sans,
                q = escape_html(&truncate(&strip_inline_md(&text), 68)),
            ));
            y + 44
        }
    }
}

fn truncate(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = chars[..max_chars.saturating_sub(1)].iter().collect();
        out.push('…');
        out
    }
}

fn wrap_text(s: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > max_chars {
            lines.push(cur.clone());
            cur.clear();
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}
