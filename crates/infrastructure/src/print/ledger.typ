#if data.ledger.accounts.len() == 0 { title([総勘定元帳])[#from 〜 #until] }
#for (i, a) in data.ledger.accounts.enumerate() {
  // 科目ごとに、ページを分ける
  if i == 0 { title([総勘定元帳], text(size: 11pt, a.name)) } else {
    pagebreak()
    banner([総勘定元帳], text(size: 11pt, a.name))
    v(2mm)
  }
  place(hide(heading(level: 2, a.name)))
  // 行ごとの残高に付ける、この科目だけの印
  let left-of = label("left" + str(i))
  table(
    columns: (7mm, 7mm, 27mm, 1fr, 11mm, 21mm, 21mm, 7mm, 23mm),
    stroke: none,
    inset: (x: 1.2mm, y: 1.4mm),
    table.hline(stroke: bold),
    table.header(
      ..([月], [日], [相手科目], [摘要], [番号], [借方], [貸方], [], [残高]).map(n => align(center, n)),
      table.hline(stroke: bold),
      // 2ページ目からは、科目の名前と、前のページの終わりの残高を出す
      table.cell(colspan: 9, inset: 0mm, context {
        let before = query(selector(left-of).before(here()))
        if before.len() > 0 {
          let (side, left) = before.last().value
          set block(spacing: 0mm)
          grid(
            columns: (1fr, 7mm, 23mm),
            inset: (x: 1.2mm, y: 1.4mm),
            [#a.name 前ページから繰越], align(center, side), num(left),
          )
          line(length: 100%, stroke: thin)
        }
      }),
    ),
    ..for r in a.rows {
      let (date, other, summary, no, debit, credit, side, left) = r
      (..date.map(num), other, summary, num(no), num(debit), num(credit), align(center, side))
      ([#num(left)#metadata((side, left))#left-of], rule)
    },
    table.hline(stroke: bold),
    table.cell(colspan: 5, align(center, strong[合計])), num(strong(a.debit)), num(strong(a.credit)),
    align(center, a.balance.at(0)), num(strong(a.balance.at(1))),
    table.hline(stroke: bold),
    ..range(1, 9).map(x => table.vline(x: x, stroke: thin)),
  )
}
