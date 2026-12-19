#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlideLayout {
    Default,
    Cover,
    Section,
    Split,
    Metrics,
    Quote,
}

impl SlideLayout {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "cover" | "title" => SlideLayout::Cover,
            "section" | "divider" => SlideLayout::Section,
            "split" | "two-col" | "columns" => SlideLayout::Split,
            "metrics" | "kpi" | "cards" => SlideLayout::Metrics,
            "quote" => SlideLayout::Quote,
            _ => SlideLayout::Default,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            SlideLayout::Default => "default",
            SlideLayout::Cover => "cover",
            SlideLayout::Section => "section",
            SlideLayout::Split => "split",
            SlideLayout::Metrics => "metrics",
            SlideLayout::Quote => "quote",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChartBar {
    pub label: String,
    pub value: f64,
    pub unit: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading {
        level: u8,
        text: String,
    },
    Paragraph(String),
    List {
        ordered: bool,
        items: Vec<String>,
    },
    Code {
        lang: String,
        code: String,
    },
    Chart {
        bars: Vec<ChartBar>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Quote {
        callout: Option<String>,
        lines: Vec<String>,
    },
}

#[derive(Debug, Clone)]
pub struct Slide {
    pub index: usize,
    pub layout: SlideLayout,
    pub title: String,
    pub columns: Vec<Vec<Block>>,
    pub notes: String,
    pub raw_markdown: String,
    pub word_count: usize,
    pub list_item_count: usize,
    pub has_visual: bool,
    pub local_links: Vec<(usize, String)>,
}

#[derive(Debug, Clone)]
pub struct DeckMeta {
    pub title: String,
    pub subtitle: String,
    pub author: String,
    pub theme: Option<String>,
    pub footer: String,
}

#[derive(Debug, Clone)]
pub struct Deck {
    pub meta: DeckMeta,
    pub slides: Vec<Slide>,
    pub raw_markdown: String,
}

pub fn parse_deck(markdown: &str, title_override: Option<&str>) -> Deck {
    let normalized = markdown.replace("\r\n", "\n");
    let (meta_raw, body_start_line, body) = extract_frontmatter(&normalized);
    let mut meta = parse_frontmatter(meta_raw);

    let raw_slides = split_slides(body, body_start_line);
    let mut slides = Vec::new();
    for (idx, (start_line, chunk)) in raw_slides.into_iter().enumerate() {
        let slide = parse_single_slide(idx + 1, start_line, &chunk);
        if !slide.raw_markdown.trim().is_empty() || !slide.columns.is_empty() {
            slides.push(slide);
        }
    }

    if slides.is_empty() {
        slides.push(parse_single_slide(
            1,
            1,
            "# Empty Deck\n\nAdd slides separated by `---`.",
        ));
    }

    if let Some(ov) = title_override {
        if !ov.trim().is_empty() {
            meta.title = ov.trim().to_string();
        }
    } else if meta.title.is_empty() {
        meta.title = slides
            .first()
            .map(|s| s.title.clone())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| "Presentation Deck".to_string());
    }

    if meta.footer.is_empty() {
        meta.footer = meta.title.clone();
    }

    Deck {
        meta,
        slides,
        raw_markdown: normalized,
    }
}

fn extract_frontmatter(input: &str) -> (&str, usize, &str) {
    let trimmed = input.trim_start_matches('\u{feff}');
    if !trimmed.starts_with("---\n") {
        return ("", 1, trimmed);
    }
    let rest = &trimmed[4..];
    if let Some(end_pos) = rest.find("\n---\n") {
        let fm = &rest[..end_pos];
        let body = &rest[end_pos + 5..];
        let line_offset = fm.lines().count() + 3;
        return (fm, line_offset, body);
    }
    if let Some(fm) = rest.strip_suffix("\n---") {
        return (fm, fm.lines().count() + 3, "");
    }
    ("", 1, trimmed)
}

fn parse_frontmatter(fm: &str) -> DeckMeta {
    let mut meta = DeckMeta {
        title: String::new(),
        subtitle: String::new(),
        author: String::new(),
        theme: None,
        footer: String::new(),
    };
    for line in fm.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = t.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .trim()
                .to_string();
            match key.as_str() {
                "title" => meta.title = val,
                "subtitle" => meta.subtitle = val,
                "author" => meta.author = val,
                "theme" if !val.is_empty() => meta.theme = Some(val.to_ascii_lowercase()),
                "footer" => meta.footer = val,
                _ => {}
            }
        }
    }
    meta
}

fn split_slides(body: &str, start_line: usize) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    let mut cur_start = start_line;
    let mut in_fence = false;
    let mut fence_char = '`';

    for (offset, line) in body.lines().enumerate() {
        let line_no = start_line + offset;
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let ch = trimmed.chars().next().unwrap_or('`');
            if !in_fence {
                in_fence = true;
                fence_char = ch;
            } else if ch == fence_char {
                in_fence = false;
            }
            cur.push(line);
            continue;
        }

        if !in_fence && trimmed == "---" {
            out.push((cur_start, cur.join("\n")));
            cur.clear();
            cur_start = line_no + 1;
        } else {
            cur.push(line);
        }
    }
    if !cur.is_empty() || out.is_empty() {
        out.push((cur_start, cur.join("\n")));
    }
    out
}

fn parse_single_slide(index: usize, start_line: usize, raw: &str) -> Slide {
    let mut layout_override: Option<SlideLayout> = None;
    let mut inline_notes = Vec::new();
    let mut main_lines = Vec::new();
    let mut speaker_lines = Vec::new();
    let mut in_notes = false;
    let mut in_fence = false;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
        }

        if !in_fence && !in_notes && trimmed == "???" {
            in_notes = true;
            continue;
        }

        if in_notes {
            speaker_lines.push(line);
            continue;
        }

        if !in_fence && trimmed.starts_with("<!--") && trimmed.ends_with("-->") {
            let inner = trimmed
                .trim_start_matches("<!--")
                .trim_end_matches("-->")
                .trim();
            if let Some(rest) = strip_prefix_ci(inner, "layout:") {
                layout_override = Some(SlideLayout::parse(rest));
                continue;
            }
            if let Some(rest) = strip_prefix_ci(inner, "note:") {
                inline_notes.push(rest.trim().to_string());
                continue;
            }
        }

        main_lines.push(line);
    }

    let main_body = main_lines.join("\n");
    let col_chunks = split_columns(&main_body);
    let has_split = col_chunks.len() > 1;

    let mut columns = Vec::with_capacity(col_chunks.len());
    for chunk in col_chunks {
        columns.push(parse_blocks(&chunk));
    }

    let mut title = String::new();
    let mut word_count = 0usize;
    let mut list_item_count = 0usize;
    let mut has_visual = has_split;
    let mut only_quote = true;
    let mut block_count = 0usize;

    for col in &columns {
        for b in col {
            block_count += 1;
            match b {
                Block::Heading { text, .. } => {
                    if title.is_empty() {
                        title = strip_inline_md(text);
                    }
                    word_count += count_words(text);
                    only_quote = false;
                }
                Block::Paragraph(p) => {
                    word_count += count_words(p);
                    if p.contains("![") {
                        has_visual = true;
                    }
                    only_quote = false;
                }
                Block::List { items, .. } => {
                    list_item_count += items.len();
                    for item in items {
                        word_count += count_words(item);
                    }
                    only_quote = false;
                }
                Block::Code { code, .. } => {
                    word_count += count_words(code).min(25);
                    has_visual = true;
                    only_quote = false;
                }
                Block::Chart { .. } | Block::Table { .. } => {
                    has_visual = true;
                    only_quote = false;
                }
                Block::Quote { lines, .. } => {
                    has_visual = true;
                    for l in lines {
                        word_count += count_words(l);
                    }
                }
            }
        }
    }

    let layout = if let Some(ov) = layout_override {
        ov
    } else if has_split {
        SlideLayout::Split
    } else if index == 1 && block_count <= 4 {
        SlideLayout::Cover
    } else if only_quote && block_count > 0 {
        SlideLayout::Quote
    } else {
        SlideLayout::Default
    };

    if !inline_notes.is_empty() && speaker_lines.is_empty() {
        speaker_lines = inline_notes.iter().map(|s| s.as_str()).collect();
    }
    let notes = if !inline_notes.is_empty() && !speaker_lines.is_empty() {
        let joined = speaker_lines.join("\n").trim().to_string();
        if joined.is_empty() {
            inline_notes.join("\n")
        } else {
            joined
        }
    } else {
        speaker_lines.join("\n").trim().to_string()
    };

    let local_links = extract_local_links(&main_body, start_line);

    Slide {
        index,
        layout,
        title,
        columns,
        notes,
        raw_markdown: raw.to_string(),
        word_count,
        list_item_count,
        has_visual,
        local_links,
    }
}

fn split_columns(body: &str) -> Vec<String> {
    let mut cols = Vec::new();
    let mut cur = Vec::new();
    let mut in_fence = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
        }
        if !in_fence && trimmed == "|||" {
            cols.push(cur.join("\n"));
            cur.clear();
        } else {
            cur.push(line);
        }
    }
    cols.push(cur.join("\n"));
    cols
}

pub fn parse_blocks(input: &str) -> Vec<Block> {
    let lines: Vec<&str> = input.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // Fenced code or chart block
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let fence = if trimmed.starts_with("```") {
                "```"
            } else {
                "~~~"
            };
            let lang = trimmed[3..].trim().to_ascii_lowercase();
            i += 1;
            let mut body_lines = Vec::new();
            while i < lines.len() && !lines[i].trim().starts_with(fence) {
                body_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            let code_body = body_lines.join("\n");
            if lang == "chart" {
                let bars = parse_chart_bars(&code_body);
                if !bars.is_empty() {
                    blocks.push(Block::Chart { bars });
                } else {
                    blocks.push(Block::Code {
                        lang,
                        code: code_body,
                    });
                }
            } else {
                blocks.push(Block::Code {
                    lang,
                    code: code_body,
                });
            }
            continue;
        }

        // Headings
        if let Some(rest) = trimmed.strip_prefix("### ") {
            blocks.push(Block::Heading {
                level: 3,
                text: rest.trim().to_string(),
            });
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            blocks.push(Block::Heading {
                level: 2,
                text: rest.trim().to_string(),
            });
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("# ") {
            blocks.push(Block::Heading {
                level: 1,
                text: rest.trim().to_string(),
            });
            i += 1;
            continue;
        }

        // Markdown table
        if trimmed.starts_with('|')
            && i + 1 < lines.len()
            && is_table_separator(lines[i + 1].trim())
        {
            let headers = split_table_row(trimmed);
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() && lines[i].trim().starts_with('|') {
                rows.push(split_table_row(lines[i].trim()));
                i += 1;
            }
            blocks.push(Block::Table { headers, rows });
            continue;
        }

        // Blockquote / Callout
        if trimmed.starts_with('>') {
            let mut q_lines = Vec::new();
            let mut callout = None;
            while i < lines.len() && lines[i].trim().starts_with('>') {
                let content = lines[i].trim().trim_start_matches('>').trim();
                if q_lines.is_empty() && callout.is_none() {
                    if let Some(c) = parse_callout_tag(content) {
                        callout = Some(c);
                        i += 1;
                        continue;
                    }
                }
                if !content.is_empty() {
                    q_lines.push(content.to_string());
                }
                i += 1;
            }
            blocks.push(Block::Quote {
                callout,
                lines: q_lines,
            });
            continue;
        }

        // Unordered list
        if is_unordered_item(trimmed) {
            let mut items = Vec::new();
            while i < lines.len() && is_unordered_item(lines[i].trim()) {
                items.push(lines[i].trim()[2..].trim().to_string());
                i += 1;
            }
            blocks.push(Block::List {
                ordered: false,
                items,
            });
            continue;
        }

        // Ordered list
        if let Some(first_item) = strip_ordered_prefix(trimmed) {
            let mut items = vec![first_item.to_string()];
            i += 1;
            while i < lines.len() {
                if let Some(next_item) = strip_ordered_prefix(lines[i].trim()) {
                    items.push(next_item.to_string());
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(Block::List {
                ordered: true,
                items,
            });
            continue;
        }

        // Paragraph
        let mut p_lines = vec![trimmed];
        i += 1;
        while i < lines.len() {
            let next = lines[i].trim();
            if next.is_empty()
                || next.starts_with('#')
                || next.starts_with("```")
                || next.starts_with("~~~")
                || next.starts_with('>')
                || next.starts_with('|')
                || is_unordered_item(next)
                || strip_ordered_prefix(next).is_some()
            {
                break;
            }
            p_lines.push(next);
            i += 1;
        }
        blocks.push(Block::Paragraph(p_lines.join(" ")));
    }

    blocks
}

fn parse_chart_bars(body: &str) -> Vec<ChartBar> {
    let mut bars = Vec::new();
    for line in body.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if let Some((label, rest)) = t.split_once(':') {
            let clean_label = label.trim().to_string();
            let rest = rest.trim();
            let mut num_end = 0;
            for (idx, ch) in rest.char_indices() {
                if ch.is_ascii_digit() || ch == '.' || (idx == 0 && ch == '-') {
                    num_end = idx + ch.len_utf8();
                } else {
                    break;
                }
            }
            if num_end > 0 {
                if let Ok(val) = rest[..num_end].parse::<f64>() {
                    if val.is_finite() && val >= 0.0 {
                        let unit = rest[num_end..].trim().to_string();
                        bars.push(ChartBar {
                            label: clean_label,
                            value: val,
                            unit,
                        });
                    }
                }
            }
        }
    }
    bars
}

fn is_unordered_item(t: &str) -> bool {
    t.starts_with("- ") || t.starts_with("* ")
}

fn strip_ordered_prefix(t: &str) -> Option<&str> {
    let dot = t.find(". ")?;
    if dot == 0 || dot > 3 {
        return None;
    }
    if t[..dot].chars().all(|c| c.is_ascii_digit()) {
        Some(t[dot + 2..].trim())
    } else {
        None
    }
}

fn is_table_separator(t: &str) -> bool {
    t.starts_with('|') && t.contains("---") && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

fn split_table_row(t: &str) -> Vec<String> {
    let inner = t.trim().trim_start_matches('|').trim_end_matches('|');
    inner.split('|').map(|c| c.trim().to_string()).collect()
}

fn parse_callout_tag(s: &str) -> Option<String> {
    for tag in [
        "[!NOTE]",
        "[!TIP]",
        "[!IMPORTANT]",
        "[!WARNING]",
        "[!CAUTION]",
    ] {
        if s.eq_ignore_ascii_case(tag) {
            return Some(
                tag.trim_start_matches("[!")
                    .trim_end_matches(']')
                    .to_string(),
            );
        }
    }
    None
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    if s.len() >= prefix.len() && s[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&s[prefix.len()..])
    } else {
        None
    }
}

pub fn strip_inline_md(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '`' || chars[i] == '*' {
            i += 1;
            continue;
        }
        if chars[i] == '[' {
            if let Some(close) = chars[i + 1..].iter().position(|&c| c == ']') {
                let end_bracket = i + 1 + close;
                if end_bracket + 1 < chars.len() && chars[end_bracket + 1] == '(' {
                    if let Some(close_paren) =
                        chars[end_bracket + 2..].iter().position(|&c| c == ')')
                    {
                        for &ch in &chars[i + 1..end_bracket] {
                            out.push(ch);
                        }
                        i = end_bracket + 2 + close_paren + 1;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn count_words(s: &str) -> usize {
    strip_inline_md(s).split_whitespace().count()
}

fn extract_local_links(text: &str, start_line: usize) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut in_fence = false;
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let bytes = line.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b']' && i + 1 < bytes.len() && bytes[i + 1] == b'(' {
                if let Some(rel_end) = line[i + 2..].find(')') {
                    let target = line[i + 2..i + 2 + rel_end].trim();
                    let target_path = target.split_whitespace().next().unwrap_or("");
                    if !target_path.is_empty()
                        && !target_path.starts_with("http://")
                        && !target_path.starts_with("https://")
                        && !target_path.starts_with('#')
                        && !target_path.starts_with("mailto:")
                        && !target_path.starts_with("data:")
                    {
                        let clean = target_path.split('#').next().unwrap_or(target_path);
                        if !clean.is_empty() {
                            out.push((start_line + idx, clean.to_string()));
                        }
                    }
                    i = i + 2 + rel_end + 1;
                    continue;
                }
            }
            i += 1;
        }
    }
    out
}

pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

pub fn is_safe_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    !(lower.starts_with("javascript:")
        || lower.starts_with("vbscript:")
        || lower.starts_with("data:text/html"))
}
