//! `atom.xml`: an Atom feed of the posts, newest first, with each post's full text.

use crate::config::Config;
use crate::content::{Page, Section};
use crate::sitemap::escape_xml;

/// The feed for `posts` and every series below it. Series parts are separate entries; the
/// entry that stands for a whole series in the posts list has no text and is left out.
pub fn atom(config: &Config, posts: &Section) -> String {
    let mut pages: Vec<&Page> = posts
        .walk()
        .into_iter()
        .flat_map(|s| s.rendered_pages())
        .filter(|p| p.date.is_some())
        .collect();
    pages.sort_by(|a, b| b.date.cmp(&a.date).then(a.permalink.cmp(&b.permalink)));

    let site = config.url("");
    let feed_url = config.url("atom.xml");
    let updated = pages
        .iter()
        .filter_map(|p| p.updated.as_ref().or(p.date.as_ref()))
        .max()
        .map(|d| rfc3339(d))
        .unwrap_or_else(|| "1970-01-01T00:00:00+00:00".into());

    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str("<feed xmlns=\"http://www.w3.org/2005/Atom\" xml:lang=\"en\">\n");
    tag(&mut out, 1, "title", &config.title);
    if let Some(d) = &config.description {
        tag(&mut out, 1, "subtitle", d);
    }
    out.push_str(&format!(
        "  <link rel=\"self\" type=\"application/atom+xml\" href=\"{}\"/>\n",
        escape_xml(&feed_url)
    ));
    out.push_str(&format!(
        "  <link rel=\"alternate\" type=\"text/html\" href=\"{}\"/>\n",
        escape_xml(&site)
    ));
    tag(&mut out, 1, "id", &site);
    tag(&mut out, 1, "updated", &updated);
    if let Some(author) = &config.author {
        out.push_str("  <author>\n");
        tag(&mut out, 2, "name", author);
        tag(&mut out, 2, "uri", &site);
        out.push_str("  </author>\n");
    }
    for page in pages {
        let date = page.date.as_deref().unwrap_or_default();
        out.push_str("  <entry>\n");
        tag(&mut out, 2, "title", &page.title);
        out.push_str(&format!(
            "    <link rel=\"alternate\" type=\"text/html\" href=\"{}\"/>\n",
            escape_xml(&page.permalink)
        ));
        tag(&mut out, 2, "id", &page.permalink);
        tag(&mut out, 2, "published", &rfc3339(date));
        tag(
            &mut out,
            2,
            "updated",
            &rfc3339(page.updated.as_deref().unwrap_or(date)),
        );
        if let Some(d) = &page.description {
            tag(&mut out, 2, "summary", d);
        }
        out.push_str("    <content type=\"html\">");
        out.push_str(&escape_xml(&absolute_links(
            &page.content,
            &page.permalink,
            &config.base_url,
        )));
        out.push_str("</content>\n  </entry>\n");
    }
    out.push_str("</feed>\n");
    out
}

fn tag(out: &mut String, indent: usize, name: &str, text: &str) {
    out.push_str(&"  ".repeat(indent));
    out.push_str(&format!("<{name}>{}</{name}>\n", escape_xml(text)));
}

/// Atom needs a full timestamp: `2025-03-30` becomes `2025-03-30T00:00:00+00:00`.
fn rfc3339(date: &str) -> String {
    if date.len() == 10 {
        format!("{date}T00:00:00+00:00")
    } else {
        date.to_string()
    }
}

/// Feed readers show posts away from the site, so relative `src` and `href` values become
/// absolute: `img.png` on `/posts/a/` is `https://site/posts/a/img.png`, `/about` is
/// `https://site/about`. Full URLs, `mailto:` and `#anchor` links stay as they are.
fn absolute_links(html: &str, page_permalink: &str, base_url: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let next = ["src=\"", "href=\""]
            .iter()
            .filter_map(|attr| rest.find(attr).map(|i| (i, attr.len())))
            .min();
        let Some((i, len)) = next else {
            out.push_str(rest);
            return out;
        };
        out.push_str(&rest[..i + len]);
        rest = &rest[i + len..];
        let end = rest.find('"').unwrap_or(rest.len());
        let value = &rest[..end];
        let base = base_url.trim_end_matches('/');
        if value.starts_with("//") || value.starts_with('#') || value.contains(':') {
            out.push_str(value);
        } else if let Some(path) = value.strip_prefix('/') {
            out.push_str(&format!("{base}/{path}"));
        } else {
            out.push_str(page_permalink.trim_end_matches('/'));
            out.push('/');
            out.push_str(value.trim_start_matches("./"));
        }
        rest = &rest[end..];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site() -> (Config, Section) {
        // Tests run in parallel: each call gets its own folder so none deletes another's.
        static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("goroji-feed-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let files = [
            ("_index.md", "+++\ntitle = \"Home\"\n+++\n"),
            (
                "posts/_index.md",
                "+++\ntitle = \"Posts\"\nsort_by = \"date\"\n+++\n",
            ),
            (
                "posts/old.md",
                "+++\ntitle = \"Old & <new>\"\ndate = \"2026-01-01\"\ndescription = \"About old\"\n+++\n![x](img.png) [about](/about) [web](https://e.com) [mail](mailto:a@b.c) [top](#top)\n",
            ),
            (
                "posts/new.md",
                "+++\ntitle = \"New\"\ndate = \"2026-03-01\"\nupdated = \"2026-04-01\"\n+++\nHello\n",
            ),
            (
                "posts/s/_index.md",
                "+++\ntitle = \"Series\"\nseries = true\n+++\n",
            ),
            (
                "posts/s/a.md",
                "+++\ntitle = \"Part A\"\nweight = 1\ndate = \"2026-02-01\"\n+++\nA\n",
            ),
        ];
        for (path, text) in files {
            let file = dir.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        let mut site = crate::content::load(&dir, "https://x.com/").unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        // The feed uses rendered HTML; stand in for the markdown step.
        site.walk_mut(&mut |s| {
            for p in s.all_pages_mut() {
                p.content = if p.raw_content.contains("img.png") {
                    "<img src=\"img.png\"><a href=\"/about\">a</a><a href=\"https://e.com\">w</a><a href=\"mailto:a@b.c\">m</a><a href=\"#top\">t</a>".into()
                } else {
                    format!("<p>{}</p>", p.raw_content.trim())
                };
            }
        });
        let config: Config = toml::from_str(
            "base_url = \"https://x.com/\"\ntitle = \"X\"\nauthor = \"Me\"\ndescription = \"D\"\n",
        )
        .unwrap();
        let posts = site
            .subsections
            .into_iter()
            .find(|s| s.relative_path == "posts/_index.md")
            .unwrap();
        (config, posts)
    }

    #[test]
    fn entries_are_newest_first_with_series_parts() {
        let (config, posts) = site();
        let xml = atom(&config, &posts);
        let titles: Vec<&str> = xml
            .match_indices("<entry>\n    <title>")
            .map(|(i, m)| {
                let s = &xml[i + m.len()..];
                &s[..s.find("</title>").unwrap()]
            })
            .collect();
        assert_eq!(titles, ["New", "Part A", "Old &amp; &lt;new&gt;"]);
        assert!(!xml.contains("<title>Series</title>"), "{xml}");
        assert!(xml.contains("<updated>2026-04-01T00:00:00+00:00</updated>\n  <author>"));
        assert!(xml.contains("<published>2026-03-01T00:00:00+00:00</published>"));
        assert!(xml.contains("<summary>About old</summary>"));
        assert!(xml.contains("<name>Me</name>"));
        assert!(xml.contains("href=\"https://x.com/atom.xml\""));
    }

    #[test]
    fn links_in_posts_become_absolute() {
        let html = absolute_links(
            "<img src=\"img.png\"><img src=\"./b.png\"><a href=\"/about\">a</a><a href=\"https://e.com\">w</a><a href=\"mailto:a@b.c\">m</a><a href=\"#top\">t</a>",
            "https://x.com/posts/a/",
            "https://x.com/",
        );
        assert_eq!(
            html,
            "<img src=\"https://x.com/posts/a/img.png\"><img src=\"https://x.com/posts/a/b.png\"><a href=\"https://x.com/about\">a</a><a href=\"https://e.com\">w</a><a href=\"mailto:a@b.c\">m</a><a href=\"#top\">t</a>"
        );
        let (config, posts) = site();
        assert!(atom(&config, &posts).contains("src=&quot;https://x.com/posts/old/img.png&quot;"));
    }

    #[test]
    fn dates_get_a_time() {
        assert_eq!(rfc3339("2025-03-30"), "2025-03-30T00:00:00+00:00");
        assert_eq!(rfc3339("2025-03-30T10:00:00Z"), "2025-03-30T10:00:00Z");
    }
}
