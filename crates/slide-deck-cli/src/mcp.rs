use std::io::{self, BufRead, Write};

use slide_deck_core::json::{escape_json_str, parse_json, JsonValue};
use slide_deck_core::{
    audit_deck, get_starter_template, parse_deck, render_deck_html, render_grid_svg,
    render_slide_svg, themes_json, ThemeId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Framing {
    Newline,
    ContentLength,
}

pub fn run_mcp_stdio() -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = io::BufReader::new(stdin.lock());
    let mut writer = io::BufWriter::new(stdout.lock());

    while let Some((msg, framing)) = read_message(&mut reader)? {
        if msg.trim().is_empty() {
            continue;
        }
        if let Some(resp) = handle_rpc_message(&msg) {
            write_message(&mut writer, &resp, framing)?;
        }
    }
    Ok(())
}

fn read_message<R: BufRead>(reader: &mut R) -> Result<Option<(String, Framing)>, String> {
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = strip_header_prefix(trimmed, "Content-Length:") {
            let len: usize = rest
                .trim()
                .parse()
                .map_err(|_| "invalid Content-Length header".to_string())?;
            loop {
                let mut h = String::new();
                let hn = reader.read_line(&mut h).map_err(|e| e.to_string())?;
                if hn == 0 || h.trim().is_empty() {
                    break;
                }
            }
            let mut buf = vec![0u8; len];
            reader.read_exact(&mut buf).map_err(|e| e.to_string())?;
            let body = String::from_utf8(buf).map_err(|e| e.to_string())?;
            return Ok(Some((body, Framing::ContentLength)));
        }
        return Ok(Some((trimmed.to_string(), Framing::Newline)));
    }
}

fn strip_header_prefix<'a>(line: &'a str, prefix: &str) -> Option<&'a str> {
    if line.len() >= prefix.len() && line[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&line[prefix.len()..])
    } else {
        None
    }
}

fn write_message<W: Write>(writer: &mut W, body: &str, framing: Framing) -> Result<(), String> {
    match framing {
        Framing::ContentLength => {
            write!(writer, "Content-Length: {}\r\n\r\n{}", body.len(), body)
                .map_err(|e| e.to_string())?;
        }
        Framing::Newline => {
            writeln!(writer, "{body}").map_err(|e| e.to_string())?;
        }
    }
    writer.flush().map_err(|e| e.to_string())
}

pub fn handle_rpc_message(raw: &str) -> Option<String> {
    let val = match parse_json(raw) {
        Ok(v) => v,
        Err(e) => return Some(rpc_error("null", -32700, &format!("Parse error: {e}"))),
    };

    let id_str = match val.get("id") {
        Some(JsonValue::Number(n)) => format!("{}", *n as i64),
        Some(JsonValue::String(s)) => escape_json_str(s),
        _ => "null".to_string(),
    };
    let is_notification = val.get("id").is_none() || matches!(val.get("id"), Some(JsonValue::Null));

    let method = val.get_str("method").unwrap_or("");
    if is_notification && method.starts_with("notifications/") {
        return None;
    }

    match method {
        "initialize" => Some(format!(
            concat!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{",
                "\"protocolVersion\":\"2024-11-05\",",
                "\"capabilities\":{{\"tools\":{{}}}},",
                "\"serverInfo\":{{\"name\":\"slide-deck-skill\",\"version\":\"{}\"}}",
                "}}}}"
            ),
            id_str,
            env!("CARGO_PKG_VERSION")
        )),
        "ping" => Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{}}}}",
            id_str
        )),
        "tools/list" => Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"tools\":[{}]}}}}",
            id_str,
            tools_schema()
        )),
        "tools/call" => {
            let Some(params) = val.get("params") else {
                return Some(rpc_error(&id_str, -32602, "missing params"));
            };
            let Some(name) = params.get_str("name") else {
                return Some(rpc_error(&id_str, -32602, "missing tool name"));
            };
            let args = params.get("arguments");
            match execute_tool(name, args) {
                Ok(text) => Some(tool_ok(&id_str, &text)),
                Err(msg) => Some(tool_err(&id_str, &msg)),
            }
        }
        _ => {
            if is_notification {
                None
            } else {
                Some(rpc_error(
                    &id_str,
                    -32601,
                    &format!("Method not found: {method}"),
                ))
            }
        }
    }
}

fn execute_tool(name: &str, args: Option<&JsonValue>) -> Result<String, String> {
    match name {
        "build_deck" => {
            let md = args
                .and_then(|a| a.get_str("markdown"))
                .ok_or_else(|| "missing required argument 'markdown'".to_string())?;
            let title = args.and_then(|a| a.get_str("title"));
            let deck = parse_deck(md, title);
            let theme_str = args
                .and_then(|a| a.get_str("theme"))
                .map(|s| s.to_string())
                .or_else(|| deck.meta.theme.clone())
                .unwrap_or_else(|| "obsidian".to_string());
            let theme = ThemeId::parse(&theme_str)?;
            Ok(render_deck_html(&deck, theme))
        }
        "audit_deck" => {
            let md = args
                .and_then(|a| a.get_str("markdown"))
                .ok_or_else(|| "missing required argument 'markdown'".to_string())?;
            let deck = parse_deck(md, None);
            Ok(audit_deck(&deck, &[]).to_json())
        }
        "preview_svg" => {
            let md = args
                .and_then(|a| a.get_str("markdown"))
                .ok_or_else(|| "missing required argument 'markdown'".to_string())?;
            let deck = parse_deck(md, None);
            let theme_str = args
                .and_then(|a| a.get_str("theme"))
                .map(|s| s.to_string())
                .or_else(|| deck.meta.theme.clone())
                .unwrap_or_else(|| "obsidian".to_string());
            let theme = ThemeId::parse(&theme_str)?;
            if let Some(n) = args.and_then(|a| a.get_u64("slide")) {
                Ok(render_slide_svg(&deck, n as usize, theme))
            } else {
                Ok(render_grid_svg(&deck, theme))
            }
        }
        "init_deck" => {
            let template = args
                .and_then(|a| a.get_str("template"))
                .unwrap_or("tech-talk");
            let title = args
                .and_then(|a| a.get_str("title"))
                .unwrap_or("My Engineering Deck");
            let theme = args.and_then(|a| a.get_str("theme")).unwrap_or("obsidian");
            ThemeId::parse(theme)?;
            get_starter_template(template, title, theme)
        }
        "list_themes" => Ok(themes_json()),
        other => Err(format!("unknown tool '{other}'")),
    }
}

fn tools_schema() -> &'static str {
    concat!(
        "{\"name\":\"build_deck\",\"description\":\"Compile Markdown slides into a self-contained offline 12-theme HTML5 presentation with speaker notes, overview grid, and 16:9 PDF print.\",\"inputSchema\":{\"type\":\"object\",\"properties\":{\"markdown\":{\"type\":\"string\"},\"theme\":{\"type\":\"string\"},\"title\":{\"type\":\"string\"}},\"required\":[\"markdown\"]}},",
        "{\"name\":\"audit_deck\",\"description\":\"Audit a Markdown slide deck (0-100 across 8 checks: slide count, word density, bullet cap, visual diversity, titles, speaker notes, emoji discipline, local links).\",\"inputSchema\":{\"type\":\"object\",\"properties\":{\"markdown\":{\"type\":\"string\"}},\"required\":[\"markdown\"]}},",
        "{\"name\":\"preview_svg\",\"description\":\"Render a 1200x650 6-slide gallery grid SVG or a 1200x675 single-slide SVG preview.\",\"inputSchema\":{\"type\":\"object\",\"properties\":{\"markdown\":{\"type\":\"string\"},\"theme\":{\"type\":\"string\"},\"slide\":{\"type\":\"integer\"}},\"required\":[\"markdown\"]}},",
        "{\"name\":\"init_deck\",\"description\":\"Generate a clean Markdown starter deck (tech-talk, pitch, architecture, or demo).\",\"inputSchema\":{\"type\":\"object\",\"properties\":{\"template\":{\"type\":\"string\"},\"title\":{\"type\":\"string\"},\"theme\":{\"type\":\"string\"}}}},",
        "{\"name\":\"list_themes\",\"description\":\"List all 12 curated offline presentation themes with hex palettes.\",\"inputSchema\":{\"type\":\"object\",\"properties\":{}}}"
    )
}

fn tool_ok(id_str: &str, text: &str) -> String {
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":{}}}],\"isError\":false}}}}",
        id_str,
        escape_json_str(text)
    )
}

fn tool_err(id_str: &str, msg: &str) -> String {
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":{}}}],\"isError\":true}}}}",
        id_str,
        escape_json_str(msg)
    )
}

fn rpc_error(id_str: &str, code: i32, msg: &str) -> String {
    format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":{},\"message\":{}}}}}",
        id_str,
        code,
        escape_json_str(msg)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_initialize_and_tool_calls() {
        let init =
            handle_rpc_message(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#)
                .unwrap();
        assert!(init.contains("\"slide-deck-skill\""));

        let list = handle_rpc_message(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
        assert!(list.contains("build_deck"));
        assert!(list.contains("audit_deck"));
        assert!(list.contains("preview_svg"));

        let call = handle_rpc_message(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"init_deck","arguments":{"template":"pitch","title":"Seed Deck"}}}"#,
        )
        .unwrap();
        assert!(call.contains("Seed Deck"));
        assert!(call.contains("\"isError\":false"));
    }
}
