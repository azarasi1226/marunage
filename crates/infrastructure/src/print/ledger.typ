#set document(title: str(head.year) + "年 帳簿")
#set text(size: 8.5pt)
#let rule = table.hline(stroke: thin)
#let heads(..names) = names.pos().map(n => small(n))

#title[仕訳帳]
#table(
  columns: (10mm, 11mm, 1fr, 26mm, 20mm, 26mm, 20mm),
  column-gutter: (0mm, 0mm, 0mm, 0mm, 3mm, 0mm),
  stroke: none,
  inset: (x: 1mm, y: 1.4mm),
  table.header(..heads[番号][日付][摘要][借方], num(small[金額]), small[貸方], num(small[金額]), table.hline(stroke: bold)),
  ..for r in body.journal {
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
  [], [], strong[合計], [], num(strong(body.debit)), [], num(strong(body.credit)),
)

#pagebreak(weak: true)
#title[総勘定元帳]
#for a in body.accounts {
  table(
    columns: (10mm, 11mm, 1fr, 30mm, 21mm, 21mm, 22mm),
    stroke: none,
    inset: (x: 1mm, y: 1.4mm),
    // ページが変わっても、どの科目か分かるようにする
    table.header(
      table.cell(colspan: 7, inset: (x: 1mm, y: 2mm), text(size: 11pt, weight: "bold", a.name)),
      ..heads[番号][日付][摘要][相手の科目], num(small[借方]), num(small[貸方]), num(small[残高]),
      table.hline(stroke: bold),
    ),
    ..for r in a.rows {
      (r.at(0), r.at(1), r.at(2), r.at(3), num(r.at(4)), num(r.at(5)), num(r.at(6)), rule)
    },
    [], [], strong[合計], [], num(strong(a.debit)), num(strong(a.credit)), num(strong(a.balance)),
  )
  v(5mm)
}
