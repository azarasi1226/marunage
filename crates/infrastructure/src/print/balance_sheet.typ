#title([貸借対照表])[#until 現在]
#let form = data.balance
#let part(name, p) = {
  (strong(name), num(strong(p.opening)), num(strong(p.amount)), rule)
  for (name, opening, amount) in p.rows {
    // 長い名前も1行に収める
    let size = if name.clusters().len() > 12 { 7.5pt } else { 9pt }
    (pad(left: 1em, text(size: size, name)), num(opening), num(amount), rule)
  }
}
#let side(sum, ..rows) = table(
  columns: (1fr, 21mm, 21mm),
  stroke: none,
  inset: (x: 1.5mm, y: 1.6mm),
  ..head[科目][1月1日][12月31日],
  ..rows.pos().flatten(),
  table.hline(stroke: bold),
  align(center, strong[合計]), ..sum.map(n => num(strong(n))),
  table.hline(stroke: bold),
  table.vline(x: 1, stroke: thin),
  table.vline(x: 2, stroke: thin),
)
// 左右の行の数をそろえ、合計を並べる。空いた行は、負債と資本の間に入れる
#let left = form.assets.rows.len() + 1
#let right = form.debts.rows.len() + form.capital.rows.len() + 2
#let blank(n) = range(calc.max(n, 0)).map(_ => ([#sym.space.nobreak], [], [], rule)).flatten()
#grid(
  columns: (1fr, 1fr),
  column-gutter: 6mm,
  side(form.left, part([資産の部], form.assets), blank(right - left)),
  side(form.right, part([負債の部], form.debts), blank(left - right), part([資本の部], form.capital)),
)
