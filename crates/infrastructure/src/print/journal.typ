#title[仕訳帳]
#set text(size: 8.5pt)
#table(
  columns: (10mm, 11mm, 1fr, 26mm, 20mm, 26mm, 20mm),
  column-gutter: (0mm, 0mm, 0mm, 0mm, 3mm, 0mm),
  stroke: none,
  inset: (x: 1mm, y: 1.4mm),
  table.header(..heads[番号][日付][摘要][借方], num(small[金額]), small[貸方], num(small[金額]), table.hline(stroke: bold)),
  ..for r in data.ledger.journal {
    for i in range(calc.max(r.debits.len(), r.credits.len())) {
      let leg(legs) = if i < legs.len() { (legs.at(i).at(0), num(legs.at(i).at(1))) } else { ([], []) }
      let first = if i == 0 {
        (r.no, r.date, { r.summary; if r.partner != "" { h(0.6em); small(r.partner) } })
      } else { ([], [], []) }
      (..first, ..leg(r.debits), ..leg(r.credits))
    }
    (rule,)
  },
  table.hline(stroke: bold),
  [], [], strong[合計], [], num(strong(data.ledger.debit)), [], num(strong(data.ledger.credit)),
)
