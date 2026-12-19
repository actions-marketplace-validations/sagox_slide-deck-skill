mod mcp;

use std::fs;
use std::io::{self, IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process;

use slide_deck_core::json::escape_json_str;
use slide_deck_core::{
    audit_deck, get_starter_template, parse_deck, render_deck_html, render_grid_svg,
    render_hero_svg, render_picture_snippet, render_slide_svg, themes_json, DeckAuditReport,
    ThemeId, ALL_THEMES,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModeArg {
    Dark,
    Light,
    Both,
}

impl ModeArg {
    fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "dark" => Ok(ModeArg::Dark),
            "light" => Ok(ModeArg::Light),
            "both" => Ok(ModeArg::Both),
            other => Err(format!("unknown mode '{other}' (expected dark|light|both)")),
        }
    }
}

fn print_help() {
    println!(
        "slide-deck-skill {} — Zero-dependency Markdown slide deck builder, 12-theme HTML/PDF/SVG generator & auditor\n\n\
         USAGE:\n  \
           slide-deck-skill build [FILE|-] [--theme NAME] [--title STR] [--out deck.html] [--format html|json]\n  \
           slide-deck-skill audit [FILE|-] [--format text|json] [--min-score N] [--strict]\n  \
           slide-deck-skill preview [FILE|-] [--theme NAME] [--slide N] [--mode dark|light|both] [--out PATH] [--picture]\n  \
           slide-deck-skill hero [--theme NAME] [--mode dark|light|both] [--out PATH] [--picture]\n  \
           slide-deck-skill init [TITLE] [--template tech-talk|pitch|architecture|demo] [--theme NAME] [--out deck.md]\n  \
           slide-deck-skill themes [--format text|json]\n  \
           slide-deck-skill mcp\n  \
           slide-deck-skill completion <bash|zsh|fish>\n\n\
         EXIT CODES:\n  \
           0  Success / audit threshold met\n  \
           1  Invalid arguments or I/O error\n  \
           2  Audit score below --min-score / --strict gate",
        env!("CARGO_PKG_VERSION")
    );
}

fn parse_format(s: &str) -> Result<OutputFormat, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "text" | "txt" => Ok(OutputFormat::Text),
        "json" => Ok(OutputFormat::Json),
        other => Err(format!("unsupported format '{other}' (expected text|json)")),
    }
}

fn read_input_source(arg: Option<&str>) -> Result<(String, Option<PathBuf>), String> {
    match arg {
        Some("-") => {
            let mut buf = String::new();
            io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| format!("failed reading stdin: {e}"))?;
            Ok((buf, None))
        }
        Some(path_str) => {
            let p = PathBuf::from(path_str);
            let content = fs::read_to_string(&p)
                .map_err(|e| format!("failed reading '{}': {e}", p.display()))?;
            let root = p.parent().map(|d| {
                if d.as_os_str().is_empty() {
                    PathBuf::from(".")
                } else {
                    d.to_path_buf()
                }
            });
            Ok((content, root))
        }
        None => {
            if !io::stdin().is_terminal() {
                let mut buf = String::new();
                io::stdin()
                    .read_to_string(&mut buf)
                    .map_err(|e| format!("failed reading stdin: {e}"))?;
                return Ok((buf, None));
            }
            for candidate in ["deck.md", "slides.md", "SLIDES.md"] {
                let p = PathBuf::from(candidate);
                if p.is_file() {
                    let content = fs::read_to_string(&p)
                        .map_err(|e| format!("failed reading '{}': {e}", p.display()))?;
                    return Ok((content, Some(PathBuf::from("."))));
                }
            }
            Err(
                "no input file given and no deck.md/slides.md found in current directory"
                    .to_string(),
            )
        }
    }
}

fn collect_repo_files(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    collect_recursive(root, root, &mut out, 0);
    out.sort();
    out
}

fn collect_recursive(base: &Path, dir: &Path, out: &mut Vec<String>, depth: usize) {
    if depth > 5 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if matches!(
            name_str.as_ref(),
            ".git" | "target" | "node_modules" | "_site"
        ) {
            continue;
        }
        if path.is_dir() {
            collect_recursive(base, &path, out, depth + 1);
        } else if path.is_file() {
            if let Ok(rel) = path.strip_prefix(base) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}

fn write_text_file(path: &Path, contents: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed creating directory '{}': {e}", parent.display()))?;
        }
    }
    fs::write(path, contents).map_err(|e| format!("failed writing '{}': {e}", path.display()))
}

fn derived_dark_light_paths(base: &Path) -> (PathBuf, PathBuf) {
    let parent = base.parent().unwrap_or_else(|| Path::new(""));
    let stem = base
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("preview")
        .trim_end_matches("-dark")
        .trim_end_matches("-light");
    let ext = base.extension().and_then(|s| s.to_str()).unwrap_or("svg");
    (
        parent.join(format!("{stem}-dark.{ext}")),
        parent.join(format!("{stem}-light.{ext}")),
    )
}

fn cmd_build(args: &[String]) -> i32 {
    let mut input_arg: Option<String> = None;
    let mut theme_arg: Option<String> = None;
    let mut title_arg: Option<String> = None;
    let mut out_arg: Option<PathBuf> = None;
    let mut as_json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--theme" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --theme requires a value");
                    return 1;
                };
                theme_arg = Some(v.clone());
            }
            "--title" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --title requires a value");
                    return 1;
                };
                title_arg = Some(v.clone());
            }
            "--out" | "-o" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --out requires a path");
                    return 1;
                };
                out_arg = Some(PathBuf::from(v));
            }
            "--format" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --format requires html|json");
                    return 1;
                };
                match v.trim().to_ascii_lowercase().as_str() {
                    "html" => as_json = false,
                    "json" => as_json = true,
                    other => {
                        eprintln!("error: unknown build format '{other}' (expected html|json)");
                        return 1;
                    }
                }
            }
            other if other.starts_with('-') && other != "-" => {
                eprintln!("error: unknown flag '{other}'");
                return 1;
            }
            pos => {
                if input_arg.is_none() {
                    input_arg = Some(pos.to_string());
                } else {
                    eprintln!("error: unexpected argument '{pos}'");
                    return 1;
                }
            }
        }
        i += 1;
    }

    let (md, _) = match read_input_source(input_arg.as_deref()) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };

    let deck = parse_deck(&md, title_arg.as_deref());
    let theme_name = theme_arg
        .or_else(|| deck.meta.theme.clone())
        .unwrap_or_else(|| "obsidian".to_string());
    let theme = match ThemeId::parse(&theme_name) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };

    let html = render_deck_html(&deck, theme);
    if let Some(out_path) = &out_arg {
        if let Err(e) = write_text_file(out_path, &html) {
            eprintln!("error: {e}");
            return 1;
        }
        if as_json {
            println!(
                "{{\"ok\":true,\"out\":{},\"theme\":{},\"slides\":{},\"bytes\":{}}}",
                escape_json_str(&out_path.display().to_string()),
                escape_json_str(theme.palette().slug),
                deck.slides.len(),
                html.len()
            );
        } else {
            eprintln!(
                "Built {} ({} slides, theme '{}', {} bytes)",
                out_path.display(),
                deck.slides.len(),
                theme.palette().slug,
                html.len()
            );
        }
    } else if as_json {
        println!(
            "{{\"ok\":true,\"theme\":{},\"slides\":{},\"bytes\":{},\"html\":{}}}",
            escape_json_str(theme.palette().slug),
            deck.slides.len(),
            html.len(),
            escape_json_str(&html)
        );
    } else {
        print!("{html}");
    }
    0
}

fn render_audit_text(rep: &DeckAuditReport) -> String {
    let mut out = String::new();
    out.push_str(&format!("{}\n", rep.summary));
    out.push_str(&format!(
        "Slides: {} | Avg words/slide: {} | Densest: #{} ({} words) | Notes: {}% | Visuals: {}% | Emojis: {}\n\n",
        rep.slide_count,
        rep.avg_words_per_slide,
        rep.max_words_slide.0,
        rep.max_words_slide.1,
        rep.notes_coverage_pct,
        rep.visual_coverage_pct,
        rep.emoji_count
    ));
    for f in &rep.findings {
        let status = if f.passed { "PASS" } else { "FAIL" };
        out.push_str(&format!(
            "  [{status}] {}/{} {} [{}]: {}\n",
            f.points, f.max_points, f.title, f.check_id, f.detail
        ));
        if !f.passed {
            if let Some(hint) = &f.fix_hint {
                out.push_str(&format!("         fix: {hint}\n"));
            }
        }
    }
    out
}

fn cmd_audit(args: &[String]) -> i32 {
    let mut input_arg: Option<String> = None;
    let mut format = OutputFormat::Text;
    let mut min_score: Option<u32> = None;
    let mut strict = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--format" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --format requires text|json");
                    return 1;
                };
                match parse_format(v) {
                    Ok(f) => format = f,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return 1;
                    }
                }
            }
            "--min-score" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --min-score requires an integer 0..=100");
                    return 1;
                };
                match v.parse::<u32>() {
                    Ok(n) if n <= 100 => min_score = Some(n),
                    _ => {
                        eprintln!("error: invalid --min-score '{v}'");
                        return 1;
                    }
                }
            }
            "--strict" => strict = true,
            other if other.starts_with('-') && other != "-" => {
                eprintln!("error: unknown flag '{other}'");
                return 1;
            }
            pos => {
                if input_arg.is_none() {
                    input_arg = Some(pos.to_string());
                } else {
                    eprintln!("error: unexpected argument '{pos}'");
                    return 1;
                }
            }
        }
        i += 1;
    }

    let (md, root) = match read_input_source(input_arg.as_deref()) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let repo_files = root.as_deref().map(collect_repo_files).unwrap_or_default();
    let deck = parse_deck(&md, None);
    let rep = audit_deck(&deck, &repo_files);

    match format {
        OutputFormat::Text => print!("{}", render_audit_text(&rep)),
        OutputFormat::Json => println!("{}", rep.to_json()),
    }

    let threshold = min_score.unwrap_or(if strict { 80 } else { 0 });
    if (strict || min_score.is_some()) && rep.score < threshold {
        if format == OutputFormat::Text {
            eprintln!(
                "audit gate failed: score {} is below threshold {}",
                rep.score, threshold
            );
        }
        return 2;
    }
    0
}

fn cmd_preview(args: &[String]) -> i32 {
    let mut input_arg: Option<String> = None;
    let mut theme_arg: Option<String> = None;
    let mut slide_num: Option<usize> = None;
    let mut mode = ModeArg::Dark;
    let mut out_arg: Option<PathBuf> = None;
    let mut picture = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--theme" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --theme requires a value");
                    return 1;
                };
                theme_arg = Some(v.clone());
            }
            "--slide" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --slide requires a 1-based integer");
                    return 1;
                };
                match v.parse::<usize>() {
                    Ok(n) if n >= 1 => slide_num = Some(n),
                    _ => {
                        eprintln!("error: invalid --slide '{v}'");
                        return 1;
                    }
                }
            }
            "--mode" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --mode requires dark|light|both");
                    return 1;
                };
                match ModeArg::parse(v) {
                    Ok(m) => mode = m,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return 1;
                    }
                }
            }
            "--out" | "-o" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --out requires a path");
                    return 1;
                };
                out_arg = Some(PathBuf::from(v));
            }
            "--picture" => picture = true,
            other if other.starts_with('-') && other != "-" => {
                eprintln!("error: unknown flag '{other}'");
                return 1;
            }
            pos => {
                if input_arg.is_none() {
                    input_arg = Some(pos.to_string());
                } else {
                    eprintln!("error: unexpected argument '{pos}'");
                    return 1;
                }
            }
        }
        i += 1;
    }

    let (md, _) = match read_input_source(input_arg.as_deref()) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let deck = parse_deck(&md, None);
    let default_theme = match theme_arg {
        Some(t) => match ThemeId::parse(&t) {
            Ok(id) => id,
            Err(e) => {
                eprintln!("error: {e}");
                return 1;
            }
        },
        None => match deck.meta.theme.as_deref() {
            Some(t) => ThemeId::parse(t).unwrap_or(ThemeId::Obsidian),
            None => ThemeId::Obsidian,
        },
    };

    let render_for = |t: ThemeId| -> String {
        match slide_num {
            Some(n) => render_slide_svg(&deck, n, t),
            None => render_grid_svg(&deck, t),
        }
    };

    match mode {
        ModeArg::Dark => {
            let t = if default_theme.palette().mode == "dark" {
                default_theme
            } else {
                ThemeId::Obsidian
            };
            let svg = render_for(t);
            if let Some(p) = &out_arg {
                if let Err(e) = write_text_file(p, &svg) {
                    eprintln!("error: {e}");
                    return 1;
                }
            } else {
                print!("{svg}");
            }
        }
        ModeArg::Light => {
            let t = if default_theme.palette().mode == "light" {
                default_theme
            } else {
                ThemeId::Swiss
            };
            let svg = render_for(t);
            if let Some(p) = &out_arg {
                if let Err(e) = write_text_file(p, &svg) {
                    eprintln!("error: {e}");
                    return 1;
                }
            } else {
                print!("{svg}");
            }
        }
        ModeArg::Both => {
            let dark_t = if default_theme.palette().mode == "dark" {
                default_theme
            } else {
                ThemeId::Obsidian
            };
            let light_t = if default_theme.palette().mode == "light" {
                default_theme
            } else {
                ThemeId::Swiss
            };
            let dark_svg = render_for(dark_t);
            let light_svg = render_for(light_t);
            let base = out_arg.unwrap_or_else(|| PathBuf::from("docs/gallery.svg"));
            let (dp, lp) = derived_dark_light_paths(&base);
            if let Err(e) = write_text_file(&dp, &dark_svg) {
                eprintln!("error: {e}");
                return 1;
            }
            if let Err(e) = write_text_file(&lp, &light_svg) {
                eprintln!("error: {e}");
                return 1;
            }
            if picture {
                println!(
                    "{}",
                    render_picture_snippet(
                        &dp.to_string_lossy(),
                        &lp.to_string_lossy(),
                        &deck.meta.title
                    )
                );
            } else {
                eprintln!("Wrote {} and {}", dp.display(), lp.display());
            }
        }
    }
    0
}

fn cmd_hero(args: &[String]) -> i32 {
    let mut mode = ModeArg::Both;
    let mut out_arg: Option<PathBuf> = None;
    let mut picture = false;
    let mut theme_arg: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --mode requires dark|light|both");
                    return 1;
                };
                match ModeArg::parse(v) {
                    Ok(m) => mode = m,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return 1;
                    }
                }
            }
            "--theme" => {
                i += 1;
                theme_arg = args.get(i).cloned();
            }
            "--out" | "-o" => {
                i += 1;
                out_arg = args.get(i).map(PathBuf::from);
            }
            "--picture" => picture = true,
            other => {
                eprintln!("error: unknown flag '{other}'");
                return 1;
            }
        }
        i += 1;
    }

    let chosen = theme_arg
        .as_deref()
        .and_then(|s| ThemeId::parse(s).ok())
        .unwrap_or(ThemeId::Obsidian);

    match mode {
        ModeArg::Dark => {
            let svg = render_hero_svg(chosen);
            if let Some(p) = &out_arg {
                if let Err(e) = write_text_file(p, &svg) {
                    eprintln!("error: {e}");
                    return 1;
                }
            } else {
                print!("{svg}");
            }
        }
        ModeArg::Light => {
            let svg = render_hero_svg(ThemeId::Swiss);
            if let Some(p) = &out_arg {
                if let Err(e) = write_text_file(p, &svg) {
                    eprintln!("error: {e}");
                    return 1;
                }
            } else {
                print!("{svg}");
            }
        }
        ModeArg::Both => {
            let base = out_arg.unwrap_or_else(|| PathBuf::from("docs/hero.svg"));
            let (dp, lp) = derived_dark_light_paths(&base);
            if let Err(e) = write_text_file(&dp, &render_hero_svg(ThemeId::Obsidian)) {
                eprintln!("error: {e}");
                return 1;
            }
            if let Err(e) = write_text_file(&lp, &render_hero_svg(ThemeId::Swiss)) {
                eprintln!("error: {e}");
                return 1;
            }
            if picture {
                println!(
                    "{}",
                    render_picture_snippet(
                        &dp.to_string_lossy(),
                        &lp.to_string_lossy(),
                        "slide-deck-skill hero banner"
                    )
                );
            }
        }
    }
    0
}

fn cmd_init(args: &[String]) -> i32 {
    let mut title = "My Engineering Deck".to_string();
    let mut title_set = false;
    let mut template = "tech-talk".to_string();
    let mut theme = "obsidian".to_string();
    let mut out_arg: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--template" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --template requires a value");
                    return 1;
                };
                template = v.clone();
            }
            "--theme" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --theme requires a value");
                    return 1;
                };
                theme = v.clone();
            }
            "--out" | "-o" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --out requires a path");
                    return 1;
                };
                out_arg = Some(PathBuf::from(v));
            }
            other if other.starts_with('-') => {
                eprintln!("error: unknown flag '{other}'");
                return 1;
            }
            pos => {
                if !title_set {
                    title = pos.to_string();
                    title_set = true;
                } else {
                    eprintln!("error: unexpected argument '{pos}'");
                    return 1;
                }
            }
        }
        i += 1;
    }

    if let Err(e) = ThemeId::parse(&theme) {
        eprintln!("error: {e}");
        return 1;
    }
    let md = match get_starter_template(&template, &title, &theme) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    if let Some(p) = out_arg {
        if let Err(e) = write_text_file(&p, &md) {
            eprintln!("error: {e}");
            return 1;
        }
        eprintln!("Wrote starter deck to {}", p.display());
    } else {
        print!("{md}");
    }
    0
}

fn cmd_themes(args: &[String]) -> i32 {
    let mut format = OutputFormat::Text;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--format" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("error: --format requires text|json");
                    return 1;
                };
                match parse_format(v) {
                    Ok(f) => format = f,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return 1;
                    }
                }
            }
            other => {
                eprintln!("error: unknown flag '{other}'");
                return 1;
            }
        }
        i += 1;
    }

    match format {
        OutputFormat::Json => println!("{}", themes_json()),
        OutputFormat::Text => {
            println!("Curated Themes (12):\n");
            for t in ALL_THEMES {
                println!(
                    "  {:<12} [{:<5}] {:<20} — {}",
                    t.slug, t.mode, t.name, t.tagline
                );
            }
        }
    }
    0
}

fn cmd_completion(args: &[String]) -> i32 {
    let Some(shell) = args.first().map(|s| s.to_ascii_lowercase()) else {
        eprintln!("usage: slide-deck-skill completion <bash|zsh|fish>");
        return 1;
    };
    match shell.as_str() {
        "bash" => {
            println!(
                "_slide_deck_skill() {{\n  local cur=${{COMP_WORDS[COMP_CWORD]}}\n  if [[ $COMP_CWORD -eq 1 ]]; then\n    COMPREPLY=( $(compgen -W \"build audit preview hero init themes mcp completion\" -- \"$cur\") )\n  fi\n}}\ncomplete -F _slide_deck_skill slide-deck-skill"
            );
            0
        }
        "zsh" => {
            println!(
                "#compdef slide-deck-skill\n_arguments '1:command:(build audit preview hero init themes mcp completion)'"
            );
            0
        }
        "fish" => {
            println!(
                "complete -c slide-deck-skill -f -n '__fish_use_subcommand' -a 'build audit preview hero init themes mcp completion'"
            );
            0
        }
        other => {
            eprintln!("error: unsupported shell '{other}' (expected bash|zsh|fish)");
            1
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(|s| s.as_str()) else {
        print_help();
        return;
    };

    let code = match cmd {
        "-h" | "--help" | "help" => {
            print_help();
            0
        }
        "-V" | "--version" | "version" => {
            println!("slide-deck-skill {}", env!("CARGO_PKG_VERSION"));
            0
        }
        "build" => cmd_build(&args[1..]),
        "audit" => cmd_audit(&args[1..]),
        "preview" => cmd_preview(&args[1..]),
        "hero" => cmd_hero(&args[1..]),
        "init" => cmd_init(&args[1..]),
        "themes" => cmd_themes(&args[1..]),
        "mcp" => match mcp::run_mcp_stdio() {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("mcp error: {e}");
                1
            }
        },
        "completion" => cmd_completion(&args[1..]),
        other => {
            eprintln!("error: unknown subcommand '{other}' (run --help)");
            1
        }
    };
    if code != 0 {
        process::exit(code);
    }
}
