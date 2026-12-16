//! Code block highlighting with giallo (the highlighter Zola 0.22+ uses), so code looks the same.

use std::path::Path;

use giallo::{
    HighlightOptions, HtmlRenderer, PLAIN_GRAMMAR_NAME, Registry, ThemeVariant,
    parse_markdown_fence,
};

use crate::Result;

pub struct Highlighter {
    /// `None` renders plain, escaped code (used in tests).
    registry: Option<Registry>,
    theme: String,
}

impl Highlighter {
    /// Loads giallo's built-in grammars and themes plus the given extra theme files.
    pub fn new(theme: &str, extra_themes: &[impl AsRef<Path>]) -> Result<Self> {
        let mut registry = Registry::builtin()?;
        for path in extra_themes {
            registry
                .add_theme_from_path(path)
                .map_err(|e| format!("loading theme {}: {e}", path.as_ref().display()))?;
        }
        registry.link_grammars();
        if !registry.contains_theme(theme) {
            return Err(format!("unknown highlight theme `{theme}`").into());
        }
        Ok(Self {
            registry: Some(registry),
            theme: theme.to_string(),
        })
    }

    #[cfg(test)]
    pub fn plain() -> Self {
        Self {
            registry: None,
            theme: String::new(),
        }
    }

    /// Renders one fenced code block. `info` is the text after the opening ``` (e.g. `rust`).
    pub fn render(&self, info: &str, code: &str) -> String {
        let fence = parse_markdown_fence(info);
        let Some(registry) = &self.registry else {
            return format!("<pre><code>{}</code></pre>\n", escape_html(code));
        };
        if fence.lang != PLAIN_GRAMMAR_NAME && !registry.contains_grammar(&fence.lang) {
            eprintln!(
                "warning: no grammar for code language `{}`, rendering as plain text",
                fence.lang
            );
        }
        let options = HighlightOptions::new(&fence.lang, ThemeVariant::Single(self.theme.as_str()))
            .fallback_to_plain(true);
        let renderer = HtmlRenderer {
            other_metadata: fence.rest.clone(),
            add_color_scheme: true,
            ..HtmlRenderer::default()
        };
        match registry.highlight(code, &options) {
            Ok(highlighted) => renderer.render(&highlighted, &fence.options),
            Err(e) => {
                eprintln!("warning: highlighting failed ({e}), rendering as plain text");
                format!("<pre><code>{}</code></pre>\n", escape_html(code))
            }
        }
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
