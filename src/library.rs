//! Reading lessons from disk and turning Markdown into HTML.
use pulldown_cmark::{html, Event, Options, Parser};
use std::{fs, path::Path};

/// Folder or lesson names, ordered by their leading number.
pub fn list(dir: &Path, dirs: bool) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir() == dirs)
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| !n.starts_with('.') && (dirs || n.ends_with(".md")))
        .collect();
    names.sort_by_key(|n| {
        let digits: String = n.chars().take_while(char::is_ascii_digit).collect();
        (digits.parse::<u32>().unwrap_or(u32::MAX), n.clone())
    });
    names
}

pub fn heading(text: &str) -> Option<&str> {
    text.trim_start_matches('\u{feff}').lines().find_map(|l| l.strip_prefix("# ")).map(str::trim)
}

pub fn title(dir: &Path, name: &str) -> String {
    let text = fs::read_to_string(dir.join(name)).unwrap_or_default();
    heading(&text).map_or_else(|| name.trim_end_matches(".md").to_string(), str::to_string)
}

pub fn render(text: &str) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_MATH | Options::ENABLE_STRIKETHROUGH;
    // Raw HTML is shown as text, so <stdio.h> stays visible and scripts never run.
    let events = Parser::new_ext(text.trim_start_matches('\u{feff}'), options).map(|e| match e {
        Event::Html(s) | Event::InlineHtml(s) => Event::Text(s),
        other => other,
    });
    let mut out = String::new();
    html::push_html(&mut out, events);
    out
}
