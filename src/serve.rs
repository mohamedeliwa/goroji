//! `serve`: builds the site, serves it over HTTP, and rebuilds when a source file changes.
//!
//! Uses only the standard library. Changes are found by checking file timestamps every
//! 300 ms, which also works inside Docker, where file-change events from a Windows host
//! don't arrive. Open pages reload themselves: they ask `/__reload?since=N`, and the server
//! holds that request open until the build number differs from N (or 25 s pass), so there is
//! only one waiting request per page instead of a steady stream.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime};

use crate::Result;

const WATCHED: [&str; 7] = [
    "content",
    "templates",
    "sass",
    "static",
    "pdf-fonts",
    "highlight_themes",
    "config.toml",
];

const RELOAD_SCRIPT: &str = "<script>(function(){var v=null;function wait(){\
fetch('/__reload'+(v===null?'':'?since='+v)).then(function(r){return r.text()}).then(function(t){\
if(v!==null&&t!==v){location.reload();return}v=t;wait()}).catch(function(){setTimeout(wait,2000)})}\
wait()})();</script>";

/// How long a `/__reload` request waits for a new build before answering anyway.
const RELOAD_WAIT: Duration = Duration::from_secs(25);

/// `base_url` is the address pages link to; it defaults to `http://127.0.0.1:<port>`. To open
/// the site from another device, pass this computer's network address instead.
pub fn serve(root: &Path, out: &Path, bind: &str, port: u16, base_url: Option<&str>) -> Result<()> {
    let base_url = base_url
        .map(|u| u.trim_end_matches('/').to_string())
        .unwrap_or_else(|| format!("http://127.0.0.1:{port}"));
    rebuild(root, out, &base_url);

    let build_number = Arc::new(AtomicU64::new(1));
    {
        let (root, out, build_number) =
            (root.to_path_buf(), out.to_path_buf(), build_number.clone());
        let base_url = base_url.clone();
        std::thread::spawn(move || {
            let mut last = fingerprint(&root);
            loop {
                std::thread::sleep(Duration::from_millis(300));
                let now = fingerprint(&root);
                if now != last {
                    last = now;
                    rebuild(&root, &out, &base_url);
                    build_number.fetch_add(1, Ordering::SeqCst);
                }
            }
        });
    }

    let listener =
        TcpListener::bind((bind, port)).map_err(|e| format!("listening on {bind}:{port}: {e}"))?;
    println!("Serving on {base_url} (Ctrl+C to stop)");
    for stream in listener.incoming().flatten() {
        let (out, build_number) = (out.to_path_buf(), build_number.clone());
        std::thread::spawn(move || {
            let _ = handle(stream, &out, &build_number);
        });
    }
    Ok(())
}

/// Builds into a side folder and swaps it in only on success, so a broken template or
/// front matter keeps the last good build on screen; the error shows here until the next save.
fn rebuild(root: &Path, out: &Path, base_url: &str) {
    let start = Instant::now();
    let staging = out.with_file_name(format!(
        "{}.building",
        out.file_name().unwrap_or_default().to_string_lossy()
    ));
    let result = crate::build(root, &staging, Some(base_url)).and_then(|n| {
        if out.exists() {
            std::fs::remove_dir_all(out)?;
        }
        std::fs::rename(&staging, out)?;
        Ok(n)
    });
    match result {
        Ok(n) => println!("Built {n} pages in {} ms", start.elapsed().as_millis()),
        Err(e) => {
            let _ = std::fs::remove_dir_all(&staging);
            eprintln!("error: {e}");
        }
    }
}

/// Changes whenever a watched file is added, removed, or saved.
fn fingerprint(root: &Path) -> (usize, Option<SystemTime>) {
    let mut count = 0;
    let mut newest = None;
    let mut stack: Vec<PathBuf> = WATCHED.iter().map(|w| root.join(w)).collect();
    while let Some(p) = stack.pop() {
        let Ok(meta) = std::fs::metadata(&p) else {
            continue;
        };
        if meta.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&p) {
                stack.extend(entries.flatten().map(|e| e.path()));
            }
        } else {
            count += 1;
            newest = newest.max(meta.modified().ok());
        }
    }
    (count, newest)
}

fn handle(mut stream: TcpStream, out: &Path, build_number: &AtomicU64) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut request_line = String::new();
    let mut reader = BufReader::new(stream.try_clone()?);
    reader.read_line(&mut request_line)?;
    // Read and drop the headers.
    let mut line = String::new();
    while reader.read_line(&mut line)? > 2 {
        line.clear();
    }

    let mut parts = request_line.split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or("/"));
    if method != "GET" && method != "HEAD" {
        return respond(
            &mut stream,
            "405 Method Not Allowed",
            "text/plain",
            b"method not allowed",
            method,
        );
    }
    let path = target.split(['?', '#']).next().unwrap_or("/");
    if path == "/__reload" {
        // `?since=N`: wait until the build number is no longer N.
        let since: Option<u64> = target
            .split_once("since=")
            .and_then(|(_, n)| n.split('&').next()?.parse().ok());
        let deadline = Instant::now() + RELOAD_WAIT;
        while since == Some(build_number.load(Ordering::SeqCst)) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(200));
        }
        let n = build_number.load(Ordering::SeqCst).to_string();
        return respond(&mut stream, "200 OK", "text/plain", n.as_bytes(), method);
    }

    match resolve(out, path) {
        Some(file) => {
            let body = std::fs::read(&file)?;
            let mime = content_type(&file);
            let body = if mime.starts_with("text/html") {
                inject(body)
            } else {
                body
            };
            respond(&mut stream, "200 OK", mime, &body, method)
        }
        None => {
            let body =
                std::fs::read(out.join("404.html")).unwrap_or_else(|_| b"not found".to_vec());
            respond(
                &mut stream,
                "404 Not Found",
                "text/html; charset=utf-8",
                &inject(body),
                method,
            )
        }
    }
}

/// Maps a URL path to a file in `out`: `/posts/` to `posts/index.html`. Rejects `..`.
fn resolve(out: &Path, url_path: &str) -> Option<PathBuf> {
    let decoded = percent_decode(url_path);
    let mut file = out.to_path_buf();
    for segment in decoded.split('/').filter(|s| !s.is_empty()) {
        if segment == ".." || segment.contains('\\') {
            return None;
        }
        file.push(segment);
    }
    if file.is_dir() {
        file.push("index.html");
    }
    file.is_file().then_some(file)
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(b) = s
                .get(i + 1..i + 3)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn inject(body: Vec<u8>) -> Vec<u8> {
    let html = String::from_utf8_lossy(&body);
    match html.rfind("</body>") {
        Some(i) => format!("{}{RELOAD_SCRIPT}{}", &html[..i], &html[i..]).into_bytes(),
        None => format!("{html}{RELOAD_SCRIPT}").into_bytes(),
    }
}

fn content_type(file: &Path) -> &'static str {
    match file.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "ttf" => "font/ttf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "xml" => "application/xml",
        "txt" => "text/plain; charset=utf-8",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

fn respond(
    stream: &mut TcpStream,
    status: &str,
    mime: &str,
    body: &[u8],
    method: &str,
) -> Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    if method != "HEAD" {
        stream.write_all(body)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_rejects_parent_dirs() {
        let out = std::env::temp_dir();
        assert!(resolve(&out, "/../etc/passwd").is_none());
        assert!(resolve(&out, "/%2e%2e/etc/passwd").is_none());
    }

    #[test]
    fn injects_reload_script_before_body_end() {
        let html = String::from_utf8(inject(b"<body><p>x</p></body>".to_vec())).unwrap();
        assert!(html.ends_with(&format!("{RELOAD_SCRIPT}</body>")));
    }

    #[test]
    fn decodes_percent_escapes() {
        assert_eq!(percent_decode("/a%20b/"), "/a b/");
        assert_eq!(percent_decode("/100%"), "/100%");
    }
}
