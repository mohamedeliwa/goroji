//! The résumé PDF. The About section (`template = "about.html"`) is also typeset with Typst
//! from `templates/resume.typ` into `<section>/<name>-resume.pdf`, so the page and the PDF
//! come from the same entries.
//!
//! The template gets its data as `data.json`. Entry bodies are passed as blocks of styled
//! text runs, never as Typst markup, so nothing in the markdown needs escaping.

use std::path::{Path, PathBuf};

use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use serde::Serialize;
use typst_as_lib::TypstEngine;
use typst_layout::PagedDocument;

use crate::Result;
use crate::config::Config;
use crate::content::{Page, Section, slugify};

/// A finished PDF: its URL path (e.g. `/about/jane-doe-resume.pdf`) and bytes.
pub struct Pdf {
    pub path: String,
    pub bytes: Vec<u8>,
}

#[derive(Serialize, Debug)]
struct Resume {
    name: String,
    headline: String,
    summary: Vec<Block>,
    contact: Vec<Contact>,
    experience: Vec<Entry>,
    projects: Vec<Entry>,
    skills: Vec<SkillGroup>,
    education: Vec<Entry>,
    activities: Vec<Entry>,
}

/// A contact line in the header. An empty `url` is shown as plain text (a place, say).
#[derive(Serialize, Debug, PartialEq)]
struct Contact {
    label: String,
    url: String,
}

#[derive(Serialize, Debug)]
struct SkillGroup {
    group: String,
    items: String,
}

#[derive(Serialize, Debug)]
struct Entry {
    title: String,
    subtitle: String,
    dates: String,
    place: String,
    /// Where the title links to; empty for no link.
    url: String,
    /// A job's technologies, shown in a line of their own; empty for other entries.
    tech: String,
    body: Vec<Block>,
}

/// A paragraph or a bulleted list.
#[derive(Serialize, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Block {
    Para { runs: Vec<Run> },
    List { items: Vec<Vec<Run>> },
}

/// Text with one style.
#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Run {
    pub text: String,
    pub strong: bool,
    pub emph: bool,
    pub link: Option<String>,
}

/// The file name of the PDF for `name`, e.g. `jane-doe-resume.pdf`.
pub fn file_name(name: &str) -> String {
    format!("{}-resume.pdf", slugify(name))
}

/// Builds the PDF for every résumé section in `site` and sets `extra.resume_pdf` on it to the
/// PDF's URL, for the page's download button.
pub fn build(root: &Path, site: &mut Section, config: &Config) -> Result<Vec<Pdf>> {
    let mut pdfs = Vec::new();
    let mut error = None;
    site.walk_mut(&mut |section| {
        if error.is_some() || section.template.as_deref() != Some("about.html") {
            return;
        }
        let path = format!("{}{}", section.path, file_name(&name_of(section)));
        match typeset(root, &resume(section, contact(config))) {
            Ok(bytes) => {
                section.extra.insert(
                    "resume_pdf".into(),
                    crate::content::join_url(&config.base_url, &path).into(),
                );
                pdfs.push(Pdf { path, bytes });
            }
            Err(e) => error = Some(format!("résumé PDF for {}: {e}", section.relative_path)),
        }
    });
    match error {
        Some(e) => Err(e.into()),
        None => Ok(pdfs),
    }
}

/// Personal details for the private copy of the PDF, read from `private/contact.toml`.
#[derive(serde::Deserialize, Default)]
struct Private {
    email: Option<String>,
    phone: Option<String>,
    location: Option<String>,
}

/// Builds the private copy of the résumé PDF: the site's PDF, but with the personal email,
/// phone and place from `private/contact.toml` in its header. It is written into `private/`,
/// which git ignores, and never into the site. Returns the file's path.
pub fn build_private(root: &Path) -> Result<PathBuf> {
    let file = root.join("private/contact.toml");
    let text = std::fs::read_to_string(&file).map_err(|e| {
        format!(
            "reading {}: {e}\nCreate it with your email and phone (see docs/adding-content.md).",
            file.display()
        )
    })?;
    let private: Private = toml::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?;
    let config = Config::load(&root.join("config.toml"))?;
    let site = crate::content::load(&root.join("content"), &config.base_url)?;
    let section = site
        .walk()
        .into_iter()
        .find(|s| s.template.as_deref() == Some("about.html"))
        .ok_or("no résumé section (template = \"about.html\") in content/")?;
    let bytes = typeset(root, &resume(section, private_contact(&config, &private)))?;
    let out = root.join("private").join(file_name(&name_of(section)));
    std::fs::write(&out, bytes).map_err(|e| format!("writing {}: {e}", out.display()))?;
    Ok(out)
}

/// The private header: email, phone and place first, then the site and socials. The
/// personal email replaces the public one.
fn private_contact(config: &Config, private: &Private) -> Vec<Contact> {
    let given = |v: &Option<String>| {
        v.as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
    };
    let mut out = Vec::new();
    let email = given(&private.email);
    if let Some(e) = &email {
        out.push(Contact {
            label: e.clone(),
            url: format!("mailto:{e}"),
        });
    }
    if let Some(p) = given(&private.phone) {
        let digits: String = p
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '+')
            .collect();
        out.push(Contact {
            label: p,
            url: format!("tel:{digits}"),
        });
    }
    out.extend(
        contact(config)
            .into_iter()
            .filter(|c| email.is_none() || !c.url.starts_with("mailto:")),
    );
    if let Some(l) = given(&private.location) {
        out.push(Contact {
            label: l,
            url: String::new(),
        });
    }
    out
}

/// The name on the résumé: `extra.name`, else the section's title.
fn name_of(section: &Section) -> String {
    let n = str_of(&section.extra, "name");
    if n.is_empty() {
        section.title.clone()
    } else {
        n
    }
}

fn str_of(table: &toml::Table, key: &str) -> String {
    table
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn dates(page: &Page) -> String {
    let from = str_of(&page.extra, "from");
    let to = str_of(&page.extra, "to");
    match (from.is_empty(), to.is_empty()) {
        (false, false) => format!("{from} – {to}"),
        (false, true) => from,
        _ => to,
    }
}

/// The entries of `kind` (`extra.type`) that go into the PDF, in page order.
fn entries<'a>(section: &'a Section, kind: &str) -> impl Iterator<Item = &'a Page> {
    let kind = kind.to_string();
    section.pages.iter().filter(move |p| {
        str_of(&p.extra, "type") == kind
            && p.extra.get("pdf").and_then(|v| v.as_bool()) != Some(false)
    })
}

fn resume(section: &Section, contact: Vec<Contact>) -> Resume {
    let summary = match section.extra.get("summary").and_then(|v| v.as_str()) {
        Some(s) => blocks(s),
        None => blocks(&section.raw_content).into_iter().take(1).collect(),
    };
    let experience = entries(section, "Professional Experience")
        .map(|p| {
            let kind = str_of(&p.extra, "employment_type");
            let place = str_of(&p.extra, "place");
            Entry {
                title: str_of(&p.extra, "role"),
                subtitle: str_of(&p.extra, "company"),
                dates: dates(p),
                place: [place, kind]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · "),
                url: String::new(),
                tech: str_of(&p.extra, "tech"),
                body: blocks(&p.raw_content),
            }
        })
        .collect();
    // Same order as the page. School names are long, so they go on the line under the title.
    let mut education: Vec<Entry> = entries(section, "Education")
        .map(|p| Entry {
            title: str_of(&p.extra, "certificate"),
            subtitle: String::new(),
            dates: dates(p),
            place: [str_of(&p.extra, "school"), str_of(&p.extra, "place")]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(", "),
            url: String::new(),
            tech: String::new(),
            body: blocks(&p.raw_content),
        })
        .collect();
    education.reverse();
    let projects = entries(section, "Projects")
        .map(|p| Entry {
            title: str_of(&p.extra, "name"),
            subtitle: String::new(),
            dates: str_of(&p.extra, "tech"),
            place: String::new(),
            url: str_of(&p.extra, "url"),
            tech: String::new(),
            body: blocks(&p.raw_content),
        })
        .collect();
    let activities = entries(section, "Activities")
        .map(|p| Entry {
            title: str_of(&p.extra, "role"),
            subtitle: str_of(&p.extra, "org"),
            dates: dates(p),
            place: str_of(&p.extra, "place"),
            url: String::new(),
            tech: String::new(),
            body: blocks(&p.raw_content),
        })
        .collect();
    let skills = entries(section, "Skills")
        .flat_map(|p| {
            p.extra
                .get("skills")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default()
        })
        .filter_map(|v| {
            let t = v.as_table()?;
            Some(SkillGroup {
                group: str_of(t, "group"),
                items: str_of(t, "items"),
            })
        })
        .collect();
    Resume {
        name: name_of(section),
        headline: str_of(&section.extra, "headline"),
        summary,
        contact,
        experience,
        projects,
        skills,
        education,
        activities,
    }
}

/// Email, the site itself, then the other socials from `config.extra.socials`.
fn contact(config: &Config) -> Vec<Contact> {
    let strip = |url: &str| {
        url.trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_start_matches("www.")
            .trim_end_matches('/')
            .to_string()
    };
    let socials: Vec<(String, String)> = config
        .extra
        .get("socials")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|s| s.get("url")?.as_str().map(|u| (u.to_string(), strip(u))))
        .collect();
    let mut out: Vec<Contact> = socials
        .iter()
        .filter(|(url, _)| url.starts_with("mailto:"))
        .map(|(url, _)| Contact {
            label: url.trim_start_matches("mailto:").to_string(),
            url: url.clone(),
        })
        .collect();
    out.push(Contact {
        label: strip(&config.base_url),
        url: config.base_url.clone(),
    });
    out.extend(
        socials
            .into_iter()
            .filter(|(url, _)| !url.starts_with("mailto:"))
            .map(|(url, label)| Contact { label, url }),
    );
    out
}

/// Turns markdown into paragraphs and lists of styled runs. Inline HTML is dropped.
pub fn blocks(markdown: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut runs: Vec<Run> = Vec::new();
    let mut items: Vec<Vec<Run>> = Vec::new();
    let (mut strong, mut emph, mut item_depth) = (0, 0, 0);
    let mut link: Option<String> = None;
    for event in Parser::new_ext(markdown, crate::markdown::options()) {
        match event {
            Event::Start(Tag::Strong) => strong += 1,
            Event::End(TagEnd::Strong) => strong -= 1,
            Event::Start(Tag::Emphasis) => emph += 1,
            Event::End(TagEnd::Emphasis) => emph -= 1,
            Event::Start(Tag::Link { dest_url, .. }) => link = Some(dest_url.to_string()),
            Event::End(TagEnd::Link) => link = None,
            Event::Start(Tag::Item) => {
                // A nested list continues the parent item's text.
                if item_depth > 0 && !runs.is_empty() {
                    items.push(trim(std::mem::take(&mut runs)));
                }
                item_depth += 1;
            }
            Event::End(TagEnd::Item) => {
                item_depth -= 1;
                if !runs.is_empty() {
                    items.push(trim(std::mem::take(&mut runs)));
                }
            }
            Event::End(TagEnd::List(_)) if item_depth == 0 => {
                if !items.is_empty() {
                    out.push(Block::List {
                        items: std::mem::take(&mut items),
                    });
                }
            }
            Event::End(TagEnd::Paragraph) if item_depth > 0 => {
                push(&mut runs, " ", false, false, &None);
            }
            Event::End(TagEnd::Paragraph | TagEnd::Heading(_)) => {
                let r = trim(std::mem::take(&mut runs));
                if !r.is_empty() {
                    out.push(Block::Para { runs: r });
                }
            }
            Event::Text(t) | Event::Code(t) => push(&mut runs, &t, strong > 0, emph > 0, &link),
            Event::SoftBreak | Event::HardBreak => push(&mut runs, " ", false, false, &None),
            _ => {}
        }
    }
    out
}

fn push(runs: &mut Vec<Run>, text: &str, strong: bool, emph: bool, link: &Option<String>) {
    if let Some(last) = runs.last_mut()
        && last.strong == strong
        && last.emph == emph
        && &last.link == link
    {
        last.text.push_str(text);
        return;
    }
    runs.push(Run {
        text: text.to_string(),
        strong,
        emph,
        link: link.clone(),
    });
}

/// Removes whitespace at both ends of a run list, and runs left empty.
fn trim(mut runs: Vec<Run>) -> Vec<Run> {
    if let Some(first) = runs.first_mut() {
        first.text = first.text.trim_start().to_string();
    }
    if let Some(last) = runs.last_mut() {
        last.text = last.text.trim_end().to_string();
    }
    runs.retain(|r| !r.text.is_empty());
    runs
}

/// Font files for the PDF: everything in `pdf-fonts/`, plus the site's Space Grotesk.
fn font_files(root: &Path) -> Result<Vec<PathBuf>> {
    fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
        if !dir.is_dir() {
            return Ok(());
        }
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                collect(&path, out)?;
            } else if matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("ttf" | "otf")
            ) {
                out.push(path);
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    collect(&root.join("pdf-fonts"), &mut files)?;
    collect(&root.join("static/fonts/SpaceGrotesk"), &mut files)?;
    files.sort();
    Ok(files)
}

fn typeset(root: &Path, resume: &Resume) -> Result<Vec<u8>> {
    let template_path = root.join("templates/resume.typ");
    let template = std::fs::read_to_string(&template_path)
        .map_err(|e| format!("reading {}: {e}", template_path.display()))?;
    let fonts = font_files(root)?
        .into_iter()
        .map(|p| std::fs::read(p).map(typst::foundations::Bytes::new))
        .collect::<std::io::Result<Vec<_>>>()?;
    let data = serde_json::to_vec(resume)?;
    let engine = TypstEngine::builder()
        .main_file(template)
        .fonts(fonts)
        .with_static_file_resolver([("data.json", data)])
        .build();
    let doc: PagedDocument = engine.compile().output.map_err(|e| e.to_string())?;
    let pdf = typst_pdf::pdf(&doc, &Default::default())
        .map_err(|e| format!("{:?}", e.iter().map(|d| &d.message).collect::<Vec<_>>()))?;
    Ok(pdf)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str) -> Run {
        Run {
            text: text.into(),
            strong: false,
            emph: false,
            link: None,
        }
    }

    #[test]
    fn entries_follow_page_order_and_respect_pdf_false() {
        let dir = std::env::temp_dir().join(format!("goroji-resume-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let files = [
            ("_index.md", "+++\ntitle = \"Home\"\n+++\n"),
            (
                "about/_index.md",
                "+++\ntitle = \"CV\"\ntemplate = \"about.html\"\nsort_by = \"weight\"\n[extra]\nname = \"Jane Doe\"\n+++\nFirst paragraph.\n\nSecond.\n",
            ),
            (
                "about/b.md",
                "+++\nweight = 2\n[extra]\ntype = \"Professional Experience\"\ncompany = \"B\"\nfrom = \"2020\"\n+++\n- did b\n",
            ),
            (
                "about/a.md",
                "+++\nweight = 1\n[extra]\ntype = \"Professional Experience\"\ncompany = \"A\"\nfrom = \"2021\"\nto = \"now\"\ntech = \"Rust · SQL\"\n+++\n",
            ),
            (
                "about/hidden.md",
                "+++\nweight = 3\n[extra]\ntype = \"Professional Experience\"\ncompany = \"Hidden\"\npdf = false\n+++\n",
            ),
        ];
        for (path, text) in files {
            let file = dir.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        let site = crate::content::load(&dir, "https://x.com/").unwrap();
        let config: Config = toml::from_str(
            "base_url = \"https://x.com/\"\ntitle = \"X\"\n[extra]\nsocials = [{ url = \"https://github.com/jane\" }, { url = \"mailto:j@x.com\" }]\n",
        )
        .unwrap();
        let r = resume(&site.subsections[0], contact(&config));
        assert_eq!(r.name, "Jane Doe");
        let companies: Vec<_> = r.experience.iter().map(|e| e.subtitle.as_str()).collect();
        assert_eq!(companies, ["A", "B"]);
        assert_eq!(r.experience[0].dates, "2021 – now");
        assert_eq!(r.experience[1].dates, "2020");
        assert_eq!(r.experience[0].tech, "Rust · SQL");
        assert_eq!(r.experience[1].tech, "");
        assert_eq!(
            r.summary,
            vec![Block::Para {
                runs: vec![run("First paragraph.")]
            }]
        );
        let labels: Vec<_> = r.contact.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(labels, ["j@x.com", "x.com", "github.com/jane"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn private_contact_puts_personal_details_first() {
        let config: Config = toml::from_str(
            "base_url = \"https://x.com/\"\ntitle = \"X\"\n[extra]\nsocials = [{ url = \"https://github.com/jane\" }, { url = \"mailto:j@x.com\" }]\n",
        )
        .unwrap();
        let private = Private {
            email: Some("jane@mail.com".into()),
            phone: Some("+20 100 000 0000".into()),
            location: Some("Cairo, Egypt".into()),
        };
        let c = private_contact(&config, &private);
        let labels: Vec<_> = c.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "jane@mail.com",
                "+20 100 000 0000",
                "x.com",
                "github.com/jane",
                "Cairo, Egypt"
            ]
        );
        assert_eq!(c[1].url, "tel:+201000000000");
        assert_eq!(c[4].url, "");
        // Without a private email, the public one stays.
        let c = private_contact(&config, &Private::default());
        assert_eq!(c[0].label, "j@x.com");
    }

    #[test]
    fn file_name_uses_the_name() {
        assert_eq!(file_name("Jane Doe"), "jane-doe-resume.pdf");
    }

    #[test]
    fn markdown_becomes_lists_and_styled_runs() {
        let b = blocks(
            "Intro with a [link](https://x.com).\n\n- Improved **PostgreSQL tables**\n  for speed.\n- Second",
        );
        assert_eq!(b.len(), 2);
        let Block::Para { runs } = &b[0] else {
            panic!()
        };
        assert_eq!(runs[1].text, "link");
        assert_eq!(runs[1].link.as_deref(), Some("https://x.com"));
        let Block::List { items } = &b[1] else {
            panic!()
        };
        assert_eq!(items.len(), 2);
        assert_eq!(items[0][1].text, "PostgreSQL tables");
        assert!(items[0][1].strong);
        assert_eq!(items[0][2], run(" for speed."));
        assert_eq!(items[1], vec![run("Second")]);
    }

    #[test]
    fn typst_syntax_is_plain_text() {
        let b = blocks("Costs $5 #tag @me *a* _b_ <c> // not a comment");
        let Block::Para { runs } = &b[0] else {
            panic!()
        };
        let text: String = runs.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(text, "Costs $5 #tag @me a b  // not a comment");
    }

    #[test]
    fn inline_html_is_dropped() {
        let b = blocks("Projects such as <a href=\"https://c.io\">Cosdata</a>.");
        let Block::Para { runs } = &b[0] else {
            panic!()
        };
        let text: String = runs.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(text, "Projects such as Cosdata.");
    }
}
