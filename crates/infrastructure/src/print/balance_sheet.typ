#title[貸借対照表]
// 見出しの行と、その下の科目
#let part(p) = {
  let money(i) = (num(i.opening), num(i.amount))
  let top = table.hline(stroke: 0.7pt + black)
  (top, text(weight: "bold", p.name), [], ..money(p).map(m => text(weight: "bold", m)), table.hline(stroke: thin))
  for i in p.items { (pad(left: 1em, i.name), small(i.formal), ..money(i)) }
}
#let side(..parts, rest: ()) = table(
  columns: (1fr, auto, 21mm, 21mm),
  stroke: none,
  inset: (x: 1mm, y: 1.7mm),
  [], [], num(small[1月1日]), num(small[12月31日]),
  ..parts.pos().map(p => part(p)).flatten(),
  ..rest,
)
#let gain = (pad(left: 1em)[今年の利益], [], [], num(data.balance.gain))
#grid(
  columns: (1fr, 1fr),
  column-gutter: 6mm,
  side(data.balance.assets),
  side(data.balance.debts, data.balance.capital, rest: gain),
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
  sum(data.balance.assets.opening, data.balance.assets.amount), sum(data.balance.opening, data.balance.amount),
)
