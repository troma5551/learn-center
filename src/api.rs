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
    let (s, n) = (args("s"), args("n"));
    if !safe(&s) || (!n.is_empty() && !safe(&n)) {
        return Err("That name is not allowed.".into());
    }
    let lessons = root.join("lessons");
    let dir = lessons.join(&s);
    match action {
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
