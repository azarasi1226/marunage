#let data = json(bytes(sys.inputs.data))
#let head = data.head
#let body = data.body
#let note = luma(95)
#let thin = 0.4pt + luma(170)
#let bold = 0.9pt + black

#set text(font: sys.inputs.font, size: 9pt, lang: "ja", cjk-latin-spacing: none)
#set page(
  paper: "a4",
  margin: (x: 16mm, top: 16mm, bottom: 18mm),
  footer: context {
    set text(size: 8pt, fill: note)
    grid(
      columns: (1fr, auto, 1fr),
      [#head.made 作成],
      [#counter(page).display() / #counter(page).final().first()],
      align(right, if head.closed [] else [締める前の数字です]),
    )
  },
)

#let title(name) = {
  text(size: 16pt, weight: "bold", name)
  h(1em)
  [#head.year#[]年1月1日 〜 12月31日]
  v(4mm)
}
#let num(s) = align(right, s)
#let small(s) = text(size: 8pt, fill: note, s)
