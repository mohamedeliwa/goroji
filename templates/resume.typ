// The résumé PDF, built by `src/resume.rs` from content/about/.
// `data.json` holds the entries; text arrives as runs of plain strings, never as markup.
//
// Sizes follow the "clean one-column" design (drawn in CSS px at 96 dpi): 1px = 0.75pt.
// Text boxes are made as tall as CSS line boxes (line-height 1.45), so the spacing below
// can be copied from the design's margins and paddings directly.

#let data = json("data.json")
#let accent = rgb("#c62828")
#let ink = rgb("#1a1a1a")
#let px = 0.75pt

// CSS-like line boxes for Inter: ascender 0.969em + descender 0.242em, plus half of the
// extra space for line-height 1.45 above and below.
#let line-box(height) = {
  let half = (height - 1.211) / 2
  (top-edge: (0.969 + half) * 1em, bottom-edge: -(0.242 + half) * 1em)
}

#set document(title: data.name + " – Résumé", author: data.name, date: none)
#set page(
  paper: "a4",
  margin: (x: 64 * px, y: 56 * px),
  footer: context {
    set text(size: 12 * px, fill: rgb("#555555"))
    h(1fr)
    counter(page).display("1 / 1", both: true)
  },
  footer-descent: 24 * px,
)
#set text(font: "Inter", size: 14.5 * px, fill: ink, lang: "en", ..line-box(1.45))
#set par(leading: 0pt, spacing: 0pt)
#set list(indent: 3 * px, body-indent: 8 * px, spacing: 2 * px)
#set block(above: 0pt, below: 0pt)
#show link: set text(fill: rgb("#222222"))

// One run of text with its style.
#let run(r) = {
  let c = [#r.text]
  if r.strong { c = strong(c) }
  if r.emph { c = emph(c) }
  if r.link != none { c = link(r.link, c) }
  c
}
#let runs(rs) = rs.map(run).join()

#let body(blocks, gap: 4 * px) = for b in blocks {
  if b.kind == "list" {
    block(above: gap, list(..b.items.map(runs)))
  } else {
    block(above: gap, runs(b.runs))
  }
}

// h2 in the design: margin 22px (24px after the first section) above, 4px below.
// `sticky` keeps a label on the same page as what follows it.
#let label(title, above: 24 * px, below: 4 * px) = block(above: above, below: below, sticky: true, text(
  font: "Space Grotesk",
  size: 15 * px,
  weight: "bold",
  tracking: 0.12em,
  fill: accent,
  upper(title),
))

#let dates(e) = text(fill: rgb("#444444"), e.dates)

// A job may run onto the next page between its bullets; its title line stays with the first one.
#let experience(e) = block(inset: (top: 8 * px, bottom: 6 * px), width: 100%, {
  block(sticky: true, {
    grid(
      columns: (1fr, auto),
      column-gutter: 16 * px,
      { strong(e.title); if e.subtitle != "" [, #e.subtitle] },
      dates(e),
    )
    if e.place != "" { text(size: 13 * px, fill: rgb("#555555"), e.place) }
  })
  body(e.body)
})

#let education(e) = block(inset: (y: 6 * px), breakable: false, width: 100%, grid(
  columns: (1fr, auto),
  column-gutter: 16 * px,
  {
    strong(e.title)
    if e.place != "" { block(text(fill: rgb("#444444"), e.place)) }
  },
  dates(e),
))

// A project: its name (linked), the language on the right, one line about it.
#let project(e) = block(inset: (y: 6 * px), breakable: false, width: 100%, {
  grid(
    columns: (1fr, auto),
    column-gutter: 16 * px,
    if e.url != "" { link(e.url, strong(e.title)) } else { strong(e.title) },
    dates(e),
  )
  body(e.body, gap: 2 * px)
})

#let activity(e) = block(inset: (y: 6 * px), breakable: false, width: 100%, {
  grid(
    columns: (1fr, auto),
    column-gutter: 16 * px,
    { strong(e.title); if e.subtitle != "" [, #e.subtitle] },
    dates(e),
  )
  set text(fill: rgb("#444444"))
  body(e.body, gap: 0pt)
})

// Header
#block(width: 100%, inset: (bottom: 16 * px), stroke: (bottom: 2 * px + ink), {
  text(font: "Space Grotesk", size: 34 * px, weight: "bold", top-edge: 0.94em, bottom-edge: -0.21em, data.name)
  if data.headline != "" {
    block(above: 2 * px, text(size: 16 * px, fill: rgb("#333333"), data.headline))
  }
  block(above: 8 * px, text(size: 13 * px, fill: rgb("#333333"),
    // Each item stays whole; the line breaks between items.
    data.contact.map(c => box(if c.url == "" { c.label } else { link(c.url, c.label) })).join(h(18 * px))))
})

#if data.summary.len() > 0 { body(data.summary, gap: 14 * px) }

#if data.experience.len() > 0 {
  label("Experience", above: 22 * px)
  for e in data.experience { experience(e) }
}

#if data.projects.len() > 0 {
  label("Projects")
  for e in data.projects { project(e) }
}

#if data.skills.len() > 0 {
  label("Skills", below: 8 * px)
  block(breakable: false, grid(
    columns: (124 * px, 1fr),
    column-gutter: 16 * px,
    row-gutter: 4 * px,
    ..data.skills.map(s => (text(weight: "semibold", s.group), s.items)).flatten(),
  ))
}

#if data.education.len() > 0 {
  label("Education")
  for e in data.education { education(e) }
}

#if data.activities.len() > 0 {
  label("Activities")
  for e in data.activities { activity(e) }
}
