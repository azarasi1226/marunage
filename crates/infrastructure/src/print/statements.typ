#set document(title: str(head.year) + "年 決算書")

// 見出しの行と、その下の科目
#let part(p, columns) = {
  let money(i) = if columns == 4 { (num(i.opening), num(i.amount)) } else { (num(i.amount),) }
  let top = table.hline(stroke: 0.7pt + black)
  (top, text(weight: "bold", p.name), [], ..money(p).map(m => text(weight: "bold", m)), table.hline(stroke: thin))
  for i in p.items { (pad(left: 1em, i.name), small(i.formal), ..money(i)) }
}

#title[損益計算書]
#table(
  columns: (1fr, 1fr, 32mm),
  stroke: none,
  inset: (x: 2mm, y: 1.7mm),
  ..body.profit.map(p => part(p, 3)).flatten(),
  table.hline(stroke: bold),
  text(size: 11pt, weight: "bold")[利益], small[青色申告特別控除前の所得金額], num(text(size: 11pt, weight: "bold", body.gain)),
  table.hline(stroke: bold),
)

#pagebreak()

#title[貸借対照表]
#let side(..parts, rest: ()) = table(
  columns: (1fr, auto, 21mm, 21mm),
  stroke: none,
  inset: (x: 1mm, y: 1.7mm),
  [], [], num(small[1月1日]), num(small[12月31日]),
  ..parts.pos().map(p => part(p, 4)).flatten(),
  ..rest,
)
#let gain = (pad(left: 1em)[今年の利益], [], [], num(body.gain))
#grid(
  columns: (1fr, 1fr),
  column-gutter: 6mm,
  side(body.assets),
  side(body.debts, body.capital, rest: gain),
)
#let sum(opening, amount) = table(
  columns: (1fr, 21mm, 21mm),
  stroke: none,
  inset: (x: 1mm, y: 1.7mm),
  table.hline(stroke: bold),
  strong[合計], num(strong(opening)), num(strong(amount)),
)
#grid(
  columns: (1fr, 1fr),
  column-gutter: 6mm,
  sum(body.assets.opening, body.assets.amount), sum(body.opening, body.amount),
)
