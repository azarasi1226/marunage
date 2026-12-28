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
#show heading: it => { text(size: 16pt, weight: "bold", it.body); h(1em) }

// 表の始まり。前の表があれば、ページを変える
#let title(name) = {
  pagebreak(weak: true)
  // 見出しと期間を同じ行に置く
  grid(columns: (auto, 1fr), align: bottom, heading(name), [#data.year#[]年1月1日 〜 12月31日])
  v(2mm)
}
#let num(s) = align(right, s)
#let small(s) = text(size: 8pt, fill: note, s)

#let rule = table.hline(stroke: thin)
#let heads(..names) = names.pos().map(n => small(n))
// 罫線で囲む表の見出し
#let head(..names) = (
  table.hline(stroke: bold),
  table.header(..names.pos().map(n => align(center, n))),
  table.hline(stroke: thin),
)
