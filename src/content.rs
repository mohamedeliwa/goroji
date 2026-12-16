//! Loads `content/` into a tree of sections and pages.
//!
//! Layout rules (the same as Zola's):
//! - a folder with an `_index.md` is a section; its URL is the folder path;
//! - any other `.md` file is a page; its URL is `<section>/<slug of file name>/`;
//! - other files are assets, copied next to the section's output.
//!
//! A section whose `_index.md` sets `series = true` is a series: its pages are numbered parts
//! (ordered by `weight`), and its parent lists the whole series as a single entry.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::Result;

/// Front matter shared by sections and pages (the `+++` TOML header).
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct FrontMatter {
    pub title: Option<String>,
    pub description: Option<String>,
    pub date: Option<toml::Value>,
    pub updated: Option<toml::Value>,
    pub weight: Option<i64>,
    pub draft: bool,
    pub template: Option<String>,
    pub extra: toml::Table,
    // Section-only keys.
    pub sort_by: Option<String>,
    pub paginate_by: Option<usize>,
    pub insert_anchor_links: Option<String>,
    /// `false` keeps the section's pages out of the output (they are data for the section).
    pub render_pages: Option<bool>,
    /// Makes the section a series of numbered parts.
    pub series: bool,
}

/// A link to another page, for previous/next navigation.
#[derive(Debug, Clone, Serialize)]
pub struct Link {
    pub title: String,
    pub permalink: String,
    pub part: usize,
}

/// Where a page sits in its series.
#[derive(Debug, Clone, Serialize)]
pub struct SeriesPart {
    /// Title of the series.
    pub title: String,
    /// Permalink of the series page.
    pub permalink: String,
    /// 1-based part number.
    pub part: usize,
    /// Number of parts in the series.
    pub total: usize,
    pub previous: Option<Link>,
    pub next: Option<Link>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TocEntry {
    pub level: u32,
    pub id: String,
    pub permalink: String,
    pub title: String,
    pub children: Vec<TocEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Page {
    /// Path of the source file relative to `content/`, with `/` separators.
    pub relative_path: String,
    pub slug: String,
    /// URL path, e.g. `/posts/my-post/`.
    pub path: String,
    pub permalink: String,
    pub title: String,
    pub description: Option<String>,
    pub date: Option<String>,
    pub updated: Option<String>,
    pub weight: Option<i64>,
    pub draft: bool,
    #[serde(skip)]
    pub template: Option<String>,
    pub extra: toml::Table,
    #[serde(skip)]
    pub raw_content: String,
    /// Rendered HTML (filled in by the markdown step).
    pub content: String,
    pub summary: Option<String>,
    pub toc: Vec<TocEntry>,
    pub word_count: usize,
    pub reading_time: usize,
    /// For a page folder (`posts/my-post/index.md`): the other files in the folder, copied
    /// next to the page so `![](diagram.png)` works. Each entry is (source file, path relative
    /// to the page folder).
    #[serde(skip)]
    pub assets: Vec<(PathBuf, PathBuf)>,
    /// Set on the parts of a series.
    pub series: Option<SeriesPart>,
    /// Set on the entry that stands for a whole series in its parent's list: the number of
    /// parts. Such an entry links to the series page and has no page of its own.
    pub series_parts: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Section {
    pub relative_path: String,
    pub path: String,
    pub permalink: String,
    pub title: String,
    pub description: Option<String>,
    #[serde(skip)]
    pub template: Option<String>,
    pub extra: toml::Table,
    #[serde(skip)]
    pub raw_content: String,
    pub content: String,
    /// Sortable pages in display order. Pages that can't be sorted (no date or weight) are left
    /// out of this list but still rendered.
    pub pages: Vec<Page>,
    #[serde(skip)]
    pub unsorted_pages: Vec<Page>,
    #[serde(skip)]
    pub subsections: Vec<Section>,
    #[serde(skip)]
    pub paginate_by: Option<usize>,
    #[serde(skip)]
    pub insert_anchor_links: bool,
    #[serde(skip)]
    pub render_pages: bool,
    /// Files other than markdown in this folder, copied to the section's output folder.
    #[serde(skip)]
    pub assets: Vec<PathBuf>,
    /// This section is a series (`series = true`).
    pub is_series: bool,
}

impl Section {
    /// Every page that gets its own output file: sorted and unsorted, but not the entries that
    /// stand for a series (the series is rendered as a section).
    pub fn rendered_pages(&self) -> impl Iterator<Item = &Page> {
        self.pages
            .iter()
            .chain(&self.unsorted_pages)
            .filter(|p| self.render_pages && p.series_parts.is_none())
    }

    pub fn all_pages_mut(&mut self) -> impl Iterator<Item = &mut Page> {
        self.pages.iter_mut().chain(self.unsorted_pages.iter_mut())
    }

    /// This section and all sections below it.
    pub fn walk(&self) -> Vec<&Section> {
        let mut out = vec![self];
        for s in &self.subsections {
            out.extend(s.walk());
        }
        out
    }

    pub fn walk_mut(&mut self, f: &mut impl FnMut(&mut Section)) {
        f(self);
        for s in &mut self.subsections {
            s.walk_mut(f);
        }
    }
}

/// Splits a document into its `+++` TOML front matter and the markdown body.
pub fn split_front_matter(text: &str) -> Result<(FrontMatter, String)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let normalized = text.replace("\r\n", "\n");
    let rest = normalized
        .strip_prefix("+++\n")
        .ok_or("missing `+++` front matter at the top of the file")?;
    let end = rest
        .find("\n+++")
        .ok_or("front matter is not closed with `+++`")?;
    let front: FrontMatter = toml::from_str(&rest[..end])?;
    let body = rest[end + 4..].trim_start_matches('\n').to_string();
    Ok((front, body))
}

/// Zola-compatible slug: lowercase ASCII, other characters become `-`.
pub fn slugify(s: &str) -> String {
    slug::slugify(s)
}

fn value_to_date(v: &toml::Value) -> String {
    match v {
        toml::Value::String(s) => s.clone(),
        other => other.to_string().trim_matches('"').to_string(),
    }
}

/// Loads the whole content tree. Drafts are skipped.
pub fn load(content_dir: &Path, base_url: &str) -> Result<Section> {
    load_section(content_dir, content_dir, base_url)
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

fn load_section(root: &Path, dir: &Path, base_url: &str) -> Result<Section> {
    let index = dir.join("_index.md");
    let text =
        std::fs::read_to_string(&index).map_err(|e| format!("reading {}: {e}", index.display()))?;
    let (front, body) =
        split_front_matter(&text).map_err(|e| format!("{}: {e}", index.display()))?;

    let dir_rel = rel(root, dir);
    let path = if dir_rel.is_empty() {
        "/".to_string()
    } else {
        format!(
            "/{}/",
            dir_rel
                .split('/')
                .map(slugify)
                .collect::<Vec<_>>()
                .join("/")
        )
    };
    let permalink = join_url(base_url, &path);

    let mut section = Section {
        relative_path: rel(root, &index),
        path: path.clone(),
        permalink,
        title: front.title.clone().unwrap_or_default(),
        description: front.description.clone(),
        template: front
            .template
            .clone()
            .or_else(|| front.series.then(|| "series.html".to_string())),
        extra: front.extra.clone(),
        raw_content: body,
        content: String::new(),
        pages: Vec::new(),
        unsorted_pages: Vec::new(),
        subsections: Vec::new(),
        paginate_by: front.paginate_by.filter(|n| *n > 0),
        // Series parts are posts, so their headings get anchor links unless turned off.
        insert_anchor_links: match front.insert_anchor_links.as_deref() {
            Some(value) => value == "heading",
            None => front.series,
        },
        render_pages: front.render_pages.unwrap_or(true),
        assets: Vec::new(),
        is_series: front.series,
    };

    let mut entries: Vec<_> = std::fs::read_dir(dir)?.collect::<std::io::Result<_>>()?;
    entries.sort_by_key(|e| e.file_name());
    let mut pages = Vec::new();
    for entry in entries {
        let p = entry.path();
        if p.is_dir() {
            if p.join("_index.md").exists() {
                let sub = load_section(root, &p, base_url)?;
                if sub.is_series {
                    pages.push(series_entry(&sub, &p)?);
                }
                section.subsections.push(sub);
            } else if p.join("index.md").exists() {
                // A page folder: the page plus its images and other files.
                if let Some(mut page) = load_page(root, &p.join("index.md"), &path, base_url)? {
                    page.assets = crate::assets::files(&p)?
                        .into_iter()
                        .filter_map(|f| {
                            let relative = f.strip_prefix(&p).ok()?.to_path_buf();
                            (relative != Path::new("index.md")).then_some((f, relative))
                        })
                        .collect();
                    pages.push(page);
                }
            }
            continue;
        }
        if p.file_name().is_some_and(|n| n == "_index.md") {
            continue;
        }
        if p.extension().is_some_and(|e| e == "md") {
            if let Some(page) = load_page(root, &p, &path, base_url)? {
                pages.push(page);
            }
        } else {
            section.assets.push(p);
        }
    }

    // A series is ordered by part number (`weight`) unless it says otherwise.
    let sort_by = front
        .sort_by
        .as_deref()
        .or(front.series.then_some("weight"));
    match sort_by {
        Some("date") => {
            let (mut sorted, unsorted): (Vec<_>, Vec<_>) =
                pages.into_iter().partition(|p| p.date.is_some());
            // Newest first; ties broken by path for a stable order.
            sorted.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.path.cmp(&a.path)));
            section.pages = sorted;
            section.unsorted_pages = unsorted;
        }
        Some("weight") => {
            let (mut sorted, unsorted): (Vec<_>, Vec<_>) =
                pages.into_iter().partition(|p| p.weight.is_some());
            sorted.sort_by(|a, b| a.weight.cmp(&b.weight).then_with(|| a.path.cmp(&b.path)));
            section.pages = sorted;
            section.unsorted_pages = unsorted;
        }
        _ => {
            pages.sort_by(|a, b| a.path.cmp(&b.path));
            section.pages = pages;
        }
    }
    if section.is_series {
        if let Some(part) = section.unsorted_pages.first() {
            return Err(format!(
                "{}: a series part needs a `weight` (its part number)",
                part.relative_path
            )
            .into());
        }
        link_parts(&mut section);
    }
    Ok(section)
}

/// Numbers the parts of a series and links each one to its neighbours.
fn link_parts(section: &mut Section) {
    let total = section.pages.len();
    let links: Vec<Link> = section
        .pages
        .iter()
        .enumerate()
        .map(|(i, p)| Link {
            title: p.title.clone(),
            permalink: p.permalink.clone(),
            part: i + 1,
        })
        .collect();
    for (i, page) in section.pages.iter_mut().enumerate() {
        page.series = Some(SeriesPart {
            title: section.title.clone(),
            permalink: section.permalink.clone(),
            part: i + 1,
            total,
            previous: i.checked_sub(1).map(|j| links[j].clone()),
            next: links.get(i + 1).cloned(),
        });
    }
}

/// The entry that stands for a whole series in its parent's list. It's dated by its newest
/// part, so adding a part moves the series back to the top of a date-sorted list.
fn series_entry(series: &Section, dir: &Path) -> Result<Page> {
    let index = dir.join("_index.md");
    let (front, _) = split_front_matter(&std::fs::read_to_string(&index)?)
        .map_err(|e| format!("{}: {e}", index.display()))?;
    Ok(Page {
        relative_path: series.relative_path.clone(),
        slug: series
            .path
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_string(),
        path: series.path.clone(),
        permalink: series.permalink.clone(),
        title: series.title.clone(),
        description: series.description.clone(),
        date: series.pages.iter().filter_map(|p| p.date.clone()).max(),
        updated: None,
        weight: front.weight,
        draft: false,
        template: None,
        extra: series.extra.clone(),
        raw_content: String::new(),
        content: String::new(),
        summary: None,
        toc: Vec::new(),
        word_count: 0,
        reading_time: 0,
        assets: Vec::new(),
        series: None,
        series_parts: Some(series.pages.len()),
    })
}

fn load_page(root: &Path, file: &Path, section_path: &str, base_url: &str) -> Result<Option<Page>> {
    let text = std::fs::read_to_string(file)?;
    let (front, body) =
        split_front_matter(&text).map_err(|e| format!("{}: {e}", file.display()))?;
    if front.draft {
        return Ok(None);
    }
    // `posts/my-post.md` and `posts/my-post/index.md` are both `/posts/my-post/`.
    let name_source = if file.file_name().is_some_and(|n| n == "index.md") {
        file.parent().unwrap_or(file)
    } else {
        file
    };
    let stem = name_source
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy();
    let slug = slugify(&stem);
    let path = format!("{section_path}{slug}/");
    Ok(Some(Page {
        relative_path: rel(root, file),
        permalink: join_url(base_url, &path),
        slug,
        path,
        title: front.title.unwrap_or_default(),
        description: front.description,
        date: front.date.as_ref().map(value_to_date),
        updated: front.updated.as_ref().map(value_to_date),
        weight: front.weight,
        draft: front.draft,
        template: front.template,
        extra: front.extra,
        raw_content: body,
        content: String::new(),
        summary: None,
        toc: Vec::new(),
        word_count: 0,
        reading_time: 0,
        assets: Vec::new(),
        series: None,
        series_parts: None,
    }))
}

pub fn join_url(base_url: &str, path: &str) -> String {
    format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes `files` (path, contents) under a fresh temp folder and returns it.
    fn content_tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("goroji-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files {
            let file = dir.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        dir
    }

    fn series_site(test: &str, part_two_weight: &str) -> PathBuf {
        content_tree(
            test,
            &[
                ("_index.md", "+++\ntitle = \"Home\"\n+++\n"),
                (
                    "posts/_index.md",
                    "+++\ntitle = \"Posts\"\nsort_by = \"date\"\n+++\n",
                ),
                (
                    "posts/old.md",
                    "+++\ntitle = \"Old post\"\ndate = \"2026-01-01\"\n+++\n",
                ),
                (
                    "posts/new.md",
                    "+++\ntitle = \"New post\"\ndate = \"2026-02-15\"\n+++\n",
                ),
                (
                    "posts/db/_index.md",
                    "+++\ntitle = \"Build a DB\"\nseries = true\n+++\nIntro.\n",
                ),
                (
                    "posts/db/setup.md",
                    "+++\ntitle = \"Setup\"\nweight = 1\ndate = \"2026-01-10\"\n+++\n",
                ),
                (
                    "posts/db/storage.md",
                    &format!(
                        "+++\ntitle = \"Storage\"\n{part_two_weight}date = \"2026-03-01\"\n+++\n"
                    ),
                ),
                (
                    "posts/db/indexes.md",
                    "+++\ntitle = \"Indexes\"\nweight = 3\ndate = \"2026-02-01\"\n+++\n",
                ),
            ],
        )
    }

    #[test]
    fn series_is_one_entry_dated_by_its_newest_part() {
        let dir = series_site("entry", "weight = 2\n");
        let site = load(&dir, "https://x.com/").unwrap();
        let posts = &site.subsections[0];
        let titles: Vec<_> = posts.pages.iter().map(|p| p.title.as_str()).collect();
        assert_eq!(titles, ["Build a DB", "New post", "Old post"]);
        let entry = &posts.pages[0];
        assert_eq!(entry.series_parts, Some(3));
        assert_eq!(entry.date.as_deref(), Some("2026-03-01"));
        assert_eq!(entry.permalink, "https://x.com/posts/db/");
        // The entry links to the series page; it is not a page of its own.
        assert!(posts.rendered_pages().all(|p| p.series_parts.is_none()));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn series_parts_are_numbered_and_linked_in_weight_order() {
        let dir = series_site("parts", "weight = 2\n");
        let site = load(&dir, "https://x.com/").unwrap();
        let series = &site.subsections[0].subsections[0];
        assert!(series.is_series);
        assert_eq!(series.template.as_deref(), Some("series.html"));
        assert!(series.insert_anchor_links);
        let parts: Vec<_> = series
            .pages
            .iter()
            .map(|p| p.series.as_ref().unwrap())
            .collect();
        assert_eq!(
            series
                .pages
                .iter()
                .map(|p| p.title.as_str())
                .collect::<Vec<_>>(),
            ["Setup", "Storage", "Indexes"]
        );
        assert_eq!((parts[1].part, parts[1].total), (2, 3));
        assert_eq!(parts[1].title, "Build a DB");
        assert_eq!(parts[1].permalink, "https://x.com/posts/db/");
        assert!(parts[0].previous.is_none());
        assert_eq!(parts[0].next.as_ref().unwrap().title, "Storage");
        assert_eq!(parts[1].previous.as_ref().unwrap().part, 1);
        assert_eq!(
            parts[1].next.as_ref().unwrap().permalink,
            "https://x.com/posts/db/indexes/"
        );
        assert!(parts[2].next.is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn series_part_without_weight_is_an_error() {
        let dir = series_site("no-weight", "");
        let err = load(&dir, "https://x.com/").unwrap_err().to_string();
        assert!(err.contains("posts/db/storage.md"), "{err}");
        assert!(err.contains("weight"), "{err}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn splits_front_matter() {
        let (front, body) =
            split_front_matter("+++\ntitle = \"Hi\"\nweight = 2\n+++\n\nBody text\n").unwrap();
        assert_eq!(front.title.as_deref(), Some("Hi"));
        assert_eq!(front.weight, Some(2));
        assert_eq!(body, "Body text\n");
    }

    #[test]
    fn splits_front_matter_with_crlf() {
        let (front, body) = split_front_matter("+++\r\ntitle = \"Hi\"\r\n+++\r\nX").unwrap();
        assert_eq!(front.title.as_deref(), Some("Hi"));
        assert_eq!(body, "X");
    }

    #[test]
    fn rejects_missing_front_matter() {
        assert!(split_front_matter("# Just markdown").is_err());
    }

    #[test]
    fn slugs_match_zola_for_existing_files() {
        for (input, expected) in [
            ("how_to_use_sqlx_with_tauri", "how-to-use-sqlx-with-tauri"),
            ("todo_grpc", "todo-grpc"),
            ("fortifymd", "fortifymd"),
            (
                "bachelor_of_medicine_and_surgery",
                "bachelor-of-medicine-and-surgery",
            ),
            ("Defining the Schema", "defining-the-schema"),
            ("3. Create Required Files", "3-create-required-files"),
        ] {
            assert_eq!(slugify(input), expected);
        }
    }

    #[test]
    fn dates_accept_strings_and_toml_dates() {
        let (front, _) = split_front_matter("+++\ndate = 2025-03-30\n+++\n").unwrap();
        assert_eq!(value_to_date(front.date.as_ref().unwrap()), "2025-03-30");
        let (front, _) = split_front_matter("+++\ndate = \"2025-03-30\"\n+++\n").unwrap();
        assert_eq!(value_to_date(front.date.as_ref().unwrap()), "2025-03-30");
    }
}
