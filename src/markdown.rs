//! Markdown to HTML, following Zola's output for the parts this site uses:
//! heading ids and anchor links, table of contents, highlighted code blocks,
//! `<!-- more -->` summaries and page-relative links.

use std::collections::HashSet;

use pulldown_cmark::{CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};

use crate::content::{TocEntry, slugify};
use crate::highlight::Highlighter;

const CONTINUE_READING: &str = "<span id=\"continue-reading\"></span>";

pub struct Rendered {
    pub body: String,
    pub summary: Option<String>,
    pub toc: Vec<TocEntry>,
    pub word_count: usize,
    pub reading_time: usize,
}

pub struct Context<'a> {
    pub highlighter: &'a Highlighter,
    /// Permalink of the page being rendered; prefixes `#anchor` and relative links.
    pub permalink: &'a str,
    /// Wrap heading text in an anchor link (`insert_anchor_links = "heading"`).
    pub heading_anchors: bool,
}

pub fn options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES
}

struct Heading {
    level: u32,
    explicit_id: Option<String>,
    classes: Vec<String>,
    content: Vec<Event<'static>>,
}

impl Heading {
    fn text(&self) -> String {
        self.content
            .iter()
            .filter_map(|e| match e {
                Event::Text(t) | Event::Code(t) => Some(t.as_ref()),
                _ => None,
            })
            .collect()
    }
}

/// Picks a unique heading id: `name`, then `name-1`, `name-2`, ...
fn unique_anchor(anchors: &HashSet<String>, name: &str) -> String {
    if !anchors.contains(name) {
        return name.to_string();
    }
    (1..)
        .map(|n| format!("{name}-{n}"))
        .find(|c| !anchors.contains(c))
        .unwrap()
}

fn escape(s: &str) -> String {
    let mut out = String::new();
    pulldown_cmark_escape(&mut out, s);
    out
}

fn pulldown_cmark_escape(out: &mut String, s: &str) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

fn is_external(link: &str) -> bool {
    let lower = link.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("www.")
}

fn has_scheme(link: &str) -> bool {
    link.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty()
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

/// Rewrites links the way Zola does: `#x` and `file.png` become absolute on the current page.
fn fix_link(link: &str, permalink: &str) -> String {
    let anchor = link.starts_with('#') && link.len() > 1;
    let relative = !link.is_empty()
        && !link.starts_with(['/', '#'])
        && !link.starts_with("..")
        && !has_scheme(link)
        && !is_external(link);
    if anchor || relative {
        format!("{permalink}{link}")
    } else {
        link.to_string()
    }
}

/// Nests flat headings into a tree (h2 under the previous h1, and so on).
fn make_toc(flat: Vec<TocEntry>) -> Vec<TocEntry> {
    fn insert(parent: &mut TocEntry, h: TocEntry) -> Result<(), TocEntry> {
        if h.level <= parent.level {
            return Err(h);
        }
        match parent.children.last_mut() {
            Some(last) if h.level > last.level => {
                if let Err(h) = insert(last, h) {
                    parent.children.push(h);
                }
            }
            _ => parent.children.push(h),
        }
        Ok(())
    }
    let mut toc: Vec<TocEntry> = Vec::new();
    for h in flat {
        match toc.last_mut() {
            Some(last) => {
                if let Err(h) = insert(last, h) {
                    toc.push(h);
                }
            }
            None => toc.push(h),
        }
    }
    toc
}

pub fn render(markdown: &str, ctx: &Context) -> Rendered {
    let events: Vec<Event> = Parser::new_ext(markdown, options()).collect();

    let mut anchors: HashSet<String> = events
        .iter()
        .filter_map(|e| match e {
            Event::Start(Tag::Heading { id: Some(id), .. }) => Some(id.to_string()),
            _ => None,
        })
        .collect();

    let mut out: Vec<Event> = Vec::with_capacity(events.len());
    let mut heading: Option<Heading> = None;
    let mut code: Option<(String, String)> = None; // (fence info, content)
    let mut toc_flat = Vec::new();
    let mut summary_index = None;

    for event in events {
        // Inside a code block: collect the text until the block ends.
        if let Some((_, content)) = code.as_mut() {
            match event {
                Event::Text(t) => content.push_str(&t),
                Event::End(TagEnd::CodeBlock) => {
                    let (info, content) = code.take().unwrap();
                    out.push(Event::Html(ctx.highlighter.render(&info, &content).into()));
                }
                _ => {}
            }
            continue;
        }

        let event = match event {
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let dest_url: CowStr = fix_link(&dest_url, ctx.permalink).into();
                Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    title,
                    id,
                })
            }
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let dest_url: CowStr = fix_link(&dest_url, ctx.permalink).into();
                Event::Start(Tag::Image {
                    link_type,
                    dest_url,
                    title,
                    id,
                })
            }
            other => other,
        };

        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                let info = match kind {
                    CodeBlockKind::Fenced(info) => info.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                code = Some((info, String::new()));
            }
            Event::Start(Tag::Heading {
                level, id, classes, ..
            }) => {
                heading = Some(Heading {
                    level: level as u32,
                    explicit_id: id.map(|x| x.to_string()),
                    classes: classes.iter().map(|c| c.to_string()).collect(),
                    content: Vec::new(),
                });
            }
            Event::End(TagEnd::Heading(_)) => {
                let h = heading.take().unwrap();
                let title = h.text();
                let id = match &h.explicit_id {
                    Some(id) => id.clone(),
                    None => {
                        let id = unique_anchor(&anchors, &slugify(&title));
                        anchors.insert(id.clone());
                        id
                    }
                };
                let class_attr = if h.classes.is_empty() {
                    String::new()
                } else {
                    format!(" class=\"{}\"", escape(&h.classes.join(" ")))
                };
                out.push(Event::Html(
                    format!("<h{} id=\"{}\"{class_attr}>", h.level, escape(&id)).into(),
                ));
                if ctx.heading_anchors {
                    out.push(Event::Html(
                        format!(
                            "<a class=\"zola-anchor\" href=\"#{id}\" aria-label=\"Anchor link for: {id}\">",
                            id = escape(&id)
                        )
                        .into(),
                    ));
                    out.extend(h.content);
                    out.push(Event::Html("</a>".into()));
                } else {
                    out.extend(h.content);
                }
                out.push(Event::Html(format!("</h{}>\n", h.level).into()));
                toc_flat.push(TocEntry {
                    level: h.level,
                    permalink: format!("{}#{}", ctx.permalink, id),
                    id,
                    title,
                    children: Vec::new(),
                });
            }
            Event::Html(html) | Event::InlineHtml(html)
                if summary_index.is_none() && is_more_marker(&html) =>
            {
                summary_index = Some(out.len());
                out.push(Event::Html(CONTINUE_READING.into()));
            }
            other => match heading.as_mut() {
                Some(h) => h.content.push(other.into_static()),
                None => out.push(other),
            },
        }
    }

    let summary = summary_index.map(|idx| {
        let mut html = String::new();
        pulldown_cmark::html::push_html(&mut html, out[..idx].iter().cloned());
        html.truncate(html.trim_end().len());
        html
    });

    let mut body = String::with_capacity(markdown.len() * 2);
    pulldown_cmark::html::push_html(&mut body, out.into_iter());

    let word_count = markdown.split_whitespace().count();
    Rendered {
        body,
        summary,
        toc: make_toc(toc_flat),
        word_count,
        reading_time: word_count.div_ceil(200).max(1),
    }
}

fn is_more_marker(html: &str) -> bool {
    let s = html.trim();
    s.strip_prefix("<!--")
        .and_then(|s| s.strip_suffix("-->"))
        .is_some_and(|inner| inner.trim().eq_ignore_ascii_case("more"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_md(md: &str, anchors: bool) -> Rendered {
        let hl = Highlighter::plain();
        render(
            md,
            &Context {
                highlighter: &hl,
                permalink: "https://x.com/p/",
                heading_anchors: anchors,
            },
        )
    }

    #[test]
    fn headings_get_unique_ids_and_anchor_links() {
        let r = render_md("## Hello World\n\n## Hello World\n", true);
        assert!(r.body.contains(
            "<h2 id=\"hello-world\"><a class=\"zola-anchor\" href=\"#hello-world\" aria-label=\"Anchor link for: hello-world\">Hello World</a></h2>"
        ));
        assert!(r.body.contains("<h2 id=\"hello-world-1\">"));
    }

    #[test]
    fn toc_nests_by_level() {
        let r = render_md("## A\n### A1\n### A2\n## B\n", false);
        assert_eq!(r.toc.len(), 2);
        assert_eq!(r.toc[0].children.len(), 2);
        assert_eq!(r.toc[0].children[1].permalink, "https://x.com/p/#a2");
        assert!(r.toc[1].children.is_empty());
    }

    #[test]
    fn summary_stops_at_more_marker() {
        let r = render_md("Intro.\n\n<!-- more -->\n\nRest.", false);
        assert_eq!(r.summary.as_deref(), Some("<p>Intro.</p>"));
        assert!(r.body.contains(CONTINUE_READING));
    }

    #[test]
    fn relative_and_anchor_links_become_absolute() {
        assert_eq!(fix_link("#top", "https://x.com/p/"), "https://x.com/p/#top");
        assert_eq!(
            fix_link("img.png", "https://x.com/p/"),
            "https://x.com/p/img.png"
        );
        assert_eq!(fix_link("https://a.b", "https://x.com/p/"), "https://a.b");
        assert_eq!(fix_link("/posts/", "https://x.com/p/"), "/posts/");
        assert_eq!(fix_link("mailto:a@b.c", "https://x.com/p/"), "mailto:a@b.c");
    }
}
