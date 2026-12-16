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
./serve.sh           # http://127.0.0.1:1111, stop with Ctrl+C
./build.sh run -- build
./build.sh test
```

If the terminal running `./serve.sh` was closed, stop the server with `docker stop goroji-serve`;
starting `./serve.sh` again also replaces it.

`build` also takes `--base-url URL` and `--output DIR`; `serve` takes `--port` and `--bind`.

## Writing

See [docs/adding-content.md](docs/adding-content.md) for how to add posts, projects, About page
entries and new pages, with copy-paste front matter for each.
