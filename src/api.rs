//! Actions that change the library.
use crate::{library::*, util::*};
use std::{fs, path::Path, time::{SystemTime, UNIX_EPOCH}};

type Outcome = Result<String, String>;

fn io(e: std::io::Error) -> String {
    e.to_string()
}

/// `name.ext`, then `name-2.ext`, and so on, until the file does not exist.
fn unused(dir: &Path, name: &str) -> String {
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let mut out = name.to_string();
    let mut i = 2;
    while dir.join(&out).exists() {
        out = format!("{stem}-{i}.{ext}");
        i += 1;
    }
    out
}

pub fn handle(root: &Path, action: &str, args: &dyn Fn(&str) -> String, body: &[u8]) -> Outcome {
    if action == "preview" {
        return Ok(render(&String::from_utf8_lossy(body)));
    }
    if action == "config" {
        let text = std::str::from_utf8(body).map_err(|_| "Not valid UTF-8.")?;
        crate::config::evaluate(text).map_err(|e| e.to_string())?;
        fs::write(root.join("learn-center.lua"), text).map_err(io)?;
        return Ok(String::new());
    }
    let (s, n) = (args("s"), args("n"));
    if !safe(&s) || (!n.is_empty() && !safe(&n)) {
        return Err("That name is not allowed.".into());
    }
    let lessons = root.join("lessons");
    let dir = lessons.join(&s);
    match action {
        "rename-subject" => {
            let to = args("to");
            if !safe(&to) || lessons.join(&to).exists() {
                return Err("That name is not allowed or already exists.".into());
            }
            fs::rename(&dir, lessons.join(&to)).map_err(io)?;
            Ok(format!("/l/{}", encode(&to)))
        }
        "rename-lesson" => {
            let title = args("to").replace(['\r', '\n'], " ");
            let text = fs::read_to_string(dir.join(&n)).map_err(io)?;
            let mut lines: Vec<String> = text.trim_start_matches('\u{feff}').lines().map(str::to_string).collect();
            match lines.iter().position(|l| l.starts_with("# ")) {
                Some(i) => lines[i] = format!("# {title}"),
                None => lines.insert(0, format!("# {title}\n")),
            }
            fs::write(dir.join(&n), lines.join("\n") + "\n").map_err(io)?;
            Ok(String::new())
        }
        "move" => reorder(&dir, &n, args("to") == "up"),
        "subject" => {
            fs::create_dir(&dir).map_err(io)?;
            Ok(format!("/l/{}", encode(&s)))
        }
        "save" => {
            let text = std::str::from_utf8(body).map_err(|_| "The lesson is not valid UTF-8.")?;
            let name = if n.is_empty() {
                let slug: String = heading(text).unwrap_or("lesson").chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).take(40).collect();
                unused(&dir, &format!("{:02}-{slug}.md", list(&dir, false).len() + 1))
            } else if args("new") == "1" {
                unused(&dir, &n)
            } else {
                n
            };
            if !name.ends_with(".md") {
                return Err("Lessons must be .md files.".into());
            }
            // Write to a temporary file first so a failed save keeps the old lesson.
            let tmp = dir.join(".saving");
            fs::write(&tmp, body).map_err(io)?;
            fs::rename(&tmp, dir.join(&name)).map_err(io)?;
            Ok(format!("/l/{}/{}", encode(&s), encode(&name)))
        }
        "image" => {
            let lower = n.to_ascii_lowercase();
            if ![".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg"].iter().any(|x| lower.ends_with(x)) {
                return Err("Unsupported image type.".into());
            }
            let images = dir.join("images");
            if !dir.is_dir() {
                return Err("Subject not found.".into());
            }
            fs::create_dir_all(&images).map_err(io)?;
            let name = unused(&images, &n);
            fs::write(images.join(&name), body).map_err(io)?;
            Ok(format!("images/{}", encode(&name)))
        }
        "delete" => {
            // Deleted items are moved to lessons/.trash, not erased.
            let trash = lessons.join(".trash");
            fs::create_dir_all(&trash).map_err(io)?;
            let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
            let (from, label) = if n.is_empty() { (dir, s.clone()) } else { (dir.join(&n), n.clone()) };
            fs::rename(from, trash.join(format!("{stamp}-{label}"))).map_err(io)?;
            Ok(if n.is_empty() { "/".into() } else { format!("/l/{}", encode(&s)) })
        }
        _ => Err("Unknown action.".into()),
    }
}

/// Swaps a lesson with its neighbor and renumbers the files.
/// Returns one `old<TAB>new` line for each renamed lesson.
fn reorder(dir: &Path, name: &str, up: bool) -> Outcome {
    let old = list(dir, false);
    let i = old.iter().position(|n| n == name).ok_or("Lesson not found.")?;
    let j = if up { i.saturating_sub(1) } else { (i + 1).min(old.len() - 1) };
    let mut order = old.clone();
    order.swap(i, j);
    let new: Vec<String> = order
        .iter()
        .enumerate()
        .map(|(k, n)| {
            let rest = n.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches('-');
            let rest = if rest == "md" || rest == ".md" { "lesson.md" } else { rest };
            format!("{:02}-{rest}", k + 1)
        })
        .collect();
    // Two passes, so that no file is overwritten on the way.
    for (k, n) in order.iter().enumerate() {
        fs::rename(dir.join(n), dir.join(format!(".move-{k}"))).map_err(io)?;
    }
    for (k, n) in new.iter().enumerate() {
        fs::rename(dir.join(format!(".move-{k}")), dir.join(n)).map_err(io)?;
    }
    Ok(order.iter().zip(&new).map(|(a, b)| format!("{}\t{}", encode(a), encode(b))).collect::<Vec<_>>().join("\n"))
}
