"""docs/features/review.html の「カードの早見表」と、承認待ちの画面のずれを見つける。 実行: python3 tools/test_review.py"""
import html, pathlib, re, unittest
ROOT = pathlib.Path(__file__).parent.parent
read = lambda path: (ROOT / path).read_text("utf-8")
CARDS, SCREEN = read("crates/presentation/src/review/cards.rs"), read("crates/presentation/ui/review.slint")
DOC = read("docs/features/review.html")

def find(pattern, text):
    found = re.search(pattern, text, re.S)
    assert found, f"コードの形が変わったので、このテストも直す: {pattern}"
    return found[1]

def table():
    """カードの名前ごとの、1枚のときと束のときの欄"""
    body = find(r'<h2 id="cards">.*?<tbody>(.*?)</tbody>', DOC)
    rows = [re.findall(r"<td[^>]*>(.*?)</td>", row) for row in re.findall(r"<tr>(.*?)</tr>", body)]
    return {name: cells for name, *cells in ([html.unescape(re.sub(r"<[^>]+>", "", c)) for c in row[-3:]] for row in rows)}

def cards():
    """コードにあるカードの名前と、その理由と種類"""
    reasons = re.findall(r'Some\(Error::\w+.*?=> \(Need::(\w+), (?:format!\()?"(.*?)"', find(r"pub fn need\((.*?)\n}", CARDS))
    kinds = re.findall(r'"(.*?)"', find(r"names: \[(\"確認が必要.*?)\]", read("crates/presentation/ui/parts.slint")))
    return {**{name.split("が{n}枚")[0]: (need.lower(), 0) for need, name in reasons}, **{k: ("none", i) for i, k in enumerate(kinds) if i}}

def holds(condition, need, kind, many):
    """画面の条件が、そのカードで成り立つか。個人のお金かどうかでは見ない"""
    names = {"root.special": str(holds(find(r"property <bool> special: (.*?);", SCREEN).replace("card.", "root.card."), need, kind, many) if "root.special" in condition else False),
             "root.card.need": repr(need), "root.card.kind": str(kind), "root.card.own": "False", "root.many": str(many), "&&": " and ", "||": " or "}
    for a, b in names.items(): condition = condition.replace(a, b)
    return eval(re.sub(r"!(?!=)", " not ", re.sub(r"Need\.(\w+)", r"'\1'", condition)))

def buttons(need, kind, many):
    """そのカードに出るボタン"""
    view = find(r"component CardView (.*?)\n}", SCREEN)
    row = find(r"(            if root\.card\.kind == 3 \|\|.*?\n            })", view)
    if not holds(find(r"if (.*?): HorizontalLayout", row), need, kind, many): return []
    shown = []
    for condition, text in re.findall(r"if ([^\n]*?): Button \{ text: (.*?); needed", row):
        if holds(condition, need, kind, many):
            words = re.findall(r'"(.*?)"', text)
            shown.append(words[0] if "root.many" in text and many else words[-1])
    return shown

class Review(unittest.TestCase):
    def test_every_card_is_listed(self):
        self.assertEqual(list(table()), list(cards()))

    def test_buttons(self):
        for name, (need, kind) in cards().items():
            alone = need in self.alone()
            for cell, many in zip(table()[name], [False, True]):
                with self.subTest(name, many=many):
                    if many: self.assertEqual(cell == "束にならない", alone)
                    if not (many and alone):
                        self.assertEqual([b.lstrip("○") for b in re.findall("「(.*?)」", cell)], buttons(need, kind, many))

    def alone(self):
        """束にしないもの。ほかに、空欄が2つ以上あるものも束にしない"""
        rule = find(r"pub fn stands_alone\((.*?)\n}", CARDS)
        return {n.lower() for n in re.findall(r"Need::(\w+)", rule)} | {"summary" for _ in re.findall(r"b\.summary \|\|", rule)}

if __name__ == "__main__": unittest.main()
