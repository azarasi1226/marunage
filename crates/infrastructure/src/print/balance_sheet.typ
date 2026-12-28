#title[貸借対照表]
#let side(..parts, rest: ()) = table(
  columns: (1fr, auto, 21mm, 21mm),
  stroke: none,
  inset: (x: 1mm, y: 1.7mm),
  [], [], num(small[1月1日]), num(small[12月31日]),
  ..parts.pos().map(p => part(p, 4)).flatten(),
  ..rest,
)
#let gain = (pad(left: 1em)[今年の利益], [], [], num(data.statements.gain))
#grid(
  columns: (1fr, 1fr),
  column-gutter: 6mm,
  side(data.statements.assets),
  side(data.statements.debts, data.statements.capital, rest: gain),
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
  sum(data.statements.assets.opening, data.statements.assets.amount), sum(data.statements.opening, data.statements.amount),
)
