//! HTML pages.
use crate::{library::*, util::*};
use std::{fs, path::Path};

pub fn page(title: &str, body: &str) -> Vec<u8> {
    include_str!("page.html").replace("{{title}}", &escape(title)).replace("{{body}}", body).into_bytes()
}

fn hue(name: &str) -> u32 {
    name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 360
}

const SEARCH: &str = "<form class=\"search\" action=\"/search\"><input type=\"search\" name=\"q\" dir=\"auto\" data-t=\"Search lessons\" placeholder=\"Search lessons\" required><button data-t=\"Search\">Search</button></form>";
const BACK: &str = "<a href=\"/\" data-t=\"Library\">Library</a>";

pub fn home(lessons: &Path) -> Vec<u8> {
    let books: String = list(lessons, true)
        .iter()
        .map(|s| {
            let n = list(&lessons.join(s), false).len();
            format!("<a class=\"book\" style=\"--h:{}\" href=\"/l/{}\"><b>{}</b><small><span data-t=\"Lessons\">Lessons</span>: {n}</small></a>", hue(s), encode(s), escape(s))
        })
        .collect();
    page("Library", &format!(
        "<h1 class=\"hero\" data-t=\"Your library\">Your library</h1>{SEARCH}<div class=\"shelf\">{books}</div><section id=\"favorites\"></section><p class=\"tools\"><button data-action=\"new-subject\" data-t=\"New subject\">New subject</button><label class=\"button\"><span data-t=\"Import subject\">Import subject</span><input type=\"file\" id=\"import-pack\" accept=\".json\" hidden></label></p>"
    ))
}

pub fn subject(lessons: &Path, subject: &str) -> Option<Vec<u8>> {
    let dir = lessons.join(subject);
    if !dir.is_dir() {
        return None;
    }
    let s = encode(subject);
    let items: String = list(&dir, false)
        .iter()
        .map(|n| format!("<li><a dir=\"auto\" href=\"/l/{s}/{}\">{}</a></li>", encode(n), escape(&title(&dir, n))))
        .collect();
    Some(page(subject, &format!(
        "<nav>{BACK}</nav><h1 class=\"cover\" style=\"--h:{}\">{}</h1><ol class=\"contents\">{items}</ol>\
         <p class=\"tools\" data-subject=\"{}\"><a class=\"button\" href=\"/edit/{s}\" data-t=\"Add lesson\">Add lesson</a>\
         <label class=\"button\"><span data-t=\"Import files\">Import files</span><input type=\"file\" id=\"import\" accept=\".md\" multiple hidden></label>\
         <button id=\"export\" data-t=\"Export subject\">Export subject</button><button id=\"rename\" data-t=\"Rename subject\">Rename subject</button>\
         <button class=\"danger\" data-action=\"delete-subject\" data-t=\"Delete subject\">Delete subject</button></p>",
        hue(subject), escape(subject), escape(subject)
    )))
}

pub fn lesson(lessons: &Path, subject: &str, name: &str) -> Option<Vec<u8>> {
    let dir = lessons.join(subject);
    let text = fs::read_to_string(dir.join(name)).ok()?;
    let all = list(&dir, false);
    let i = all.iter().position(|n| n == name)?;
    let s = encode(subject);
    let link = |n: Option<&String>, label: &str| match n {
        Some(n) => format!("<a href=\"/l/{s}/{}\" data-t=\"{label}\">{label}</a>", encode(n)),
        None => "<span></span>".to_string(),
    };
    Some(page(&title(&dir, name), &format!(
        "<nav>{BACK}<a href=\"/l/{s}\">{}</a><a class=\"end\" href=\"/edit/{s}/{}\" data-t=\"Edit\">Edit</a></nav><article>{}</article><nav class=\"pager\">{}{}</nav>",
        escape(subject), encode(name), render(&text),
        link(i.checked_sub(1).and_then(|j| all.get(j)), "Previous"),
        link(all.get(i + 1), "Next"),
    )))
}

pub fn editor(lessons: &Path, subject: &str, name: &str) -> Option<Vec<u8>> {
    let dir = lessons.join(subject);
    if !dir.is_dir() {
        return None;
    }
    let text = if name.is_empty() { "# Lesson title\n\n".to_string() } else { fs::read_to_string(dir.join(name)).ok()? };
    let inserts: String = ["Law", "Note", "Example", "Warning", "Code", "Math", "Table", "SVG"]
        .iter()
        .map(|k| format!("<button data-insert=\"{k}\" data-t=\"{k}\">{k}</button>"))
        .collect();
    let delete = if name.is_empty() { "" } else { "<button class=\"danger\" data-action=\"delete-lesson\" data-t=\"Delete\">Delete</button>" };
    Some(page("Editor", &format!(
        "<nav>{BACK}<a href=\"/l/{}\">{}</a></nav><div id=\"editor\" data-subject=\"{}\" data-name=\"{}\">\
         <p class=\"tools\">{inserts}<label class=\"button\"><span data-t=\"Image\">Image</span><input type=\"file\" id=\"image\" accept=\"image/*,.svg,.xml\" hidden></label></p>\
         <textarea id=\"text\" dir=\"auto\" spellcheck=\"false\">\n{}</textarea>\
         <p class=\"tools\"><button class=\"primary\" data-action=\"save\" data-t=\"Save\">Save</button><button data-action=\"preview\" data-t=\"Preview\">Preview</button>{delete}</p></div><article id=\"preview\"></article>",
        encode(subject), escape(subject), escape(subject), escape(name), escape(&text)
    )))
}

pub fn search(lessons: &Path, query: &str) -> Vec<u8> {
    let needle = query.trim().to_lowercase();
    let mut items = String::new();
    for subject in list(lessons, true).iter().filter(|_| !needle.is_empty()) {
        let dir = lessons.join(subject);
        for name in list(&dir, false) {
            let text = fs::read_to_string(dir.join(&name)).unwrap_or_default();
            let line = text.lines().find(|l| l.to_lowercase().contains(&needle));
            if line.is_some() || name.to_lowercase().contains(&needle) {
                items += &format!(
                    "<a class=\"card\" href=\"/l/{}/{}\"><b>{}</b><small>{}</small><span dir=\"auto\">{}</span></a>",
                    encode(subject), encode(&name), escape(&title(&dir, &name)), escape(subject),
                    escape(&line.unwrap_or("").chars().take(100).collect::<String>()),
                );
            }
        }
    }
    if items.is_empty() {
        items = "<p data-t=\"No results.\">No results.</p>".into();
    }
    page("Search", &format!("<nav>{BACK}</nav>{SEARCH}{items}"))
}

pub fn config(text: &str) -> Vec<u8> {
    page("Config", &format!(
        "<nav>{BACK}<a href=\"/settings\" data-t=\"Settings\">Settings</a></nav><h1>learn-center.lua</h1>\
         <textarea id=\"config\" class=\"code\" spellcheck=\"false\" dir=\"ltr\">\n{}</textarea>\
         <p class=\"tools\"><button id=\"apply\" class=\"primary\" data-t=\"Save\">Save</button></p><pre id=\"status\"></pre>",
        escape(text)
    ))
}
