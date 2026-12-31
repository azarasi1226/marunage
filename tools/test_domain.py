"""docs/tech/domain.html と crates/domain のずれを見つける。 実行: python3 tools/test_domain.py"""
import pathlib, re, unittest
ROOT = pathlib.Path(__file__).parent.parent
SRC = "".join(p.read_text("utf-8") for p in (ROOT / "crates/domain/src").rglob("*.rs"))
DOC = (ROOT / "docs/tech/domain.html").read_text("utf-8")

class Domain(unittest.TestCase):
    def test_names(self):
        code = set(re.findall(r"^ *pub (?:struct|enum|trait|type) (\w+)", SRC, re.M)) - {"Error", "Result"}
        code |= set(re.findall(r"^id!\((?:\s*///.*\n)+\s*(\w+)", SRC, re.M))
        for body in re.findall(r"^pub trait \w+ \{(.*?)^\}", SRC, re.M | re.S):
            code |= set(re.findall(r"^    fn (\w+)", body, re.M))
        table = re.findall(r"<code>(\w+)</code>", DOC)
        figure = re.findall(r'<text class="c[ w]*"[^>]*>(\w+)<', DOC)
        self.assertEqual(code, set(table + figure))

if __name__ == "__main__": unittest.main()
