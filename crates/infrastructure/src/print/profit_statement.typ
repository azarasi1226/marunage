#title[損益計算書]
#let form = data.profit
#let line = table.vline(stroke: thin)
#let head(..names) = (
  table.hline(stroke: bold),
  table.header(..names.pos().map(n => align(center, n))),
  table.hline(stroke: thin),
)
#let total(name, amount) = (strong(name), num(strong(amount)), rule)
#let rows(part) = for (name, amount) in part.rows { (pad(left: 1em, name), num(amount), rule) }
#grid(
  columns: (98mm, 1fr),
  column-gutter: 8mm,
  {
    v(5.5mm)
    table(
      columns: (1fr, 32mm),
      stroke: none,
      inset: (x: 2mm, y: 1.6mm),
      ..head[科目][金額],
      ..total([売上(収入)金額(雑収入を含む)], form.sales),
      ..total([売上原価], form.goods.total),
      ..rows(form.goods),
      ..total([経費], form.costs.total),
      ..rows(form.costs),
      ..for (name, amount) in form.rare { total(name, amount) },
      ..total([青色申告特別控除前の所得金額], form.gain),
      table.hline(stroke: bold),
      table.vline(x: 1, stroke: thin),
    )
  },
  {
    align(center, block(height: 5.5mm, above: 0mm, below: 0mm)[月別売上(収入)金額と仕入金額])
    table(
      columns: (24mm, 1fr, 1fr),
      stroke: none,
      inset: (x: 2mm, y: 1.6mm),
      ..head[月][売上][仕入],
      ..for (i, (sales, bought)) in form.months.enumerate() {
        (align(center)[#(i + 1)月], num(sales), num(bought), rule)
      },
      align(center)[家事消費等], num(form.home), [], rule,
      align(center)[雑収入], num(form.other), [], rule,
      align(center, strong[計]), num(strong(form.sales)), num(strong(form.bought)),
      table.hline(stroke: bold),
      table.vline(x: 1, stroke: thin),
      table.vline(x: 2, stroke: thin),
    )
  },
)
