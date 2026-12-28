#title[損益計算書]
#table(
  columns: (1fr, 1fr, 32mm),
  stroke: none,
  inset: (x: 2mm, y: 1.7mm),
  ..data.statements.profit.map(p => part(p, 3)).flatten(),
  table.hline(stroke: bold),
  text(size: 11pt, weight: "bold")[利益], small[青色申告特別控除前の所得金額], num(text(size: 11pt, weight: "bold", data.statements.gain)),
  table.hline(stroke: bold),
)
