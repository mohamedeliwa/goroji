//! Site configuration, read from `config.toml`.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::Result;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    /// Public URL of the site, e.g. `https://goroji.com/`.
    pub base_url: String,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    /// The site author's name, used in the Atom feed.
    #[serde(default)]
    pub author: Option<String>,
    /// Free-form values for templates (menu, socials, analytics, ...).
    #[serde(default)]
    pub extra: toml::Table,
    #[serde(default, skip_serializing)]
    pub highlighting: Highlighting,
}

/// Code highlighting settings (the `[highlighting]` table).
#[derive(Debug, Clone, Deserialize)]
pub struct Highlighting {
    /// Name of the giallo theme used for code blocks.
    pub theme: String,
    /// Extra theme files (VS Code JSON) to load, relative to the site root.
    #[serde(default)]
    pub extra_themes: Vec<String>,
}

impl Default for Highlighting {
    fn default() -> Self {
        Self {
            theme: "base16-ocean-dark".into(),
            extra_themes: Vec::new(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("reading {}: {e}", path.display()))?;
        let config: Config =
            toml::from_str(&text).map_err(|e| format!("parsing {}: {e}", path.display()))?;
        Ok(config)
    }

    /// Joins `path` onto the base URL with exactly one `/` between them.
    pub fn url(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.base_url.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(base_url: &str) -> Config {
        toml::from_str(&format!("base_url = \"{base_url}\"\ntitle = \"T\"")).unwrap()
    }

    #[test]
    fn url_joins_with_single_slash() {
        assert_eq!(
            config("https://goroji.com/").url("main.css"),
            "https://goroji.com/main.css"
        );
        assert_eq!(
            config("https://goroji.com").url("/posts/"),
            "https://goroji.com/posts/"
        );
        assert_eq!(
            config("http://127.0.0.1:1111").url(""),
            "http://127.0.0.1:1111/"
        );
    }
}
