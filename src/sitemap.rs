//! `sitemap.xml` and `robots.txt`, in the same format Zola writes, and the XML escaping the
//! feed shares.

use crate::config::Config;

pub struct Entry {
    pub permalink: String,
    pub updated: Option<String>,
}

pub fn sitemap(mut entries: Vec<Entry>) -> String {
    entries.sort_by(|a, b| a.permalink.cmp(&b.permalink));
    entries.dedup_by(|a, b| a.permalink == b.permalink);
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">",
    );
    for e in entries {
        out.push_str("\n    <url>\n        <loc>");
        out.push_str(&escape_xml(&e.permalink));
        out.push_str("</loc>");
        if let Some(updated) = e.updated {
            out.push_str("\n        <lastmod>");
            out.push_str(&escape_xml(&updated));
            out.push_str("</lastmod>");
        }
        out.push_str("\n    </url>");
    }
    out.push_str("\n</urlset>\n");
    out
}

pub fn robots(config: &Config) -> String {
    format!(
        "User-agent: *\nDisallow:\nAllow: /\nSitemap: {}\n",
        config.url("sitemap.xml")
    )
}

pub(crate) fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sitemap_is_sorted_and_has_lastmod() {
        let xml = sitemap(vec![
            Entry {
                permalink: "https://x.com/b/".into(),
                updated: None,
            },
            Entry {
                permalink: "https://x.com/a/".into(),
                updated: Some("2025-01-02".into()),
            },
        ]);
        let a = xml.find("/a/").unwrap();
        assert!(a < xml.find("/b/").unwrap());
        assert!(xml.contains("<lastmod>2025-01-02</lastmod>"));
    }
}
