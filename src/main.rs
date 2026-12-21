//! Builds goroji.com: markdown in `content/`, templates in `templates/`, styles in `sass/`,
//! files in `static/`, all written as a static site to `public/`.
//!
//! Usage:
//!   goroji [build] [--base-url URL] [--output DIR]
//!   goroji serve [--port 1111] [--bind 127.0.0.1] [--base-url URL] [--output DIR]
//!   goroji private-resume     the résumé PDF with private/contact.toml's details, into private/

mod assets;
mod config;
mod content;
mod feed;
mod highlight;
mod markdown;
mod render;
mod resume;
mod serve;
mod sitemap;

use std::path::{Path, PathBuf};
use std::time::Instant;

use config::Config;
use content::Section;
use highlight::Highlighter;
use render::Renderer;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

struct Options {
    command: String,
    base_url: Option<String>,
    output: PathBuf,
    port: u16,
    bind: String,
}

fn parse_args() -> Result<Options> {
    let mut opts = Options {
        command: "build".into(),
        base_url: None,
        output: PathBuf::from("public"),
        port: 1111,
        bind: "127.0.0.1".into(),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "build" | "serve" | "private-resume" => opts.command = arg,
            "-p" | "--port" => {
                opts.port = args
                    .next()
                    .and_then(|p| p.parse().ok())
                    .ok_or("--port needs a number")?
            }
            "--bind" => opts.bind = args.next().ok_or("--bind needs an address")?,
            "-u" | "--base-url" => {
                opts.base_url = Some(args.next().ok_or("--base-url needs a URL")?)
            }
            "-o" | "--output" => opts.output = args.next().ok_or("--output needs a folder")?.into(),
            "-h" | "--help" => {
                println!("usage: goroji [build] [--base-url URL] [--output DIR]");
                println!(
                    "       goroji serve [--port 1111] [--bind 127.0.0.1] [--base-url URL] [--output DIR]"
                );
                println!("       goroji private-resume");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument `{other}` (try --help)").into()),
        }
    }
    Ok(opts)
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let opts = parse_args()?;
    match opts.command.as_str() {
        "build" => {
            let start = Instant::now();
            let pages = build(Path::new("."), &opts.output, opts.base_url.as_deref())?;
            println!(
                "Built {pages} pages into {} in {} ms",
                opts.output.display(),
                start.elapsed().as_millis()
            );
            Ok(())
        }
        "serve" => serve::serve(
            Path::new("."),
            &opts.output,
            &opts.bind,
            opts.port,
            opts.base_url.as_deref(),
        ),
        "private-resume" => {
            let path = resume::build_private(Path::new("."))?;
            println!("Wrote {}", path.display());
            Ok(())
        }
        _ => unreachable!(),
    }
}

/// Builds the site in `root` into `out`. Returns the number of HTML pages written.
pub fn build(root: &Path, out: &Path, base_url: Option<&str>) -> Result<usize> {
    let mut config = Config::load(&root.join("config.toml"))?;
    if let Some(url) = base_url {
        config.base_url = url.to_string();
    }

    let theme_paths: Vec<PathBuf> = config
        .highlighting
        .extra_themes
        .iter()
        .map(|p| root.join(p))
        .collect();
    let highlighter = Highlighter::new(&config.highlighting.theme, &theme_paths)?;

    let mut site = content::load(&root.join("content"), &config.base_url)?;
    render_markdown(&mut site, &highlighter)?;
    let pdfs = resume::build(root, &mut site, &config)?;

    let renderer = Renderer::new(&root.join("templates"), &config, &site)?;

    if out.exists() {
        std::fs::remove_dir_all(out).map_err(|e| format!("clearing {}: {e}", out.display()))?;
    }
    std::fs::create_dir_all(out)?;

    let mut written = 0;
    let mut entries = Vec::new();
    for section in site.walk() {
        for o in renderer.section(section)? {
            if !o.path.contains("/page/1/") {
                entries.push(sitemap::Entry {
                    permalink: content::join_url(&config.base_url, &o.path),
                    updated: None,
                });
            }
            write_html(out, &o.path, &o.html)?;
            written += 1;
        }
        for page in section.rendered_pages() {
            let o = renderer.page(page)?;
            write_html(out, &o.path, &o.html)?;
            for (source, relative) in &page.assets {
                let dest = out.join(page.path.trim_matches('/')).join(relative);
                assets::write(&dest, &std::fs::read(source)?)?;
            }
            entries.push(sitemap::Entry {
                permalink: page.permalink.clone(),
                updated: page.updated.clone().or_else(|| page.date.clone()),
            });
            written += 1;
        }
        // Colocated files (images next to the markdown) go to the section's folder.
        let section_out = out.join(section.path.trim_matches('/'));
        for asset in &section.assets {
            let dest = section_out.join(asset.file_name().unwrap_or_default());
            assets::write(&dest, &std::fs::read(asset)?)?;
        }
    }
    for pdf in &pdfs {
        assets::write(&out.join(pdf.path.trim_start_matches('/')), &pdf.bytes)?;
    }
    assets::write(&out.join("404.html"), renderer.not_found()?.as_bytes())?;
    assets::write(
        &out.join("sitemap.xml"),
        sitemap::sitemap(entries).as_bytes(),
    )?;
    assets::write(&out.join("robots.txt"), sitemap::robots(&config).as_bytes())?;
    if let Some(posts) = site
        .walk()
        .into_iter()
        .find(|s| s.relative_path == "posts/_index.md")
    {
        assets::write(&out.join("atom.xml"), feed::atom(&config, posts).as_bytes())?;
    }

    assets::compile_sass(&root.join("sass"), out)?;
    assets::copy_dir(&root.join("static"), out)?;
    Ok(written + 1)
}

fn render_markdown(site: &mut Section, highlighter: &Highlighter) -> Result<()> {
    let mut error = None;
    site.walk_mut(&mut |section| {
        let anchors = section.insert_anchor_links;
        let r = markdown::render(
            &section.raw_content,
            &markdown::Context {
                highlighter,
                permalink: &section.permalink,
                heading_anchors: false,
            },
        );
        section.content = r.body;
        for page in section.all_pages_mut() {
            let r = markdown::render(
                &page.raw_content,
                &markdown::Context {
                    highlighter,
                    permalink: &page.permalink,
                    heading_anchors: anchors,
                },
            );
            page.content = r.body;
            page.summary = r.summary;
            page.toc = r.toc;
            page.word_count = r.word_count;
            page.reading_time = r.reading_time;
        }
        if section.title.is_empty() && error.is_none() && section.path != "/" {
            error = Some(format!("{}: section has no title", section.relative_path));
        }
    });
    match error {
        Some(e) => Err(e.into()),
        None => Ok(()),
    }
}

fn write_html(out: &Path, url_path: &str, html: &str) -> Result<()> {
    let dir = out.join(url_path.trim_matches('/'));
    assets::write(&dir.join("index.html"), html.as_bytes())
}
