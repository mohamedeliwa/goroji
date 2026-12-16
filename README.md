# goroji.com

My personal website. A small Rust program in this repo turns the markdown in `content/` into a
static site in `public/`, which GitHub Actions publishes to GitHub Pages.

## Layout

| Folder | What it holds |
|---|---|
| `content/` | Pages and posts as markdown with `+++` TOML front matter |
| `templates/` | [minijinja](https://docs.rs/minijinja) templates (Jinja syntax) |
| `sass/` | Styles, compiled to CSS (files starting with `_` are partials) |
| `static/` | Copied to the site as-is (fonts, icons, scripts, `CNAME`) |
| `highlight_themes/` | Code highlighting theme |
| `src/` | The site builder |
| `config.toml` | Site title, URL, menu, socials, analytics |

## Commands

With Rust installed:

```bash
cargo run -- serve   # http://127.0.0.1:1111, rebuilds and reloads the page on save
cargo run -- build   # writes the site to public/
cargo test
```

On this Windows machine, Smart App Control blocks programs built locally, so the same commands run
in Docker (Docker Desktop must be running):

```bash
./serve.sh           # http://127.0.0.1:1111
./build.sh run -- build
./build.sh test
```

`build` also takes `--base-url URL` and `--output DIR`; `serve` takes `--port` and `--bind`.

## Writing

- A folder with an `_index.md` is a section; any other `.md` file in it is a page at
  `/<section>/<file-name>/`.
- Set `draft = true` in the front matter to leave a page out.
- Sections sort their pages with `sort_by = "date"` (newest first) or `sort_by = "weight"`.
- `<!-- more -->` in a post ends the summary shown on the posts list.
- Images and other files next to the markdown are copied next to the page.
