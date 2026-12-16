//! Compiles `sass/` to CSS and copies `static/` into the output folder.

use std::path::Path;

use crate::Result;

/// Compiles every `.scss` file whose name doesn't start with `_` to the same relative path in
/// `out`, with a `.css` extension (`sass/theme/dark.scss` becomes `public/theme/dark.css`).
pub fn compile_sass(sass_dir: &Path, out: &Path) -> Result<()> {
    if !sass_dir.exists() {
        return Ok(());
    }
    for file in files(sass_dir)? {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        if name.starts_with('_') || file.extension().is_none_or(|e| e != "scss" && e != "sass") {
            continue;
        }
        let css = grass::from_path(
            &file,
            &grass::Options::default().style(grass::OutputStyle::Compressed),
        )
        .map_err(|e| format!("compiling {}: {e}", file.display()))?;
        let dest = out.join(file.strip_prefix(sass_dir)?).with_extension("css");
        write(&dest, css.as_bytes())?;
    }
    Ok(())
}

/// Copies a folder's files into `out`, keeping the folder structure.
pub fn copy_dir(src: &Path, out: &Path) -> Result<()> {
    if !src.exists() {
        return Ok(());
    }
    for file in files(src)? {
        let dest = out.join(file.strip_prefix(src)?);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(&file, &dest)
            .map_err(|e| format!("copying {} to {}: {e}", file.display(), dest.display()))?;
    }
    Ok(())
}

/// All files below `dir`, sorted, skipping dotfiles such as `.gitkeep`.
pub fn files(dir: &Path) -> Result<Vec<std::path::PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d)? {
            let path = entry?.path();
            if path
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('.'))
            {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

pub fn write(dest: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(dest, bytes).map_err(|e| format!("writing {}: {e}", dest.display()).into())
}
