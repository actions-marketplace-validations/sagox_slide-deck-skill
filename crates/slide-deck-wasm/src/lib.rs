use std::cell::RefCell;

use slide_deck_core::json::parse_json;
use slide_deck_core::{
    audit_deck, get_starter_template, parse_deck, render_deck_html,
    render_grid_svg as core_render_grid, render_slide_svg as core_render_slide, themes_json,
    ThemeId,
};

thread_local! {
    static RESULT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn set_result(bytes: Vec<u8>) {
    RESULT_BUF.with(|buf| {
        *buf.borrow_mut() = bytes;
    });
}

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// # Safety
/// `ptr` must have been allocated by `alloc(len)`.
#[no_mangle]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() && len > 0 {
        drop(Vec::from_raw_parts(ptr, 0, len));
    }
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    RESULT_BUF.with(|buf| buf.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn result_len() -> usize {
    RESULT_BUF.with(|buf| buf.borrow().len())
}

#[no_mangle]
pub extern "C" fn list_themes_json() -> u32 {
    set_result(themes_json().into_bytes());
    0
}

/// Expects JSON `{"template":"tech-talk","title":"...","theme":"obsidian"}`
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn get_template_md(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let json = match parse_json(input) {
        Ok(v) => v,
        Err(e) => {
            set_result(e.to_string().into_bytes());
            return 1;
        }
    };
    let template = json.get_str("template").unwrap_or("tech-talk");
    let title = json.get_str("title").unwrap_or("My Engineering Deck");
    let theme = json.get_str("theme").unwrap_or("obsidian");
    match get_starter_template(template, title, theme) {
        Ok(md) => {
            set_result(md.into_bytes());
            0
        }
        Err(e) => {
            set_result(e.into_bytes());
            1
        }
    }
}

/// Expects JSON `{"markdown":"...","theme":"obsidian","title":null}` or raw markdown.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn build_deck_html(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let (md, theme_opt, title_opt) = extract_deck_params(input);
    let deck = parse_deck(&md, title_opt.as_deref());
    let theme_str = theme_opt
        .or_else(|| deck.meta.theme.clone())
        .unwrap_or_else(|| "obsidian".to_string());
    let theme = match ThemeId::parse(&theme_str) {
        Ok(t) => t,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    set_result(render_deck_html(&deck, theme).into_bytes());
    0
}

/// Expects JSON `{"markdown":"..."}` or raw markdown.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn audit_deck_json(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let (md, _, _) = extract_deck_params(input);
    let deck = parse_deck(&md, None);
    let rep = audit_deck(&deck, &[]);
    set_result(rep.to_json().into_bytes());
    0
}

/// Expects JSON `{"markdown":"...","theme":"obsidian","slide":1}`.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn render_slide_svg(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let json = match parse_json(input) {
        Ok(v) => v,
        Err(e) => {
            set_result(e.to_string().into_bytes());
            return 1;
        }
    };
    let md = json.get_str("markdown").unwrap_or("");
    let deck = parse_deck(md, json.get_str("title"));
    let theme_str = json
        .get_str("theme")
        .map(|s| s.to_string())
        .or_else(|| deck.meta.theme.clone())
        .unwrap_or_else(|| "obsidian".to_string());
    let theme = match ThemeId::parse(&theme_str) {
        Ok(t) => t,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    let slide = json.get_u64("slide").unwrap_or(1) as usize;
    set_result(core_render_slide(&deck, slide, theme).into_bytes());
    0
}

/// Expects JSON `{"markdown":"...","theme":"obsidian"}`.
/// # Safety
/// `ptr` must point to `len` valid UTF-8 bytes.
#[no_mangle]
pub unsafe extern "C" fn render_grid_svg(ptr: *const u8, len: usize) -> u32 {
    let slice = std::slice::from_raw_parts(ptr, len);
    let Ok(input) = std::str::from_utf8(slice) else {
        set_result(b"invalid UTF-8 input".to_vec());
        return 1;
    };
    let (md, theme_opt, title_opt) = extract_deck_params(input);
    let deck = parse_deck(&md, title_opt.as_deref());
    let theme_str = theme_opt
        .or_else(|| deck.meta.theme.clone())
        .unwrap_or_else(|| "obsidian".to_string());
    let theme = match ThemeId::parse(&theme_str) {
        Ok(t) => t,
        Err(e) => {
            set_result(e.into_bytes());
            return 1;
        }
    };
    set_result(core_render_grid(&deck, theme).into_bytes());
    0
}

fn extract_deck_params(input: &str) -> (String, Option<String>, Option<String>) {
    if input.trim_start().starts_with('{') {
        if let Ok(json) = parse_json(input) {
            if let Some(md) = json.get_str("markdown") {
                return (
                    md.to_string(),
                    json.get_str("theme").map(|s| s.to_string()),
                    json.get_str("title").map(|s| s.to_string()),
                );
            }
        }
    }
    (input.to_string(), None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call_fn(f: unsafe extern "C" fn(*const u8, usize) -> u32, input: &str) -> (u32, String) {
        let ptr = alloc(input.len());
        unsafe {
            std::ptr::copy_nonoverlapping(input.as_ptr(), ptr, input.len());
            let rc = f(ptr, input.len());
            dealloc(ptr, input.len());
            let out_slice = std::slice::from_raw_parts(result_ptr(), result_len());
            (rc, std::str::from_utf8(out_slice).unwrap().to_string())
        }
    }

    #[test]
    fn wasm_abi_roundtrip_all_exports() {
        assert_eq!(list_themes_json(), 0);
        let themes = unsafe {
            let s = std::slice::from_raw_parts(result_ptr(), result_len());
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(themes.contains("obsidian"));
        assert!(themes.contains("contrast"));

        let (rc_tpl, md) = call_fn(
            get_template_md,
            r#"{"template":"demo","title":"WASM Demo","theme":"swiss"}"#,
        );
        assert_eq!(rc_tpl, 0);
        assert!(md.contains("WASM Demo"));

        let (rc_build, html) = call_fn(build_deck_html, &md);
        assert_eq!(rc_build, 0);
        assert!(html.contains("<!doctype html>"));

        let (rc_audit, audit) = call_fn(audit_deck_json, &md);
        assert_eq!(rc_audit, 0);
        assert!(audit.contains("\"score\":100"));

        let (rc_slide, slide_svg) = call_fn(
            render_slide_svg,
            r##"{"markdown":"# Hello\n\n---\n\n## Two\n\n- A","theme":"obsidian","slide":1}"##,
        );
        assert_eq!(rc_slide, 0);
        assert!(slide_svg.starts_with("<svg "));

        let (rc_grid, grid_svg) = call_fn(
            render_grid_svg,
            r##"{"markdown":"# Hello\n\n---\n\n## Two\n\n- A","theme":"swiss"}"##,
        );
        assert_eq!(rc_grid, 0);
        assert!(grid_svg.starts_with("<svg "));
    }
}
