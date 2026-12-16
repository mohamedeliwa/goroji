// The résumé PDF, built by `src/resume.rs` from content/about/.
// `data.json` holds the entries; text arrives as runs of plain strings, never as markup.

#let data = json("data.json")
#let accent = rgb("#c62828")
#let ink = rgb("#1a1a1a")
#let muted = rgb("#4d4d4d")

#set document(title: data.name + " – Résumé", author: data.name, date: none)
#set page(
  paper: "a4",
  margin: (x: 48pt, top: 42pt, bottom: 48pt),
  footer: context {
    set text(size: 8.5pt, fill: muted)
    h(1fr)
    counter(page).display("1 / 1", both: true)
  },
)
#set text(font: "Inter", size: 10.5pt, fill: ink, lang: "en")
#set par(leading: 0.5em, spacing: 0.7em)
#set list(indent: 1pt, body-indent: 6pt, spacing: 0.45em)

// One run of text with its style.
#let run(r) = {
  let c = [#r.text]
  if r.strong { c = strong(c) }
  if r.emph { c = emph(c) }
  if r.link != none { c = link(r.link, c) }
  c
}
#let runs(rs) = rs.map(run).join()

#let body(blocks) = for b in blocks {
  if b.kind == "list" {
    block(above: 5pt, below: 0pt, list(..b.items.map(runs)))
  } else {
    block(above: 5pt, below: 0pt, runs(b.runs))
  }
}

// `sticky` keeps a label on the same page as what follows it.
#let label(title) = block(above: 17pt, below: 4pt, sticky: true, text(
  font: "Space Grotesk",
  size: 10.5pt,
  weight: "bold",
  tracking: 1.3pt,
  fill: accent,
  upper(title),
))

#let entry(e) = block(above: 11pt, below: 0pt, breakable: false, {
  grid(
    columns: (1fr, auto),
    column-gutter: 12pt,
    {
      strong(e.title)
      if e.subtitle != "" [, #e.subtitle]
    },
    text(fill: muted, e.dates),
  )
  if e.place != "" { block(above: 3pt, below: 0pt, text(size: 9.5pt, fill: muted, e.place)) }
  body(e.body)
})

// Header
#block(width: 100%, inset: (bottom: 11pt), stroke: (bottom: 1.5pt + ink), below: 0pt, {
  text(font: "Space Grotesk", size: 25pt, weight: "bold", data.name)
  if data.headline != "" {
    block(above: 5pt, below: 0pt, text(size: 12pt, fill: rgb("#333333"), data.headline))
  }
  block(above: 7pt, below: 0pt, text(size: 9.5pt, fill: rgb("#333333"),
    data.contact.map(c => link(c.url, c.label)).join(h(12pt))))
})

#if data.summary.len() > 0 { block(above: 11pt, below: 0pt, body(data.summary)) }

#if data.experience.len() > 0 {
  label("Experience")
  for e in data.experience { entry(e) }
}

#if data.skills.len() > 0 {
  label("Skills")
  block(breakable: false, grid(
    columns: (78pt, 1fr),
    column-gutter: 12pt,
    row-gutter: 5pt,
    ..data.skills.map(s => (text(weight: "semibold", s.group), s.items)).flatten(),
  ))
}

#if data.education.len() > 0 {
  label("Education")
  for e in data.education { entry(e) }
}

#if data.activities.len() > 0 {
  label("Activities")
  for e in data.activities { entry(e) }
}
