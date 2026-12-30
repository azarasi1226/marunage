"""crates/infrastructure/migrations/ のSQLから docs/er.html を作る。 実行: python3 tools/gen_er.py"""
import html, pathlib, re, sqlite3
ROOT = pathlib.Path(__file__).parent.parent
SQL = "".join(p.read_text("utf-8") for p in sorted((ROOT / "crates/infrastructure/migrations").glob("*.sql")))
e = html.escape
# 図での置き場所。表を足したらここにも足す(足し忘れるとエラーになる)
GROUPS = [
    ("集める", ["sources", "source_items"]),
    ("下書き", ["change_sets", "drafts", "draft_lines"]),
    ("帳簿", ["entries", "entry_revisions", "entry_lines"]),
    ("科目と決算書", ["statement_lines", "accounts", "business_ratios", "closings", "closing_balances"]),
]
ALONE = ["chats", "chat_messages", "watches", "watch_skips", "distinct_names", "distinct_entries", "stocks", "setting_log", "preferences"]
# 線が重なるので図では省き、欄の「→」だけで示す関係
SKIP = {("draft_lines", "accounts"), ("closing_balances", "accounts")}

title = dict(re.findall(r"^-- @ (\w+) (.+)$", SQL, re.M))
notes = {}
for name, body in re.findall(r"CREATE TABLE (\w+) \((.*?)\n\) STRICT;", SQL, re.S):
    notes[name] = dict(re.findall(r"^  (\w+)\s+(?:TEXT|INTEGER)\b.*?-- (.+)$", body, re.M))
for name, col, note in re.findall(r"^ALTER TABLE (\w+) ADD COLUMN (\w+) .*?; -- (.+)$", SQL, re.M):
    notes[name][col] = note
for name, col in re.findall(r"^ALTER TABLE (\w+) DROP COLUMN (\w+);", SQL, re.M):
    del notes[name][col]
for old, new in re.findall(r"^ALTER TABLE (\w+) RENAME TO (\w+);$", SQL, re.M):  # 作り直した表
    notes[new] = notes.pop(old)
db = sqlite3.connect(":memory:"); db.executescript(SQL)
tables = [r[0] for r in db.execute("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%'")]
placed = [t for _, g in GROUPS for t in g] + ALONE
assert sorted(tables) == sorted(placed), set(tables) ^ set(placed)
cols, fks = {}, {}
for t in tables:
    cols[t] = [dict(name=r[1], type=r[2], null=not r[3] and not r[5], pk=bool(r[5])) for r in db.execute(f"PRAGMA table_info({t})")]
    assert set(notes[t]) == {c["name"] for c in cols[t]}, (t, "説明のない欄がある")
    g = {}
    for r in db.execute(f"PRAGMA foreign_key_list({t})"): g.setdefault(r[0], (r[2], []))[1].append(r[3])
    fks[t] = list(g.values())

W, GAP, HEAD, ROW, VGAP, TOP = 300, 76, 52, 25, 44, 48
pos = {}
for i, (_, g) in enumerate(GROUPS):
    y = TOP
    for t in g:
        h = HEAD + ROW * len(cols[t]) + 8
        pos[t] = (i, i * (W + GAP) + 8, y, h); y += h + VGAP
width = len(GROUPS) * (W + GAP) - GAP + 16
height = max(p[2] + p[3] for p in pos.values()) + 10
ry = lambda t, c: pos[t][2] + HEAD + ROW * [x["name"] for x in cols[t]].index(c) + ROW / 2
s, lane = [], {}
def unique(t, cs):  # 1対1の関係か(条件つきの一意は数えない)
    return any(i[2] and not i[4] and [c[2] for c in db.execute(f"PRAGMA index_info({i[1]})")] == cs for i in db.execute(f"PRAGMA index_list({t})"))
def one(x, y, d): return f'M{x+7*d} {y-6}v12M{x} {y}H{x+10*d}'
def many(x, y, d):  # 多の側のしるし(鳥の足)
    return f'M{x} {y-6}L{x+10*d} {y}L{x} {y+6}M{x} {y}H{x+10*d}'
for t in pos:
    for ref, cs in fks[t]:
        if ref == t or (t, ref) in SKIP: continue
        ci, cx, cy, _ = pos[t]; pi, px, py, ph = pos[ref]
        a = ry(t, cs[0]); b = py + 26
        if ci == pi:  # 縦に並ぶ表
            if cy > py: p = f'M{cx+W/2} {py+ph}V{cy-10}M{cx+W/2-6} {cy}L{cx+W/2} {cy-10}L{cx+W/2+6} {cy}M{cx+W/2} {cy-10}V{cy}M{cx+W/2-6} {py+ph+7}h12'
            else: raise SystemExit(f"{ref} を {t} より上に置く")
        else:
            left = pi < ci  # 親が左
            gutter = min(ci, pi) if left else ci
            n = lane.get(gutter, 0); lane[gutter] = n + 1
            mx = 8 + gutter * (W + GAP) + W + 22 + 12 * (n % 4)
            x1, x2, d = (cx, px + W, -1) if left else (cx + W, px, 1)
            b += 14 * (n % 2)
            p = (one if unique(t, cs) else many)(x1, a, d) + f'M{x1+10*d} {a}H{mx}V{b}H{x2}M{x2-7*d} {b-6}v12'
        s.append(f'<path class="rel" d="{p}"><title>{e(title[t])} → {e(title[ref])}</title></path>')
for i, (g, _) in enumerate(GROUPS): s.append(f'<text class="grp" x="{i*(W+GAP)+8}" y="26">{g}</text>')
for t, (_, x, y, h) in pos.items():
    ref = {c: r for r, cs in fks[t] for c in cs}
    s.append(f'<a href="#{t}"><rect class="box{" book" if t.startswith(("entr", "clos")) else ""}" x="{x}" y="{y}" width="{W}" height="{h}" rx="8"/>'
             f'<text class="tt" x="{x+14}" y="{y+22}">{e(title[t])}</text><text class="tn" x="{x+14}" y="{y+40}">{t}</text></a>')
    for k, c in enumerate(cols[t]):
        yy = y + HEAD + ROW * k + 17
        s.append(f'<text class="col{" pk" if c["pk"] else ""}" x="{x+14}" y="{yy}">{c["name"]}</text>'
                 f'<text class="mk" x="{x+W-12}" y="{yy}" text-anchor="end">{"主キー" if c["pk"] else ""}{" → " + e(title[ref[c["name"]]]) if c["name"] in ref else ""}</text>')

def table(t):
    ref = {c: r for r, cs in fks[t] for c in cs}
    rows = "".join(f'<tr><td><code>{c["name"]}</code></td><td>{e(notes[t][c["name"]])}</td><td>{"文字" if c["type"]=="TEXT" else "整数"}</td>'
        f'<td>{"可" if c["null"] else "不可"}</td><td>{"主キー" if c["pk"] else ""}{" " if c["pk"] and c["name"] in ref else ""}'
        + (f'<a href="#{ref[c["name"]]}">{e(title[ref[c["name"]]])}</a>を指す' if c["name"] in ref else "") + "</td></tr>" for c in cols[t])
    return (f'<h3 id="{t}">{e(title[t])} <code>{t}</code></h3><div class="scroll"><table><thead><tr><th>欄</th><th>内容</th><th>型</th><th>空欄</th><th>キー</th></tr></thead><tbody>{rows}</tbody></table></div>')
defs = "".join(f"<h2>{g}</h2>" + "".join(map(table, ts)) for g, ts in GROUPS + [("そのほか", ALONE)])
(ROOT / "docs/er.html").write_text(f'''<!DOCTYPE html>
<!-- tools/gen_er.py が作るファイル。直接編集しない -->
<html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ER図</title><link rel="stylesheet" href="style.css">
<style>
.er{{overflow-x:auto;padding:24px max(2vw,16px)}}.er svg{{display:block;margin:auto;min-width:1100px;width:100%;max-width:{width}px;height:auto}}
.box{{fill:var(--bg);stroke:var(--sub)}}.book{{fill:var(--soft);stroke:var(--link);stroke-width:2.5}}.rel{{fill:none;stroke:var(--link);stroke-width:1.8}}
svg text{{fill:var(--ink);font-size:14px}}svg .grp{{font-size:20px;font-weight:700}}svg .tt{{font-size:16px;font-weight:700}}svg .tn,svg .mk{{fill:var(--sub);font-size:12.5px}}
svg .col,svg .tn{{font-family:"Cascadia Code",Consolas,monospace}}svg .pk{{font-weight:700}}
</style></head><body>
<header><nav><a href="index.html">全体</a><a href="progress.html">進み具合</a><a href="features.html">機能</a><a href="accounting.html">会計の決まり</a><a href="domain.html">ドメインモデル</a><a href="review.html">承認画面</a><a href="editing.html">直すときの決まり</a><a href="mistakes.html">ミスチェック</a><a href="closing.html">年を締める</a><a href="data-format.html">データ形式</a><a href="er.html" aria-current="page">ER図</a><a href="tech.html">技術選定</a><a href="architecture.html">コードの構成</a></nav>
<h1>ER図</h1></header>
<div class="er" tabindex="0" role="region" aria-label="ER図"><svg viewBox="0 0 {width} {height}" role="img" aria-label="表の関係。内容は下の表の定義と同じ">{"".join(s)}</svg></div>
<main>
<p>枝分かれは「多」、短い棒は「1」。緑の太枠は追記だけできる表。<code>draft_lines</code>、<code>closing_balances</code>から<code>accounts</code>への線は省略。</p>
<p><code>crates/infrastructure/migrations/</code>から<code>python3 tools/gen_er.py</code>で生成。</p>
{defs}
</main></body></html>
''', "utf-8")
print("docs/er.html", len(tables), "表")
