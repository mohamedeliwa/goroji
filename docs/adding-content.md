# Adding content

Everything on the site is a markdown file in `content/`. Each file starts with a front matter block
between `+++` lines, written in [TOML](https://toml.io), followed by the markdown body.

```
content/
├── _index.md          the home page
├── posts/             blog posts         → /posts/<file-name>/
├── projects/          project cards      → /projects/<file-name>/
└── about/             resume entries     → shown on /about only
```

The file name becomes the URL: `my_first_post.md` is published at `/posts/my-first-post/`
(lowercase, with `_` and spaces turned into `-`). A page can also be a folder with an `index.md`
inside, `posts/my_first_post/index.md`, which keeps the page's images beside it (see
[Writing markdown](#writing-markdown)).

Preview your changes with `./serve.sh` (or `cargo run -- serve`) and open
<http://127.0.0.1:1111>. The page reloads every time you save.

Contents:

- [Home page](#home-page)
- [Post](#post)
- [Series](#series)
- [Project](#project)
- [About page entries](#about-page-entries)
- [A new page or section](#a-new-page-or-section)
- [Writing markdown](#writing-markdown)
- [Drafts](#drafts)
- [Front matter reference](#front-matter-reference)

---

## Home page

The home page is built from content you already have, so it stays current on its own:

| Part | Comes from |
|---|---|
| Small line above your name | `greeting` under `[extra]` in `content/_index.md` |
| Your name and headline | `name` and `headline` in `content/about/_index.md` (the résumé) |
| Intro text and buttons | The body of `content/_index.md` |
| Latest posts | The 3 newest entries in /posts (a series counts once) |
| Projects | Every project in `content/projects/`, as cards |

The email address and other social links in the footer come from `socials` in `config.toml`.

## Post

Create `content/posts/<name>.md`:

```toml
+++
title = "Building a key/value store in Rust"
description = "One or two sentences shown on the posts list and in search results."
date = "2026-12-20"
+++

The post body, in markdown.
```

- **`date` is required.** Posts are listed newest first by date, and a post without a date is
  published but missing from the list.
- `updated = "2027-01-05"` adds "Updated on …" next to the date.
- The posts list shows `description`. If there is none, it shows everything above a
  `<!-- more -->` line in the body.
- New posts, and each part of a series, go into the Atom feed at `/atom.xml` with their full
  text; `description` is the summary feed readers show.
- `##` headings, with `###` under them, make up the "On this page" list beside the post (above it
  on phones), and each gets a link you can share, such as `/posts/my-post/#installation`.
- /posts shows posts as cards, the newest one wide. The line under "Posts." is `description` in
  `content/posts/_index.md`.

Optional extras, under `[extra]` at the end of the front matter:

```toml
[extra]
tldr = "A one-line summary shown in a box above the post."
read_time = true   # shows "N Min Read"
comments = false   # hides the comments on this post
```

**Comments.** Every post has a comments box at the bottom, powered by
[giscus](https://giscus.app). Readers sign in with GitHub to comment, and each post's comments
are stored as a discussion in the repo's
[Discussions](https://github.com/mohamedeliwa/goroji/discussions) tab (category Announcements),
where you can reply, edit or delete them. The first comment on a post creates its discussion. To
add comments to a page that isn't a post, set `comments = true` under its `[extra]`. The settings
are in `config.toml` under `[extra.comments]`.

## Series

A series is a set of posts read in order, such as a tutorial in several parts. It shows up once
in the posts list, labelled "Series · N parts", and links to a series page with an introduction
and the list of parts. Each part shows "Part 2 of 5" under its title and links to the previous
and next parts at the bottom.

Make a folder in `content/posts/` with an `_index.md` for the series and one file per part:

```
content/posts/build-a-database/
├── _index.md          /posts/build-a-database/
├── 01_setup.md        /posts/build-a-database/01-setup/
├── 02_storage.md
└── 03_indexes/        a part with images, like any post
    ├── index.md
    └── btree.png
```

`_index.md`:

```toml
+++
title = "Build a database in Rust"
description = "Shown in the posts list. One or two sentences about the whole series."
series = true
+++

The introduction, shown on the series page above the list of parts.
```

Each part is a normal post with a **`weight`**, which is its part number:

```toml
+++
title = "Setting up the project"
description = "Part summary."
date = "2027-01-10"
weight = 1
+++
```

- Every part needs a `weight`; the build stops with an error naming the file if one is missing.
  Parts are numbered in weight order, so weights 10, 20, 30 also work and leave room to insert
  a part later.
- Give each part a `date`. The series is placed in the posts list by the date of its newest
  part, so publishing a new part moves the series back to the top.
- Parts have everything posts have: table of contents, heading links, code highlighting and
  comments. `draft = true` on a part leaves it out and renumbers the others.

## Project

Create `content/projects/<name>.md`:

```toml
+++
title = "rupit"
description = "A CLI tool to run long terminal commands by aliases."
weight = 3
+++

What the project is, how to install it, how to use it.
```

- **`weight` is required.** It sets the card order on /projects: lower numbers come first. A
  project without a weight is published but has no card.
- The card links to the project's own page. To link straight to somewhere else instead, such as
  the GitHub repo:

  ```toml
  [extra]
  link_to = "https://github.com/mohamedeliwa/rupit"
  ```

- To show an image on the card, put the image next to the markdown file and point to it from the
  site root, or use an image from the web:

  ```toml
  [extra]
  local_image = "/projects/rupit.png"   # the file is content/projects/rupit.png
  # or
  remote_image = "https://example.com/screenshot.png"
  ```

## About page entries (résumé)

/about is your résumé. Every file in `content/about/` is one entry on it; entries don't get pages
of their own. The same entries are also typeset into a PDF, linked from the page's
**Download PDF** button, so editing an entry updates both on the next build.

The top of the page comes from `content/about/_index.md`:

```toml
+++
title = "Résumé"          # the browser tab
template = "about.html"
sort_by = "weight"
render_pages = false

[extra]
name = "Mohamed Eliwa"    # the big heading, and the PDF's name: about/mohamed-eliwa-resume.pdf
headline = "Senior Full-Stack Engineer · Rust & TypeScript"
# Optional: the PDF's short introduction. Without it the PDF uses the first paragraph below.
summary = "Doctor turned software engineer with ..."
+++

The intro text shown on the page.
```

The contact links (email, GitHub, LinkedIn) come from `socials` in `config.toml`; the PDF also
lists the site's address.

`extra.type` picks the section an entry appears in. The other `extra` fields fill in the entry's
heading lines. Leave `title` empty: it isn't shown.

Within a section, entries are ordered by `weight`, lowest first, **except Education, which is
shown highest weight first**. Entries with the same weight are ordered by file name. **Every entry
needs a `weight`**, or it won't appear.

To keep an entry on the page but out of the PDF (an old job, to keep the PDF short), add
`pdf = false` under `[extra]`.

### Professional Experience

```toml
+++
title = ""
weight = 0          # 0 = top of the list, so give your newest job the lowest number

[extra]
type = "Professional Experience"
company = "Acme"
role = "Senior Backend Engineer"
from = "January 2027"
to = "Current"
place = "Remote"
employment_type = "Full-time"   # optional
tech = "NestJS · PostgreSQL · Docker"   # optional
+++

- Built …, as a short bullet list: 3–4 bullets for recent jobs, 1–2 for older ones.
- Use **bold** sparingly: one or two key facts or numbers per job.
```

Shown as **Acme** with the role and the `tech` line under it, "January 2027 – Current" and
"Remote · Full-time" on the right, then the bullets. In the PDF: "**Acme /** Senior Backend
Engineer", then "January 2027 – Current · Remote · Full-time", the `tech` line, and the bullets.
Recruiters skim, so keep bullets to a line where you can; the project pages hold the details.

### Education

```toml
+++
title = ""
weight = 3          # Education is shown highest weight first

[extra]
type = "Education"
certificate = "MSc Computer Science"
school = "Some University"
from = "September 2025"
to = "June 2027"
place = "Cairo, Egypt"
+++

One optional line, such as the degree's full name.
```

The optional line shows on /about and in the PDF, under the dates and school. Keep it to what the
title doesn't already say, such as the specialty or the degree's short name.

### Skills

There is one skills entry, `content/about/skills.md`, with one group per line of the list:

```toml
+++
title = ""
weight = 1

[extra]
type = "Skills"

[[extra.skills]]
group = "Languages"
items = "TypeScript, JavaScript, Rust"

[[extra.skills]]
group = "Databases"
items = "PostgreSQL, SQLite"
+++
```

### Activities

```toml
+++
title = ""
weight = 0

[extra]
type = "Activities"
org = "Hult Prize"
role = "Team Leader"
from = "December 2017"   # optional, like `to`
place = "Benha University, Egypt"
+++

One or two sentences about what you did.
```

### Projects

Shown after Experience, on the page and in the PDF. The name links to `url`; `tech` sits on the
right.

```toml
+++
title = ""
weight = 0

[extra]
type = "Projects"
name = "bitcask"
tech = "Rust"
url = "https://github.com/mohamedeliwa/bitcask"
+++

One sentence about what it is.
```

### Your private copy of the PDF

The PDF on the site shows only the contact details the site shows. For applications, make a copy
with your personal email, phone and city:

1. Put them in `private/contact.toml` (git ignores the `private/` folder, so it never leaves your
   computer). Leave a line out to drop it.

   ```toml
   email = "you@example.com"
   phone = "+20 100 000 0000"
   location = "Cairo, Egypt"
   ```

2. Run `./private-resume.sh`. The PDF is written to `private/`, next to that file.

Build it again after you change the résumé.

### The PDF's look

The PDF's layout is `templates/resume.typ`, a [Typst](https://typst.app/docs/) file; it gets the
entries as `data.json`. Section names sit in a left column with the content on the right, and
the header shows each contact under a small label (Email, Phone, Location, Website, GitHub,
LinkedIn), worked out from its link. Its fonts are Inter (`pdf-fonts/Inter/`, not served on the site) and
the site's Space Grotesk. Any `.ttf` or `.otf` added to `pdf-fonts/` can be used in the template.

## A new page or section

A folder with an `_index.md` is a section, published at `/<folder>/`. For example,
`content/uses/_index.md` becomes `/uses/`:

```toml
+++
title = "Uses"
description = "The tools and hardware I use."
template = "homepage.html"   # shows the body as a single page
+++

The page body.
```

`template` decides how the section looks:

| Template | Shows |
|---|---|
| `homepage.html` | The section's own body, like the home page |
| `section.html` (default) | A dated list of the pages in the folder, like /posts |
| `cards.html` | A grid of cards for the pages in the folder, like /projects |

For a list or cards, add `sort_by = "date"` (newest first, every page needs a `date`) or
`sort_by = "weight"` (lowest first, every page needs a `weight`). `paginate_by = 7` splits a long
list into pages, and `insert_anchor_links = "heading"` makes post headings clickable links.

To add the section to the menu bar, add a line to `menu` in `config.toml`. The link shows as
a red pill on the section and on every page inside it:

```toml
menu = [
    { name = "Home", url = "/", weight = 0 },
    { name = "Posts", url = "/posts", weight = 1 },
    { name = "Uses", url = "/uses", weight = 4 },
]
```

## Writing markdown

Standard markdown works, plus tables, footnotes (`text[^1]` … `[^1]: note`), ~~strikethrough~~ and
task lists (`- [x] done`). HTML can be mixed in where markdown isn't enough.

**Code blocks.** Put the language after the opening fence to highlight it:

````markdown
```rust
fn main() {
    println!("Hello");
}
```
````

Options go after the language, separated by commas:

| Option | Effect |
|---|---|
| `linenos` | Show line numbers |
| `linenostart=10` | Start numbering at 10 |
| `hl_lines=2 4-6` | Highlight lines 2 and 4 to 6 |
| `hide_lines=1-3` | Hide lines 1 to 3 |

For example, ` ```rust,linenos,hl_lines=2 `. Common names work for the language: `rust`, `ts`,
`js`, `bash`, `json`, `toml`, `sql`, `proto` and many more. An unknown language prints a warning
when building and shows the code as plain text.

**Images.** Make the page a folder with an `index.md` inside, put the images in the same folder,
and refer to them by file name:

```
content/posts/kv-store/
├── index.md        published at /posts/kv-store/
└── layout.png      ![Diagram of the storage layout](layout.png)
```

Images from the web work with their full URL.

**Links.** Link to other pages on the site from the root, such as `[my sqlx post](/posts/how-to-use-sqlx-with-tauri/)`,
and to headings on the same page with `#`, such as `[see below](#installation)`.

## Drafts

Add `draft = true` to the front matter to keep a file out of the site while you work on it.
Remove the line to publish it.

## Front matter reference

| Key | Used by | Meaning |
|---|---|---|
| `title` | all | Page title and browser tab title |
| `description` | all | Summary on lists and cards, and the search-engine description |
| `date` | posts | Publication date, `"YYYY-MM-DD"` |
| `updated` | posts | Date of the last significant edit, `"YYYY-MM-DD"` |
| `weight` | projects, about, series parts | Order on the page, lowest first; a series part's number |
| `draft` | all | `true` leaves the file out of the site |
| `template` | sections, pages | Template from `templates/` to render with |
| `sort_by` | sections | `"date"` or `"weight"` |
| `paginate_by` | sections | Number of pages per list page |
| `insert_anchor_links` | sections | `"heading"` makes headings in its pages clickable links |
| `series` | sections | `true` makes the folder a series of numbered parts |
| `[extra]` | all | Anything else, read by the templates (see each content type above) |
| `extra.comments` | pages | `false` hides comments on a post, `true` adds them to any other page |
| `extra.pdf` | about entries | `false` keeps the entry on /about but out of the résumé PDF |
