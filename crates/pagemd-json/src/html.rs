use crate::{bytes, compact_count, Document};

pub const CSS: &str = include_str!("json.css");
pub const SCRIPT: &str = include_str!("json.js");

const SEARCH: &str =
    r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>"#;
const UP: &str = r#"<path d="m18 15-6-6-6 6"/>"#;
const DOWN: &str = r#"<path d="m6 9 6 6 6-6"/>"#;
const EXPAND: &str = r#"<path d="m7 15 5 5 5-5M7 9l5-5 5 5"/>"#;
const COLLAPSE: &str = r#"<path d="m7 20 5-5 5 5M7 4l5 5 5-5"/>"#;
const PANEL: &str =
    r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M15 3v18"/>"#;
const THEME: &str = r#"<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>"#;
const BRACES: &str = r#"<path d="M8 3H7a2 2 0 0 0-2 2v5a2 2 0 0 1-2 2 2 2 0 0 1 2 2v5c0 1.1.9 2 2 2h1M16 21h1a2 2 0 0 0 2-2v-5c0-1.1.9-2 2-2a2 2 0 0 1-2-2V5a2 2 0 0 0-2-2h-1"/>"#;

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn icon(paths: &str) -> String {
    format!(r#"<svg class="ic" viewBox="0 0 24 24">{paths}</svg>"#)
}

fn button(action: &str, paths: &str, title: &str, extra: &str) -> String {
    format!(
        r#"<button class="icon{extra}" type="button" data-act="{action}" title="{title}" aria-label="{title}" disabled>{}</button>"#,
        icon(paths)
    )
}

fn viewer(html: &mut String, name: &str, document: &Document, class: &str) {
    let text = document.text();
    html.reserve(
        text.len() + text.len() / 32 + CSS.len() + SCRIPT.len() + 8192,
    );
    html.push_str(&format!(
        r#"<div class="pagemd-json{class}" role="group" aria-label="{name}"><div class="bar"><div class="file">{braces}<span class="name">{name}</span><span class="meta">{size} · {values} values</span></div><label class="search">{search}<input type="search" placeholder="Key, value or $.path" spellcheck="false" aria-label="Search keys and values" disabled><span class="count"></span>{prev}{next}</label><div class="tools">{expand}{collapse}<span class="sep"></span>{panel}{theme}</div></div><div class="progress"><span></span></div><nav class="crumbs" aria-label="Path"></nav><div class="body"><div class="tree" role="tree" tabindex="0"></div><aside class="inspector"></aside></div><div class="status"><span data-status></span><span data-status></span><span class="grow"></span><span data-status></span><span>UTF-8</span></div><textarea class="data" hidden aria-hidden="true">"#,
        name = escape(name),
        braces = icon(BRACES),
        size = bytes(document.byte_len()),
        values = compact_count(document.node_count()),
        search = icon(SEARCH),
        prev = button("prev", UP, "Previous match", ""),
        next = button("next", DOWN, "Next match", ""),
        expand = button("expand", EXPAND, "Expand one level", ""),
        collapse = button("collapse", COLLAPSE, "Collapse all", ""),
        panel = button("inspect", PANEL, "Inspector", " on"),
        theme = button("theme", THEME, "Theme", ""),
    ));
    // The parser drops one newline right after <textarea>; the text after it
    // is decoded back exactly.
    html.push('\n');
    for c in text.chars() {
        match c {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            _ => html.push(c),
        }
    }
    html.push_str("</textarea></div>");
}

/// A self-contained viewer to embed in a page; several may share one page.
pub fn render_html(name: &str, document: &Document) -> String {
    let mut html = format!("<style>{CSS}</style>");
    viewer(&mut html, name, document, "");
    html.push_str(&format!("<script>{SCRIPT}</script>"));
    html
}

/// A complete HTML document that fills the window.
pub fn render_page(name: &str, document: &Document) -> String {
    let mut html = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{}</title><style>html,body{{margin:0;height:100%}}{CSS}</style></head><body>"#,
        escape(name),
    );
    viewer(&mut html, name, document, " page");
    html.push_str(&format!("<script>{SCRIPT}</script></body></html>"));
    html
}
