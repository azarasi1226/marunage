#title([仕訳帳])[#from 〜 #until]
#table(
  columns: (7mm, 7mm, 11mm, 27mm, 21mm, 27mm, 21mm, 1fr),
  stroke: none,
  inset: (x: 1.2mm, y: 1.4mm),
  table.hline(stroke: bold),
  table.header(
    ..(([月], 2), ([日], 2), ([番号], 2)).map(((n, r)) => table.cell(rowspan: r, align: center + horizon, n)),
    table.cell(colspan: 2, align: center)[借方],
    table.cell(colspan: 2, align: center)[貸方],
    table.cell(rowspan: 2, align: center + horizon)[摘要],
    table.hline(start: 3, end: 7, stroke: thin),
    ..([科目], [金額], [科目], [金額]).map(n => align(center, n)),
    table.hline(stroke: bold),
  ),
  ..for r in data.ledger.journal {
    let count = calc.max(r.debits.len(), r.credits.len())
    for i in range(count) {
      let leg(legs) = if i < legs.len() { (legs.at(i).at(0), num(legs.at(i).at(1))) } else { ([], []) }
      let first = if i == 0 { (..r.date.map(num), num(r.no)) } else { ([], [], []) }
      (..first, ..leg(r.debits), ..leg(r.credits))
      // 摘要が長くても、科目の行の間は空けない
      if i == 0 {
        (table.cell(rowspan: count, { r.summary; if r.partner != "" { text(fill: note, " / " + r.partner) } }),)
      }
    }
    (rule,)
  },
  table.hline(stroke: bold),
  table.cell(colspan: 4, align(center, strong[合計])), num(strong(data.ledger.debit)), [], num(strong(data.ledger.credit)), [],
  table.hline(stroke: bold),
  ..range(1, 8).map(x => table.vline(x: x, stroke: thin)),
)
