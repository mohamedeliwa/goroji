// The résumé PDF, built by `src/resume.rs` from content/about/.
// `data.json` holds the entries; text arrives as runs of plain strings, never as markup.
//
// The layout: section names in a left column, each under a short drawn dash, and the content
// on the right under a black rule. The header has the name and title on the left and the
// contacts on the right, as a small grid with a grey label over each one.
//
// Sizes are in CSS px at 96 dpi (1px = 0.75pt). Text boxes are as tall as CSS line boxes
// (line-height 1.45), so spacing reads like CSS margins.

#let data = json("data.json")
#let px = 0.75pt
#let ink = rgb("#1a1a1a")
#let accent = rgb("#e8590c")
#let grey = rgb("#6b6b6b")
#let label-w = 132 * px
#let gutter = 24 * px

// Type sizes, each clearly apart from the next: 14pt section names, 12pt headers of jobs,
// schools and activities, 10pt text, 9pt dates and technologies.
#let section-size = 14pt
#let head-size = 12pt
#let text-size = 10pt
#let small-size = 9pt

// CSS-like line boxes for Inter: ascender 0.969em + descender 0.242em, plus half of the
// extra space for line-height 1.45 above and below.
#let line-box(height) = {
  let half = (height - 1.211) / 2
  (top-edge: (0.969 + half) * 1em, bottom-edge: -(0.242 + half) * 1em)
}

#set document(title: data.name + " – Résumé", author: data.name, date: none)
#set page(
  paper: "a4",
  margin: (x: 54 * px, y: 56 * px),
  footer: context {
    set text(size: 12 * px, fill: rgb("#555555"))
    h(1fr)
    counter(page).display("1 / 1", both: true)
  },
  footer-descent: 24 * px,
)
#set text(font: "Inter", size: text-size, fill: ink, lang: "en", ..line-box(1.45))
#set par(leading: 0pt, spacing: 0pt)
#set list(indent: 3 * px, body-indent: 8 * px, spacing: 2 * px)
#set block(above: 0pt, below: 0pt)

// One run of text with its style. Bold is kept light: a few words per job stand out.
#let run(r) = {
  let c = [#r.text]
  if r.strong { c = text(weight: "semibold", c) }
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

// The dash is drawn, not typed, so résumé readers don't see it as a character.
#let section(title, above: 16 * px, content) = block(above: above, grid(
  columns: (label-w, 1fr),
  column-gutter: gutter,
  {
    block(below: 8 * px, line(length: 14 * px, stroke: 1 * px + ink))
    text(font: "Space Grotesk", size: section-size, weight: "bold", title)
  },
  {
    block(below: 4 * px, line(length: 100%, stroke: 2.5 * px + ink))
    content
  },
))

// Weights: bold only for the name and section names; semibold marks a company, school or key
// fact; everything else is regular.
#let title(t) = text(weight: "semibold", t)
#let org(e) = if e.subtitle != "" { title(e.subtitle); text(fill: grey, " / ") }

// Dates and place on one grey line under a title.
#let meta(e) = block(above: 2 * px, text(size: small-size, fill: grey, (e.dates, e.place).filter(x => x != "").join(" · ")))

// "Company / Role", then dates and place, then the technologies. A job may run onto the
// next page between its bullets; its heading stays with the first one.
#let experience(e) = block(inset: (top: 12 * px, bottom: 4 * px), width: 100%, {
  block(sticky: true, {
    text(size: head-size, { org(e); e.title })
    meta(e)
    // Darker than the dates: it's what recruiters scan for.
    if e.tech != "" { block(above: 3 * px, text(size: small-size, fill: rgb("#444444"), e.tech)) }
  })
  body(e.body)
})

// A degree or course, then its description, if it has one.
#let education(e) = block(inset: (y: 4 * px), breakable: false, width: 100%, {
  text(size: head-size, title(e.title))
  meta(e)
  set text(fill: rgb("#333333"))
  body(e.body, gap: 2 * px)
})

// A project: its name (linked), the language after it, one line about it.
#let project(e) = block(inset: (y: 4 * px), breakable: false, width: 100%, {
  if e.url != "" { link(e.url, title(e.title)) } else { title(e.title) }
  if e.dates != "" { text(fill: grey, [ · #e.dates]) }
  body(e.body, gap: 2 * px)
})

#let activity(e) = block(inset: (y: 4 * px), breakable: false, width: 100%, {
  text(size: head-size, { org(e); e.title })
  meta(e)
  set text(fill: rgb("#333333"))
  body(e.body, gap: 2 * px)
})

// What a contact is, from its link: its label in the header, and its place in the order.
#let kind(c) = if c.url == "" { "Location" } else if c.url.starts-with("mailto:") { "Email" } else if (
  c.url.starts-with("tel:")
) { "Phone" } else if c.url.contains("github.com") { "GitHub" } else if c.url.contains("linkedin.com") {
  "LinkedIn"
} else { "Website" }
#let order = ("Email", "Phone", "Location", "Website", "GitHub", "LinkedIn")
#let contacts = data.contact.sorted(key: c => order.position(k => k == kind(c)))

// Header
#grid(
  columns: (label-w, 1fr),
  column-gutter: gutter,
  {
    text(font: "Space Grotesk", size: 25 * px, weight: "bold", top-edge: 0.94em, bottom-edge: -0.21em, upper(
      data.name,
    ))
    if data.headline != "" {
      block(above: 6 * px, text(font: "Space Grotesk", size: 14.5 * px, weight: "bold", fill: accent,
        // "Title · Stack" puts the stack on a line of its own.
        data.headline.split(" · ").join(linebreak())))
    }
  },
  {
    block(below: 10 * px, line(length: 100%, stroke: 2.5 * px + ink))
    grid(
      columns: (auto, auto),
      column-gutter: 40 * px,
      row-gutter: 8 * px,
      ..contacts.map(c => {
        text(size: 10 * px, weight: "semibold", tracking: 0.12em, fill: rgb("#8a8a8a"), upper(kind(c)))
        // Each value stays on one line.
        block(above: 3 * px, text(size: 12.5 * px, box(if c.url == "" { c.label } else { link(c.url, c.label) })))
      }),
    )
  },
)

#if data.summary.len() > 0 {
  // A little more room under the header than between the other sections.
  section("Background", above: 22 * px, block(inset: (top: 8 * px), text(fill: rgb("#333333"), body(data.summary, gap: 0pt))))
}

#if data.experience.len() > 0 {
  section("Experience", { for e in data.experience { experience(e) } })
}

#if data.projects.len() > 0 {
  section("Projects", block(inset: (top: 6 * px), { for e in data.projects { project(e) } }))
}

#if data.skills.len() > 0 {
  section("Skills", block(inset: (top: 8 * px), breakable: false, grid(
    columns: (118 * px, 1fr),
    column-gutter: 12 * px,
    row-gutter: 4 * px,
    ..data.skills.map(s => (text(weight: "semibold", s.group), s.items)).flatten(),
  )))
}

#if data.education.len() > 0 {
  section("Education", block(inset: (top: 6 * px), { for e in data.education { education(e) } }))
}

#if data.activities.len() > 0 {
  section("Activities", block(inset: (top: 6 * px), { for e in data.activities { activity(e) } }))
}
