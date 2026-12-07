use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
    time::Duration,
};

use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use pagemd_parser::html::{decode_entities, safe_url};
use regex::Captures;
use reqwest::{blocking::Client, header::CONTENT_TYPE};

use crate::util::{html_escape, regex};

const MAX_INLINE_RESOURCE_BYTES: usize = 25 * 1024 * 1024;

fn http_client() -> &'static Client {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        Client::builder()
            .connect_timeout(Duration::from_secs(6))
            .timeout(Duration::from_secs(15))
            .user_agent("Mozilla/5.0 (compatible; PageMD/0.10)")
            .build()
            .expect("failed to build HTTP client")
    })
}

fn is_remote_resource(src: &str) -> bool {
    let lower = src.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

fn is_passthrough_browser_scheme(src: &str) -> bool {
    let lower = src.trim().to_ascii_lowercase();
    lower.starts_with("lirra-media:") || lower.starts_with("blob:")
}

fn is_already_embedded_or_non_fetchable(src: &str) -> bool {
    let lower = src.trim().to_ascii_lowercase();
    lower.is_empty()
        || lower.starts_with("data:")
        || lower.starts_with('#')
        || lower.starts_with("mailto:")
        || lower.starts_with("tel:")
        || lower.starts_with("javascript:")
        || lower.starts_with("about:")
        || is_passthrough_browser_scheme(&lower)
}

fn can_fallback_to_browser_url(src: &str) -> bool {
    let trimmed = src.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    (lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("asset:")
        || lower.starts_with("lirra-media:")
        || lower.starts_with("blob:"))
        && safe_url(trimmed, true)
}

fn percent_decode(input: &str) -> String {
    if !input.contains('%') {
        return input.to_string();
    }
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = (bytes[i + 1] as char).to_digit(16);
            let lo = (bytes[i + 2] as char).to_digit(16);
            if let (Some(h), Some(l)) = (hi, lo) {
                out.push(((h << 4) | l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| input.to_string())
}

fn scheme_local_path(src: &str) -> Option<PathBuf> {
    let clean = src.split(['?', '#']).next().unwrap_or(src);
    let raw_path = clean
        .strip_prefix("asset://localhost/")
        .or_else(|| clean.strip_prefix("asset:///"))
        .or_else(|| clean.strip_prefix("file://localhost/"))
        .or_else(|| clean.strip_prefix("file:///"))?;
    let decoded = percent_decode(raw_path);
    if decoded.is_empty() {
        return None;
    }
    if decoded.starts_with('/')
        || (decoded.len() >= 2 && decoded.as_bytes()[1] == b':')
    {
        Some(PathBuf::from(decoded))
    } else {
        Some(PathBuf::from(format!("/{decoded}")))
    }
}

fn extension_from_reference(src: &str) -> &str {
    let clean = src.split(['?', '#']).next().unwrap_or(src);
    clean.rsplit_once('.').map(|(_, ext)| ext).unwrap_or("")
}

pub fn data_uri_from_bytes(mime: &str, bytes: &[u8]) -> String {
    format!("data:{};base64,{}", mime, B64.encode(bytes))
}

pub fn fetch_remote_resource(url: &str) -> Result<(Vec<u8>, String)> {
    let response = http_client()
        .get(url)
        .send()
        .with_context(|| format!("Failed to fetch {url}"))?
        .error_for_status()
        .with_context(|| format!("Resource returned an error status: {url}"))?;
    let mime = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(|value| {
            value.split(';').next().unwrap_or(value).trim().to_string()
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            mime_from_ext(extension_from_reference(url)).to_string()
        });
    let bytes = response
        .bytes()
        .with_context(|| format!("Failed to read {url}"))?;
    if bytes.len() > MAX_INLINE_RESOURCE_BYTES {
        bail!("Resource is too large to inline: {url}");
    }
    Ok((bytes.to_vec(), mime))
}

fn local_resource_path(src: &str, base_dir: &Path) -> PathBuf {
    if let Some(scheme_path) = scheme_local_path(src) {
        return scheme_path;
    }
    let clean = src.split(['?', '#']).next().unwrap_or(src);
    let direct = if clean.starts_with('/') {
        PathBuf::from(clean)
    } else {
        base_dir.join(clean)
    };
    if direct.exists() || !clean.contains('%') {
        return direct;
    }
    let decoded = percent_decode(clean);
    if decoded.starts_with('/') {
        PathBuf::from(decoded)
    } else {
        base_dir.join(decoded)
    }
}

fn resource_to_data_uri(src: &str, base_dir: &Path) -> Result<String> {
    let decoded = decode_entities(src.trim());
    let src = decoded.trim();
    if is_already_embedded_or_non_fetchable(src) {
        return Ok(src.to_string());
    }

    if is_remote_resource(src) {
        let (bytes, mime) = fetch_remote_resource(src)?;
        return Ok(data_uri_from_bytes(&mime, &bytes));
    }

    let path = local_resource_path(src, base_dir);
    let data = std::fs::read(&path)
        .with_context(|| format!("Cannot read {}", path.display()))?;
    if data.len() > MAX_INLINE_RESOURCE_BYTES {
        bail!("Resource is too large to inline: {}", path.display());
    }
    let mime =
        mime_from_ext(path.extension().and_then(|e| e.to_str()).unwrap_or(""));
    Ok(data_uri_from_bytes(mime, &data))
}

fn embedded_resource_error_data_uri(src: &str) -> String {
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"120\" viewBox=\"0 0 640 120\"><rect width=\"640\" height=\"120\" fill=\"#fff7f7\"/><text x=\"24\" y=\"52\" font-family=\"system-ui,sans-serif\" font-size=\"16\" fill=\"#991b1b\">Resource could not be embedded</text><text x=\"24\" y=\"82\" font-family=\"monospace\" font-size=\"12\" fill=\"#7f1d1d\">{}</text></svg>",
        html_escape(src)
    );
    data_uri_from_bytes("image/svg+xml", svg.as_bytes())
}

pub fn image_to_data_uri(src: &str, base_dir: &Path) -> String {
    let decoded = decode_entities(src.trim());
    match resource_to_data_uri(&decoded, base_dir) {
        Ok(value) => value,
        Err(_) if can_fallback_to_browser_url(&decoded) => decoded,
        Err(_) => embedded_resource_error_data_uri(&decoded),
    }
}

fn mime_from_ext(ext: &str) -> &'static str {
    match ext.to_lowercase().as_str() {
        "png" => "image/png",
        "apng" => "image/apng",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "m4a" => "audio/mp4",
        "css" => "text/css",
        "js" | "mjs" => "text/javascript",
        "json" => "application/json",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "html" | "htm" => "text/html",
        "txt" => "text/plain",
        _ => "application/octet-stream",
    }
}

fn inline_resource_for_attr(src: &str, base_dir: &Path) -> String {
    let decoded = decode_entities(src.trim());
    match resource_to_data_uri(&decoded, base_dir) {
        Ok(value) => value,
        Err(_) if can_fallback_to_browser_url(&decoded) => decoded,
        Err(_) => embedded_resource_error_data_uri(&decoded),
    }
}

fn inline_srcset_value(value: &str, base_dir: &Path) -> String {
    let decoded = decode_entities(value);
    decoded
        .split(',')
        .filter_map(|entry| {
            let trimmed = entry.trim();
            if trimmed.is_empty() {
                return None;
            }
            let mut parts = trimmed.split_whitespace();
            let url = parts.next()?;
            let descriptor: Vec<&str> = parts.collect();
            let embedded = inline_resource_for_attr(url, base_dir);
            if descriptor.is_empty() {
                Some(embedded)
            } else {
                Some(format!("{embedded} {}", descriptor.join(" ")))
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn replace_attr_resources(
    input: &str,
    pattern: &'static str,
    base_dir: &Path,
) -> String {
    regex(pattern)
        .replace_all(input, |caps: &Captures<'_>| {
            let value = caps.get(2).map(|m| m.as_str()).unwrap_or_default();
            let suffix = caps.get(3).map(|m| m.as_str()).unwrap_or_default();
            let embedded = inline_resource_for_attr(value, base_dir);
            format!("{}{}{}", &caps[1], html_escape(&embedded), suffix)
        })
        .into_owned()
}

fn replace_srcset_resources(
    input: &str,
    pattern: &'static str,
    base_dir: &Path,
) -> String {
    regex(pattern)
        .replace_all(input, |caps: &Captures<'_>| {
            let value = caps.get(2).map(|m| m.as_str()).unwrap_or_default();
            let suffix = caps.get(3).map(|m| m.as_str()).unwrap_or_default();
            let embedded = inline_srcset_value(value, base_dir);
            format!("{}{}{}", &caps[1], html_escape(&embedded), suffix)
        })
        .into_owned()
}

fn is_fragment_reference(value: &str) -> bool {
    value.trim().starts_with('#')
}

fn inline_css_urls(input: &str, base_dir: &Path) -> String {
    let double = regex(r#"(?is)url\(\s*\"([^\"]*)\"\s*\)"#)
        .replace_all(input, |caps: &Captures<'_>| {
            let value = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
            if is_fragment_reference(value) {
                return caps[0].to_string();
            }
            let decoded = decode_entities(value.trim());
            let embedded = match resource_to_data_uri(&decoded, base_dir) {
                Ok(value) => value,
                Err(_) if can_fallback_to_browser_url(&decoded) => decoded,
                Err(_) => embedded_resource_error_data_uri(&decoded),
            };
            format!("url(\"{}\")", html_escape(&embedded))
        })
        .into_owned();
    let single = regex(r#"(?is)url\(\s*'([^']*)'\s*\)"#)
        .replace_all(&double, |caps: &Captures<'_>| {
            let value = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
            if is_fragment_reference(value) {
                return caps[0].to_string();
            }
            let decoded = decode_entities(value.trim());
            let embedded = match resource_to_data_uri(&decoded, base_dir) {
                Ok(value) => value,
                Err(_) if can_fallback_to_browser_url(&decoded) => decoded,
                Err(_) => embedded_resource_error_data_uri(&decoded),
            };
            format!("url(\"{}\")", html_escape(&embedded))
        })
        .into_owned();
    regex(r#"(?is)url\(\s*([^\s\)'\"]+)\s*\)"#)
        .replace_all(&single, |caps: &Captures<'_>| {
            let value = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
            if is_fragment_reference(value) {
                return caps[0].to_string();
            }
            let decoded = decode_entities(value.trim());
            let embedded = match resource_to_data_uri(&decoded, base_dir) {
                Ok(value) => value,
                Err(_) if can_fallback_to_browser_url(&decoded) => decoded,
                Err(_) => embedded_resource_error_data_uri(&decoded),
            };
            format!("url(\"{}\")", html_escape(&embedded))
        })
        .into_owned()
}

pub fn inline_raw_html_resources(raw: &str, base_dir: &Path) -> String {
    let rewritten = inline_css_urls(raw, base_dir);
    let rewritten = replace_attr_resources(
        &rewritten,
        r#"(?is)(\s(?:src|poster)\s*=\s*\")([^\"]*)(\")"#,
        base_dir,
    );
    let rewritten = replace_attr_resources(
        &rewritten,
        r#"(?is)(\s(?:src|poster)\s*=\s*')([^']*)(')"#,
        base_dir,
    );
    let rewritten = replace_srcset_resources(
        &rewritten,
        r#"(?is)(\ssrcset\s*=\s*\")([^\"]*)(\")"#,
        base_dir,
    );
    let rewritten = replace_srcset_resources(
        &rewritten,
        r#"(?is)(\ssrcset\s*=\s*')([^']*)(')"#,
        base_dir,
    );
    let rewritten = replace_attr_resources(
        &rewritten,
        r#"(?is)(<link\b[^>]*?\shref\s*=\s*\")([^\"]*)(\")"#,
        base_dir,
    );
    replace_attr_resources(
        &rewritten,
        r#"(?is)(<link\b[^>]*?\shref\s*=\s*')([^']*)(')"#,
        base_dir,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_url_fragment_references_are_left_unchanged() {
        let input =
            r#"<path marker-end="url(#arr)" marker-start="url(#start)"/>"#;
        let output = inline_css_urls(input, Path::new("."));
        assert_eq!(output, input);
    }

    #[test]
    fn css_url_file_references_are_still_rewritten() {
        let dir = std::env::temp_dir().join(format!(
            "pagemd-bundler-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("icon.svg"),
            "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>",
        )
        .unwrap();
        let input = r#"<style>.x { background: url(icon.svg); }</style>"#;
        let output = inline_css_urls(input, &dir);
        assert!(output.contains("data:image/svg+xml;base64,"));
        assert!(!output.contains("url(icon.svg)"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn asset_urls_embed_existing_files_and_preserve_unbacked_or_custom_urls() {
        let dir = std::env::temp_dir().join(format!(
            "pagemd-asset-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let img_path = dir.join("my diagram.svg");
        std::fs::write(
            &img_path,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"></svg>",
        )
        .unwrap();
        let encoded = img_path
            .to_string_lossy()
            .trim_start_matches('/')
            .replace(' ', "%20");
        let url = format!("asset://localhost/{encoded}");
        let html = format!(r#"<img src="{url}" alt="diagram">"#);
        let inlined = inline_raw_html_resources(&html, Path::new("."));
        assert!(
            inlined.contains("data:image/svg+xml;base64,"),
            "expected embedded data URI, got: {inlined}"
        );

        let unbacked = r#"<img src="asset://localhost/virtual/not-on-disk.png?w=400&amp;q=80" alt="virtual">"#;
        let fallback = inline_raw_html_resources(unbacked, Path::new("."));
        assert_eq!(fallback, unbacked);
        assert!(!fallback.contains("data:text/plain"));

        let custom = r#"<img src="lirra-media://photo-1.webp" alt="media">"#;
        assert_eq!(inline_raw_html_resources(custom, Path::new(".")), custom);

        assert!(can_fallback_to_browser_url(
            "https://cdn.example.invalid/pic.png?w=800&q=80"
        ));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn srcset_local_files_are_inlined() {
        let dir = std::env::temp_dir().join(format!(
            "pagemd-srcset-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("a.svg"),
            "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>",
        )
        .unwrap();
        std::fs::write(
            dir.join("b.svg"),
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"2\"></svg>",
        )
        .unwrap();
        let html = r#"<img src="a.svg" srcset="a.svg 1x, b.svg 2x">"#;
        let out = inline_raw_html_resources(html, &dir);
        assert_eq!(out.matches("data:image/svg+xml;base64,").count(), 3);
        let _ = std::fs::remove_dir_all(dir);
    }
}
