//! learn-Center: a local, offline lesson library.
mod api;
mod config;
mod library;
mod pages;
mod util;

use std::{fs, io::Read, path::{Path, PathBuf}};
use tiny_http::{Header, Method, Request, Response, Server};
use util::decode;

const HTML: &str = "text/html; charset=utf-8";
const TEXT: &str = "text/plain; charset=utf-8";
const LIMIT: u64 = 10 * 1024 * 1024;

fn main() {
    let root = std::env::current_dir().expect("no working directory");
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let server = match Server::http(format!("127.0.0.1:{port}")) {
        Ok(s) => s,
        Err(e) => return eprintln!("Could not start on port {port}: {e}"),
    };
    println!("learn-Center is running at http://localhost:{port}  (Ctrl+C to stop)");
    for mut request in server.incoming_requests() {
        let (status, mime, body) = respond(&root, &mut request);
        let mut response = Response::from_data(body).with_status_code(status);
        for (k, v) in [
            ("Content-Type", mime),
            ("Content-Security-Policy", "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:"),
            ("X-Content-Type-Options", "nosniff"),
        ] {
            response.add_header(Header::from_bytes(k, v).expect("static header"));
        }
        let _ = request.respond(response);
    }
}

fn header<'a>(request: &'a Request, name: &'static str) -> &'a str {
    request.headers().iter().find(|h| h.field.equiv(name)).map_or("", |h| h.value.as_str())
}

fn respond(root: &Path, request: &mut Request) -> (u16, &'static str, Vec<u8>) {
    // Only answer to local host names (blocks DNS rebinding).
    let host = header(request, "Host");
    if !(host.starts_with("localhost") || host.starts_with("127.0.0.1")) {
        return (403, TEXT, b"Forbidden".to_vec());
    }
    let full = request.url().to_string();
    let (path, query) = full.split_once('?').unwrap_or((full.as_str(), ""));
    let args = |key: &str| {
        query.split('&').filter_map(|p| p.split_once('=')).find(|p| p.0 == key).map_or(String::new(), |p| decode(&p.1.replace('+', " ")))
    };
    if *request.method() == Method::Post {
        // Other websites cannot send this custom header without permission.
        if header(request, "X-Learn-Center").is_empty() {
            return (403, TEXT, b"Forbidden".to_vec());
        }
        let mut body = Vec::new();
        if request.as_reader().take(LIMIT + 1).read_to_end(&mut body).is_err() || body.len() as u64 > LIMIT {
            return (413, TEXT, b"The file is too large (10 MB limit).".to_vec());
        }
        return match api::handle(root, path.trim_start_matches("/api/"), &args, &body) {
            Ok(out) => (200, TEXT, out.into_bytes()),
            Err(e) => (400, TEXT, e.into_bytes()),
        };
    }
    let found = if path == "/search" { Some((HTML, pages::search(&root.join("lessons"), &args("q")))) } else { route(root, path) };
    match found {
        Some((mime, body)) => (200, mime, body),
        None => (404, HTML, pages::page("Not found", "<p data-t=\"Page not found.\">Page not found.</p><a href=\"/\" data-t=\"Library\">Library</a>")),
    }
}

fn route(root: &Path, url: &str) -> Option<(&'static str, Vec<u8>)> {
    let parts: Vec<String> = url.split('/').filter(|p| !p.is_empty()).map(decode).collect();
    if !parts.iter().all(|p| util::safe(p)) {
        return None;
    }
    let p: Vec<&str> = parts.iter().map(String::as_str).collect();
    let lessons = root.join("lessons");
    let html = |b| (HTML, b);
    match p.as_slice() {
        [] => Some(html(pages::home(&lessons))),
        ["settings"] => Some(html(pages::page("Settings", "<nav><a href=\"/\" data-t=\"Library\">Library</a></nav><h1 data-t=\"Settings\">Settings</h1><div data-panel=\"all\"></div>"))),
        ["fonts"] => Some((TEXT, library_fonts(root).into_bytes())),
        ["files", s] => Some((TEXT, files(&lessons.join(s)).into_bytes())),
        ["raw", s, n] if n.ends_with(".md") => fs::read(lessons.join(s).join(n)).ok().map(|b| (TEXT, b)),
        ["config.js"] => Some(("text/javascript; charset=utf-8", config::script(root).into_bytes())),
        ["config"] => Some(html(pages::config(&config::file(root)))),
        ["static", rest @ ..] => file(join(root.join("static"), rest)),
        ["edit", s] => pages::editor(&lessons, s, "").map(html),
        ["edit", s, n] => pages::editor(&lessons, s, n).map(html),
        ["l", s] => pages::subject(&lessons, s).map(html),
        ["l", s, n] if n.ends_with(".md") => pages::lesson(&lessons, s, n).map(html),
        ["l", rest @ ..] => file(join(lessons, rest)),
        _ => None,
    }
}

/// Lessons and images of one subject, used for exporting.
fn files(dir: &Path) -> String {
    let mut out = library::list(dir, false);
    for e in fs::read_dir(dir.join("images")).into_iter().flatten().flatten() {
        if let Ok(name) = e.file_name().into_string() {
            out.push(format!("images/{name}"));
        }
    }
    out.join("\n")
}

/// Fonts the user added to static/fonts/custom.
fn library_fonts(root: &Path) -> String {
    fs::read_dir(root.join("static/fonts/custom"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| [".ttf", ".otf", ".woff", ".woff2"].iter().any(|x| n.ends_with(x)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn join(mut base: PathBuf, parts: &[&str]) -> PathBuf {
    base.extend(parts);
    base
}

fn file(path: PathBuf) -> Option<(&'static str, Vec<u8>)> {
    let mime = match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        _ => return None,
    };
    Some((mime, fs::read(path).ok()?))
}
