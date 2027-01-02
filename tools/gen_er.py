"""crates/infrastructure/migrations/init.sql から docs/tech/er.html を作る。 実行: python3 tools/gen_er.py"""
import html, pathlib, re, sqlite3
ROOT = pathlib.Path(__file__).parent.parent
SQL = (ROOT / "crates/infrastructure/migrations/init.sql").read_text("utf-8")
e = html.escape
# 図での置き場所。左の列から順に、まとまりを上から並べる。表を足したらここにも足す(足し忘れるとエラーになる)
COLUMNS = [
    [("集める", ["sources", "source_items"]), ("チャット", ["chats", "chat_messages"])],
    [("下書き", ["change_sets", "drafts", "draft_lines", "distinct_drafts"]), ("ミスチェック", ["distinct_entries", "distinct_names", "watches", "watch_skips"])],
    [("帳簿", ["entries", "entry_revisions", "entry_lines"]), ("設定", ["setting_log", "preferences"])],
    [("科目と決算書", ["accounts", "business_ratios", "stocks", "closings", "closing_balances"])],
]
GROUPS = [g for column in COLUMNS for g in column]
# 線が重なるので図では省き、欄の「→」だけで示す関係
SKIP = {("draft_lines", "accounts"), ("distinct_drafts", "drafts"), ("closing_balances", "accounts")}

title = dict(re.findall(r"^-- @ (\w+) (.+)$", SQL, re.M))
notes = {}
for name, body in re.findall(r"CREATE TABLE (\w+) \((.*?)\n\) STRICT;", SQL, re.S):
    notes[name] = dict(re.findall(r"^  (\w+)\s+(?:TEXT|INTEGER)\b.*?-- (.+)$", body, re.M))
db = sqlite3.connect(":memory:"); db.executescript(SQL)
tables = [r[0] for r in db.execute("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%'")]
placed = [t for _, g in GROUPS for t in g]
assert sorted(tables) == sorted(placed), set(tables) ^ set(placed)
cols, fks = {}, {}
for t in tables:
    cols[t] = [dict(name=r[1], type=r[2], null=not r[3] and not r[5], pk=bool(r[5])) for r in db.execute(f"PRAGMA table_info({t})")]
    assert set(notes[t]) == {c["name"] for c in cols[t]}, (t, "説明のない欄がある")
    g = {}
    for r in db.execute(f"PRAGMA foreign_key_list({t})"): g.setdefault(r[0], (r[2], []))[1].append(r[3])
    fks[t] = list(g.values())

# 変更も削除もできない表。SQLのトリガーから決める。条件つきで止める表は、いつ止めるかをここに書く
def stops(act, when): return set(re.findall(rf"^CREATE TRIGGER \w+ BEFORE {act} ON (\w+)\s+{when}", SQL, re.M))
fixed = stops("UPDATE", "BEGIN") & stops("DELETE", "BEGIN")
later = stops("UPDATE", "WHEN") & stops("DELETE", "WHEN")
WHEN = {"drafts": "承認・却下後は", "draft_lines": "承認・却下後は", "distinct_drafts": "承認・却下後は", "business_ratios": "締めた年は", "stocks": "締めた年は"}
assert later == set(WHEN), later ^ set(WHEN)
lock = {**{t: "変更・削除不可" for t in fixed}, **{t: WHEN[t] + "変更不可" for t in later}}

W, GAP, HEAD, ROW, VGAP, TOP, GROUP = 300, 76, 52, 25, 44, 48, 52
pos, heads = {}, []
for i, column in enumerate(COLUMNS):
    y = TOP
    for g, ts in column:
        if y > TOP: y += GROUP
        heads.append((g, i * (W + GAP) + 8, y - 22))
        for t in ts:
            h = HEAD + ROW * len(cols[t]) + 8
            pos[t] = (i, i * (W + GAP) + 8, y, h); y += h + VGAP
width = len(COLUMNS) * (W + GAP) - GAP + 16
height = max(p[2] + p[3] for p in pos.values()) + 10
ry = lambda t, c: pos[t][2] + HEAD + ROW * [x["name"] for x in cols[t]].index(c) + ROW / 2
s, lane = [], {}
def unique(t, cs):  # 1対1の関係か(条件つきの一意は数えない)
    return any(i[2] and not i[4] and [c[2] for c in db.execute(f"PRAGMA index_info({i[1]})")] == cs for i in db.execute(f"PRAGMA index_list({t})"))
def one(x, y, d): return f'M{x+7*d} {y-6}v12M{x} {y}H{x+10*d}'
def many(x, y, d):  # 多の側のしるし(鳥の足)
    return f'M{x} {y-6}L{x+10*d} {y}L{x} {y+6}M{x} {y}H{x+10*d}'
for t in pos:
    drawn = set()
    for ref, cs in fks[t]:
        if ref == t or (t, ref) in SKIP or ref in drawn: continue
        drawn.add(ref)  # 同じ表を2つの欄で指すときも、線は1本にする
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
for g, x, y in heads: s.append(f'<text class="grp" x="{x}" y="{y}">{g}</text>')
for t, (_, x, y, h) in pos.items():
    ref = {c: r for r, cs in fks[t] for c in cs}
    s.append(f'<a href="#{t}"><rect class="box" x="{x}" y="{y}" width="{W}" height="{h}" rx="8"/>'
             f'<text class="tt" x="{x+14}" y="{y+22}">{e(title[t])}</text><text class="tn" x="{x+14}" y="{y+40}">{t}</text></a>')
    if t in lock:
        kx, ky = x + W - 22, y + 30
        s.append(f'<text class="lk" x="{kx-5}" y="{y+40}" text-anchor="end">{lock[t]}</text>'
                 f'<path class="key" d="M{kx} {ky+4}h10v7h-10z"/><path class="arc" d="M{kx+2} {ky+4}v-2a3 3 0 0 1 6 0v2"/>')
    for k, c in enumerate(cols[t]):
        yy = y + HEAD + ROW * k + 17
        s.append(f'<text class="col{" pk" if c["pk"] else ""}" x="{x+14}" y="{yy}">{c["name"]}</text>'
                 f'<text class="mk" x="{x+W-12}" y="{yy}" text-anchor="end">{"主キー" if c["pk"] else ""}{" → " + e(title[ref[c["name"]]]) if c["name"] in ref else ""}</text>')

def table(t):
    ref = {c: r for r, cs in fks[t] for c in cs}
    rows = "".join(f'<tr><td><code>{c["name"]}</code></td><td>{e(notes[t][c["name"]])}</td><td>{"文字" if c["type"]=="TEXT" else "整数"}</td>'
        f'<td>{"可" if c["null"] else "不可"}</td><td>{"主キー" if c["pk"] else ""}{" " if c["pk"] and c["name"] in ref else ""}'
        + (f'<a href="#{ref[c["name"]]}">{e(title[ref[c["name"]]])}</a>を指す' if c["name"] in ref else "") + "</td></tr>" for c in cols[t])
    return (f'<h3 id="{t}">{e(title[t])} <code>{t}</code>{f' <span class="lk">{lock[t]}</span>' if t in lock else ""}</h3><div class="scroll"><table><thead><tr><th>欄</th><th>内容</th><th>型</th><th>空欄</th><th>キー</th></tr></thead><tbody>{rows}</tbody></table></div>')
defs = "".join(f"<h2>{g}</h2>" + "".join(map(table, ts)) for g, ts in GROUPS)
(ROOT / "docs/tech/er.html").write_text(f'''<!DOCTYPE html>
<!-- tools/gen_er.py が作るファイル。直接編集しない -->
<html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ER図</title><link rel="stylesheet" href="../style.css">
<style>
.er{{overflow-x:auto;padding:24px max(2vw,16px)}}.er svg{{display:block;margin:auto;min-width:1100px;width:100%;max-width:{width}px;height:auto}}
.box{{fill:var(--bg);stroke:var(--sub)}}.rel{{fill:none;stroke:var(--link);stroke-width:1.8}}
svg text{{fill:var(--ink);font-size:14px}}svg .grp{{font-size:20px;font-weight:700}}svg .tt{{font-size:16px;font-weight:700}}svg .tn,svg .mk{{fill:var(--sub);font-size:12.5px}}
svg .col,svg .tn{{font-family:"Cascadia Code",Consolas,monospace}}svg .pk{{font-weight:700}}
svg .lk{{fill:var(--link);font-size:12.5px;font-weight:700}}.key{{fill:var(--link)}}.arc{{fill:none;stroke:var(--link);stroke-width:1.6}}h3 .lk{{color:var(--link);font-size:13px;margin-left:8px}}
</style><script src="../menu.js" defer></script></head><body>
<main style="padding-bottom:0"><h1>ER図</h1></main>
<div class="er" tabindex="0" role="region" aria-label="ER図"><svg viewBox="0 0 {width} {height}" role="img" aria-label="表の関係。内容は下の表の定義と同じ">{"".join(s)}</svg></div>
<main>
<p>枝分かれは「多」、短い棒は「1」。<code>draft_lines</code>と<code>closing_balances</code>から<code>accounts</code>への線、<code>distinct_drafts</code>から<code>drafts</code>への線は省略。</p>
<p>鍵の付いた表は、変更も削除もできない。仕訳、年の締め、設定の履歴は、足したときから。下書きは、承認か却下をしたときから(却下は、承認待ちに戻すことだけできる)。家事按分と年末の在庫は、その年を締めている間。どれもデータベース側で止めている。</p>
<p><code>crates/infrastructure/migrations/init.sql</code>から<code>python3 tools/gen_er.py</code>で生成。</p>
{defs}
</main></body></html>
''', "utf-8")
print("docs/tech/er.html", len(tables), "表")
