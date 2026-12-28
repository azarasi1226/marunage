#title[総勘定元帳]
#set text(size: 8.5pt)
#for a in data.ledger.accounts {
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
