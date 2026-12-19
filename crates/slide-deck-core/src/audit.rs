use crate::json::escape_json_str;
use crate::parser::Deck;

#[derive(Debug, Clone)]
pub struct AuditFinding {
    pub check_id: &'static str,
    pub title: &'static str,
    pub passed: bool,
    pub points: u32,
    pub max_points: u32,
    pub detail: String,
    pub fix_hint: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DeckAuditReport {
    pub score: u32,
    pub max_score: u32,
    pub slide_count: usize,
    pub avg_words_per_slide: usize,
    pub max_words_slide: (usize, usize),
    pub notes_coverage_pct: usize,
    pub visual_coverage_pct: usize,
    pub emoji_count: usize,
    pub broken_links: Vec<(usize, String)>,
    pub findings: Vec<AuditFinding>,
    pub summary: String,
}

impl DeckAuditReport {
    pub fn to_json(&self) -> String {
        let findings_json: Vec<String> = self
            .findings
            .iter()
            .map(|f| {
                let fix = match &f.fix_hint {
                    Some(s) => escape_json_str(s),
                    None => "null".to_string(),
                };
                format!(
                    "{{\"check_id\":{},\"title\":{},\"passed\":{},\"points\":{},\"max_points\":{},\"detail\":{},\"fix_hint\":{}}}",
                    escape_json_str(f.check_id),
                    escape_json_str(f.title),
                    f.passed,
                    f.points,
                    f.max_points,
                    escape_json_str(&f.detail),
                    fix
                )
            })
            .collect();

        let broken_json: Vec<String> = self
            .broken_links
            .iter()
            .map(|(line, path)| format!("{{\"line\":{},\"path\":{}}}", line, escape_json_str(path)))
            .collect();

        format!(
            "{{\"score\":{},\"max_score\":{},\"slide_count\":{},\"avg_words_per_slide\":{},\"max_words\":{},\"max_words_slide_index\":{},\"notes_coverage_pct\":{},\"visual_coverage_pct\":{},\"emoji_count\":{},\"broken_links\":[{}],\"summary\":{},\"findings\":[{}]}}",
            self.score,
            self.max_score,
            self.slide_count,
            self.avg_words_per_slide,
            self.max_words_slide.1,
            self.max_words_slide.0,
            self.notes_coverage_pct,
            self.visual_coverage_pct,
            self.emoji_count,
            broken_json.join(","),
            escape_json_str(&self.summary),
            findings_json.join(",")
        )
    }
}

pub fn audit_deck(deck: &Deck, repo_files: &[String]) -> DeckAuditReport {
    let slide_count = deck.slides.len();
    let total_words: usize = deck.slides.iter().map(|s| s.word_count).sum();
    let avg_words = total_words.checked_div(slide_count).unwrap_or(0);
    let max_words_slide = deck
        .slides
        .iter()
        .map(|s| (s.index, s.word_count))
        .max_by_key(|x| x.1)
        .unwrap_or((1, 0));

    let notes_slides = deck
        .slides
        .iter()
        .filter(|s| !s.notes.trim().is_empty())
        .count();
    let notes_coverage_pct = (notes_slides * 100).checked_div(slide_count).unwrap_or(0);

    let body_slides: Vec<_> = deck.slides.iter().skip(1).collect();
    let visual_body_count = body_slides.iter().filter(|s| s.has_visual).count();
    let visual_coverage_pct = if !body_slides.is_empty() {
        (visual_body_count * 100) / body_slides.len()
    } else if deck.slides.first().map(|s| s.has_visual).unwrap_or(false) {
        100
    } else {
        0
    };

    let emoji_count = count_emojis(&deck.raw_markdown);
    let emoji_bullet_lines = count_emoji_bullets(&deck.raw_markdown);

    let mut broken_links = Vec::new();
    if !repo_files.is_empty() {
        for s in &deck.slides {
            for (line, target) in &s.local_links {
                let normalized = target.trim_start_matches("./");
                let found = repo_files
                    .iter()
                    .any(|f| f == normalized || f.ends_with(&format!("/{normalized}")));
                if !found {
                    broken_links.push((*line, target.clone()));
                }
            }
        }
    }

    let mut findings = Vec::new();

    // 1. slide_count (15)
    let count_ok = (3..=30).contains(&slide_count);
    findings.push(AuditFinding {
        check_id: "slide_count",
        title: "Balanced Slide Count (3-30)",
        passed: count_ok,
        points: if count_ok { 15 } else { 0 },
        max_points: 15,
        detail: format!("{slide_count} slides detected"),
        fix_hint: if count_ok {
            None
        } else {
            Some("Split content with `---` into 3-30 focused slides.".to_string())
        },
    });

    // 2. concise_slides (15)
    let concise_ok = avg_words <= 95 && max_words_slide.1 <= 160;
    findings.push(AuditFinding {
        check_id: "concise_slides",
        title: "Anti-Wall-of-Text Density",
        passed: concise_ok,
        points: if concise_ok { 15 } else { 0 },
        max_points: 15,
        detail: format!(
            "avg {avg_words} words/slide; densest is slide #{} ({} words)",
            max_words_slide.0, max_words_slide.1
        ),
        fix_hint: if concise_ok {
            None
        } else {
            Some("Keep slides under 95 avg words and 160 max words; move prose into `???` speaker notes.".to_string())
        },
    });

    // 3. bullet_discipline (10)
    let worst_bullets = deck
        .slides
        .iter()
        .map(|s| (s.index, s.list_item_count))
        .max_by_key(|x| x.1)
        .unwrap_or((1, 0));
    let bullets_ok = worst_bullets.1 <= 7;
    findings.push(AuditFinding {
        check_id: "bullet_discipline",
        title: "Bullet Cap (<= 7 items/slide)",
        passed: bullets_ok,
        points: if bullets_ok { 10 } else { 0 },
        max_points: 10,
        detail: format!(
            "max {} list items on slide #{}",
            worst_bullets.1, worst_bullets.0
        ),
        fix_hint: if bullets_ok {
            None
        } else {
            Some("Split long lists across two slides or use `|||` two-column split.".to_string())
        },
    });

    // 4. visual_diversity (15)
    let visual_ok = visual_coverage_pct >= 30;
    findings.push(AuditFinding {
        check_id: "visual_diversity",
        title: "Visual & Layout Diversity (>= 30%)",
        passed: visual_ok,
        points: if visual_ok { 15 } else { 0 },
        max_points: 15,
        detail: format!(
            "{visual_coverage_pct}% of body slides include code, charts, tables, quotes, or split layouts"
        ),
        fix_hint: if visual_ok {
            None
        } else {
            Some("Add a ```chart block, table, code snippet, or `|||` split layout to break bullet monotony.".to_string())
        },
    });

    // 5. title_coverage (10)
    let untitled: Vec<usize> = deck
        .slides
        .iter()
        .filter(|s| s.title.trim().is_empty() && s.layout != crate::parser::SlideLayout::Quote)
        .map(|s| s.index)
        .collect();
    let titles_ok = untitled.is_empty();
    findings.push(AuditFinding {
        check_id: "title_coverage",
        title: "Every Slide Has a Heading",
        passed: titles_ok,
        points: if titles_ok { 10 } else { 0 },
        max_points: 10,
        detail: if titles_ok {
            format!("all {slide_count} slides have headings")
        } else {
            format!("slides missing heading: {:?}", untitled)
        },
        fix_hint: if titles_ok {
            None
        } else {
            Some("Start every slide with `# Title` or `## Section`.".to_string())
        },
    });

    // 6. speaker_notes (10)
    let notes_ok = notes_coverage_pct >= 40;
    findings.push(AuditFinding {
        check_id: "speaker_notes",
        title: "Speaker Notes Coverage (>= 40%)",
        passed: notes_ok,
        points: if notes_ok { 10 } else { 0 },
        max_points: 10,
        detail: format!(
            "{notes_slides}/{slide_count} slides ({notes_coverage_pct}%) have speaker notes"
        ),
        fix_hint: if notes_ok {
            None
        } else {
            Some("Add presenter talking points after `???` so slides stay concise.".to_string())
        },
    });

    // 7. emoji_discipline (10)
    let emoji_ok = emoji_count <= 3 && emoji_bullet_lines == 0;
    findings.push(AuditFinding {
        check_id: "emoji_discipline",
        title: "Zero Emoji-Slop Discipline",
        passed: emoji_ok,
        points: if emoji_ok { 10 } else { 0 },
        max_points: 10,
        detail: format!("{emoji_count} emojis total, {emoji_bullet_lines} emoji-prefixed bullets"),
        fix_hint: if emoji_ok {
            None
        } else {
            Some("Keep total emojis <= 3 and avoid emoji bullet prefixes.".to_string())
        },
    });

    // 8. no_broken_local_links (15)
    let links_ok = broken_links.is_empty();
    findings.push(AuditFinding {
        check_id: "no_broken_local_links",
        title: "Valid Local Asset Links",
        passed: links_ok,
        points: if links_ok { 15 } else { 0 },
        max_points: 15,
        detail: if links_ok {
            if repo_files.is_empty() {
                "no broken local paths detected (stdin/single-file mode)".to_string()
            } else {
                "all local markdown image/doc paths exist".to_string()
            }
        } else {
            format!("{} broken local link(s) detected", broken_links.len())
        },
        fix_hint: if links_ok {
            None
        } else {
            Some("Fix or remove missing relative image/file references.".to_string())
        },
    });

    let score: u32 = findings.iter().map(|f| f.points).sum();
    let max_score: u32 = findings.iter().map(|f| f.max_points).sum();
    let passed_count = findings.iter().filter(|f| f.passed).count();
    let summary = format!(
        "Deck audit score: {score}/{max_score} ({passed_count}/{} checks passed across {slide_count} slides)",
        findings.len()
    );

    DeckAuditReport {
        score,
        max_score,
        slide_count,
        avg_words_per_slide: avg_words,
        max_words_slide,
        notes_coverage_pct,
        visual_coverage_pct,
        emoji_count,
        broken_links,
        findings,
        summary,
    }
}

fn is_emoji_char(c: char) -> bool {
    let cp = c as u32;
    (0x1F300..=0x1FAFF).contains(&cp) || (0x2600..=0x27BF).contains(&cp)
}

fn count_emojis(s: &str) -> usize {
    s.chars().filter(|&c| is_emoji_char(c)).count()
}

fn count_emoji_bullets(s: &str) -> usize {
    let mut count = 0;
    for line in s.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            if let Some(first) = rest.trim_start().chars().next() {
                if is_emoji_char(first) {
                    count += 1;
                }
            }
        }
    }
    count
}
