//! Renders sections and pages through the minijinja templates in `templates/`.

use std::path::Path;

use minijinja::value::{Kwargs, Serde, Value};
use minijinja::{Environment, Error, ErrorKind, UndefinedBehavior, context};
use serde::Serialize;

use crate::Result;
use crate::config::Config;
use crate::content::{Page, Section, join_url};

pub struct Renderer {
    env: Environment<'static>,
}

/// One output file: its URL path (e.g. `/posts/`) and HTML.
pub struct Output {
    pub path: String,
    pub html: String,
}

#[derive(Serialize)]
struct Paginator<'a> {
    pages: &'a [Page],
    paginate_by: usize,
    current_index: usize,
    number_pagers: usize,
    total_pages: usize,
    first: String,
    last: String,
    previous: Option<String>,
    next: Option<String>,
    base_url: String,
}

impl Renderer {
    /// `site` is the loaded content tree, for templates that call `get_section`.
    pub fn new(templates_dir: &Path, config: &Config, site: &Section) -> Result<Self> {
        let mut env = Environment::new();
        // `page.extra.foo` on pages without `foo` is falsy instead of an error.
        env.set_undefined_behavior(UndefinedBehavior::Chainable);
        load_templates(&mut env, templates_dir, templates_dir)?;

        env.add_global("config", Value::from(Serde(config)));

        let base_url = config.base_url.clone();
        env.add_function(
            "get_url",
            move |kwargs: Kwargs| -> std::result::Result<String, Error> {
                let path: String = kwargs.get("path")?;
                let trailing_slash: Option<bool> = kwargs.get("trailing_slash")?;
                kwargs.assert_all_used()?;
                if path.starts_with("http://") || path.starts_with("https://") {
                    return Ok(path);
                }
                let mut url = join_url(&base_url, &path);
                if !trailing_slash.unwrap_or(false) && url.ends_with('/') && !path.is_empty() {
                    url.pop();
                }
                Ok(url)
            },
        );
        env.add_filter("date", date_filter);

        // `get_section(path="posts/_index.md")`: any section with its sorted pages, by its
        // path under content/ (as in Zola), so a page can list another section's pages.
        let sections: std::collections::HashMap<String, Value> = site
            .walk()
            .into_iter()
            .map(|s| (s.relative_path.clone(), Value::from(Serde(s))))
            .collect();
        env.add_function(
            "get_section",
            move |kwargs: Kwargs| -> std::result::Result<Value, Error> {
                let path: String = kwargs.get("path")?;
                kwargs.assert_all_used()?;
                sections.get(&path).cloned().ok_or_else(|| {
                    Error::new(
                        ErrorKind::InvalidOperation,
                        format!("get_section: no section at `{path}` in content/"),
                    )
                })
            },
        );
        Ok(Self { env })
    }

    fn render(&self, template: &str, ctx: Value) -> Result<String> {
        let tmpl = self.env.get_template(template)?;
        tmpl.render(ctx)
            .map_err(|e| format!("rendering {template}: {}", error_chain(&e)).into())
    }

    pub fn page(&self, page: &Page) -> Result<Output> {
        let template = page.template.as_deref().unwrap_or("page.html");
        let html = self.render(
            template,
            context! { page => Serde(page), current_path => &page.path, current_url => &page.permalink, lang => "en" },
        )?;
        Ok(Output {
            path: page.path.clone(),
            html,
        })
    }

    /// Renders a section; paginated sections produce one output per pager.
    pub fn section(&self, section: &Section) -> Result<Vec<Output>> {
        let template = section
            .template
            .as_deref()
            .unwrap_or(if section.path == "/" {
                "index.html"
            } else {
                "section.html"
            });
        let base_ctx = |paginator: Option<Paginator>, path: &str, url: &str| {
            context! {
                section => Serde(section), paginator => Serde(paginator),
                current_path => path, current_url => url, lang => "en",
            }
        };

        let Some(per_page) = section.paginate_by else {
            let html = self.render(template, base_ctx(None, &section.path, &section.permalink))?;
            return Ok(vec![Output {
                path: section.path.clone(),
                html,
            }]);
        };

        let chunks: Vec<&[Page]> = if section.pages.is_empty() {
            vec![&[]]
        } else {
            section.pages.chunks(per_page).collect()
        };
        let n = chunks.len();
        let pager_url = |i: usize| {
            if i == 1 {
                section.permalink.clone()
            } else {
                format!("{}page/{i}/", section.permalink)
            }
        };
        let pager_path = |i: usize| {
            if i == 1 {
                section.path.clone()
            } else {
                format!("{}page/{i}/", section.path)
            }
        };

        let mut out = Vec::new();
        for (i, pages) in chunks.into_iter().enumerate() {
            let index = i + 1;
            let paginator = Paginator {
                pages,
                paginate_by: per_page,
                current_index: index,
                number_pagers: n,
                total_pages: section.pages.len(),
                first: pager_url(1),
                last: pager_url(n),
                previous: (index > 1).then(|| pager_url(index - 1)),
                next: (index < n).then(|| pager_url(index + 1)),
                base_url: format!("{}page/", section.permalink),
            };
            let path = pager_path(index);
            let html = self.render(
                template,
                base_ctx(Some(paginator), &path, &pager_url(index)),
            )?;
            out.push(Output { path, html });
        }
        // Like Zola, `/page/1/` redirects to the section itself.
        out.push(Output {
            path: format!("{}page/1/", section.path),
            html: redirect_html(&section.permalink),
        });
        Ok(out)
    }

    pub fn not_found(&self) -> Result<String> {
        self.render("404.html", context! { lang => "en" })
    }
}

fn load_templates(env: &mut Environment<'static>, root: &Path, dir: &Path) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            load_templates(env, root, &path)?;
        } else {
            let name = path
                .strip_prefix(root)?
                .to_string_lossy()
                .replace('\\', "/");
            let source = std::fs::read_to_string(&path)?;
            env.add_template_owned(name.clone(), source)
                .map_err(|e| format!("template {name}: {e:#}"))?;
        }
    }
    Ok(())
}

/// The error and its causes, innermost last (an include error wraps the real template error).
fn error_chain(e: &Error) -> String {
    let mut out = e.to_string();
    let mut source = std::error::Error::source(e);
    while let Some(cause) = source {
        out.push_str("\n  caused by: ");
        out.push_str(&cause.to_string());
        source = cause.source();
    }
    out
}

pub fn redirect_html(url: &str) -> String {
    format!(
        "<!doctype html>\n<meta charset=\"utf-8\">\n<title>Redirect</title>\n<script>\n  const target = \"{url}\";\n  const hash = window.location.hash || \"\";\n  window.location.replace(target + hash);\n</script>\n<noscript>\n  <meta http-equiv=\"refresh\" content=\"0; url={url}\">\n</noscript>\n<p><a href=\"{url}\">Click here</a> to be redirected.</p>\n"
    )
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// `{{ page.date | date(format="%Y-%m-%d") }}` for `YYYY-MM-DD` dates.
/// Supports `%Y %m %d %e %B %b` and `%%`.
fn date_filter(value: String, kwargs: Kwargs) -> std::result::Result<String, Error> {
    let format: Option<String> = kwargs.get("format")?;
    kwargs.assert_all_used()?;
    let format = format.unwrap_or_else(|| "%Y-%m-%d".to_string());
    format_date(&value, &format).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidOperation,
            format!("invalid date `{value}`"),
        )
    })
}

fn format_date(value: &str, format: &str) -> Option<String> {
    let date = value.get(..10)?;
    let mut parts = date.split('-');
    let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
    let month: usize = m.parse().ok().filter(|m| (1..=12).contains(m))?;
    let day: u32 = d.parse().ok()?;
    let mut out = String::new();
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next()? {
            'Y' => out.push_str(y),
            'm' => out.push_str(m),
            'd' => out.push_str(d),
            'e' => out.push_str(&day.to_string()),
            'B' => out.push_str(MONTHS[month - 1]),
            'b' => out.push_str(&MONTHS[month - 1][..3]),
            '%' => out.push('%'),
            _ => return None,
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_section_lists_another_sections_pages() {
        let dir = std::env::temp_dir().join(format!("goroji-render-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let files = [
            ("content/_index.md", "+++\ntitle = \"Home\"\n+++\n"),
            (
                "content/posts/_index.md",
                "+++\ntitle = \"Posts\"\nsort_by = \"date\"\n+++\n",
            ),
            (
                "content/posts/old.md",
                "+++\ntitle = \"Old\"\ndate = \"2026-01-01\"\n+++\n",
            ),
            (
                "content/posts/new.md",
                "+++\ntitle = \"New\"\ndate = \"2026-03-01\"\n+++\n",
            ),
            (
                "content/posts/s/_index.md",
                "+++\ntitle = \"Series\"\nseries = true\n+++\n",
            ),
            (
                "content/posts/s/a.md",
                "+++\ntitle = \"A\"\nweight = 1\ndate = \"2026-02-01\"\n+++\n",
            ),
            (
                "templates/list.html",
                "{% for p in get_section(path=\"posts/_index.md\").pages %}{{ p.title }}|{% endfor %}",
            ),
            (
                "templates/missing.html",
                "{{ get_section(path=\"nope/_index.md\").title }}",
            ),
        ];
        for (path, text) in files {
            let file = dir.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        let site = crate::content::load(&dir.join("content"), "https://x.com/").unwrap();
        let config: Config =
            toml::from_str("base_url = \"https://x.com/\"\ntitle = \"X\"\n").unwrap();
        let r = Renderer::new(&dir.join("templates"), &config, &site).unwrap();
        assert_eq!(
            r.render("list.html", context! {}).unwrap(),
            "New|Series|Old|"
        );
        let err = r
            .render("missing.html", context! {})
            .unwrap_err()
            .to_string();
        assert!(err.contains("nope/_index.md"), "{err}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn formats_dates() {
        assert_eq!(format_date("2025-03-03", "%Y-%m-%d").unwrap(), "2025-03-03");
        assert_eq!(
            format_date("2025-03-03", "%e %B %Y").unwrap(),
            "3 March 2025"
        );
        assert_eq!(
            format_date("2025-12-30T10:00:00Z", "%b %d").unwrap(),
            "Dec 30"
        );
        assert!(format_date("soon", "%Y").is_none());
    }
}
