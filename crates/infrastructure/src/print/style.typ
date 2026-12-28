#let data = json(bytes(sys.inputs.data))
#let year = str(data.year)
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
      [#data.made 作成],
      [#counter(page).display() / #counter(page).final().first()],
      align(right, if data.closed [] else [締める前の数字です]),
    )
  },
)

#set document(title: year + "年 帳簿と決算書")
#show heading: it => it.body
#let from = [#year#[]年1月1日]
#let until = [#year#[]年12月31日]

#let banner(name, below) = align(center, {
  block(stroke: (bottom: 0.7pt), inset: (x: 8mm, bottom: 1.8mm), below: 2mm, text(size: 16pt, weight: "bold", tracking: 0.2em, name))
  below
})
// 表の始まり。前の表があれば、ページを変える。目次から飛べるように、見出しにする
#let title(name, below) = {
  pagebreak(weak: true)
  banner([#heading(name) <sheet>], below)
  v(2mm)
}
#let num(s) = align(right, s)

#let rule = table.hline(stroke: thin)
// 罫線で囲む表の見出し
#let head(..names) = (
  table.hline(stroke: bold),
  table.header(..names.pos().map(n => align(center, n))),
  table.hline(stroke: thin),
)
