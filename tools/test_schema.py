"""crates/infrastructure/migrations/ のSQLの決まりを確かめる。 実行: python3 tools/test_schema.py"""
import pathlib, sqlite3, unittest
SQL = "".join(p.read_text("utf-8") for p in sorted((pathlib.Path(__file__).parent.parent / "crates/infrastructure/migrations").glob("*.sql")))

class Schema(unittest.TestCase):
    def setUp(self):
        self.c = sqlite3.connect(":memory:", isolation_level=None)
        self.addCleanup(self.c.close)
        self.c.execute("PRAGMA foreign_keys=ON")
        self.c.executescript(SQL)
        self.c.execute("DELETE FROM accounts")  # 番号を固定した科目でテストする
        self.c.execute("INSERT INTO accounts(id,name,kind,sort_order) VALUES (1,'水道光熱費','expense',1),(2,'普通預金','asset',2)")
        self.c.execute("INSERT INTO change_sets(id,title,created_by) VALUES (1,'6月分','test')")

    def put(self, no, rev, action, debit=5000, credit=5000, draft=None, date="2027-06-13"):
        c = self.c
        c.execute("BEGIN")
        try:
            if rev == 1: c.execute("INSERT INTO entries(no) VALUES (?)", (no,))
            if action != "delete":
                c.executemany("INSERT INTO entry_lines VALUES (?,?,?,?,?,?,?)",
                    [(no, rev, 1, "debit", 1, "水道光熱費", debit), (no, rev, 2, "credit", 2, "普通預金", credit)])
            c.execute("INSERT INTO entry_revisions(entry_no,rev,action,date,summary,origin,recorded_by,draft_id) VALUES (?,?,?,?,?,'human','me',?)",
                (no, rev, action, None if action == "delete" else date, None if action == "delete" else "電気代", draft))
            if draft: c.execute("UPDATE drafts SET status='approved',decided_at='x' WHERE id=?", (draft,))
            c.execute("COMMIT")
        except Exception:
            c.execute("ROLLBACK"); raise

    def draft(self, id, action, no=None, base=None, rule=None, month=None):
        self.c.execute("INSERT INTO drafts(id,change_set_id,action,entry_no,base_rev,reason,recurring_rule_id,recurring_month) VALUES (?,1,?,?,?,'r',?,?)", (id, action, no, base, rule, month))

    def ng(self, msg, f, *a, **k):
        with self.assertRaisesRegex(sqlite3.IntegrityError, msg): f(*a, **k)

    def balance(self):
        return dict(self.c.execute("SELECT account_name,SUM(CASE side WHEN 'debit' THEN amount ELSE -amount END) FROM current_lines GROUP BY 1"))

    def test_history(self):
        self.put(42, 1, "create"); self.put(42, 2, "update", 5200, 5200)
        self.assertEqual(self.balance(), {"水道光熱費": 5200, "普通預金": -5200})
        self.put(42, 3, "delete"); self.assertEqual(self.balance(), {})
        self.ng("この操作", self.put, 42, 4, "update")
        self.put(42, 4, "restore"); self.assertEqual(self.balance()["水道光熱費"], 5000)
        self.assertEqual(self.c.execute("SELECT COUNT(*) FROM entry_revisions").fetchone()[0], 4)

    def test_reject_bad_revision(self):
        self.ng("貸借", self.put, 1, 1, "create", 5000, 4000)
        self.ng("この操作", self.put, 1, 1, "update")
        self.ng("CHECK", self.put, 1, 1, "create", date="2027-02-30")
        self.assertEqual(self.c.execute("SELECT COUNT(*) FROM entries").fetchone()[0], 0)
        self.put(1, 1, "create")
        self.ng("続いて", self.put, 1, 3, "update")
        self.ng("この操作", self.put, 1, 2, "create")

    def test_append_only(self):
        self.put(1, 1, "create")
        for t, col in (("entries", "created_at"), ("entry_revisions", "summary"), ("entry_lines", "account_name")):
            self.ng("書き換え", self.c.execute, f"UPDATE {t} SET {col}='x'")
            self.ng("消せません", self.c.execute, f"DELETE FROM {t}")
        self.ng("足せません", self.c.execute, "INSERT INTO entry_lines VALUES (1,1,3,'debit',1,'x',1)")
        self.ng("書き換え", self.c.execute, "INSERT OR REPLACE INTO entries(no,created_at) VALUES (1,'x')")
        self.ng("続いて", self.c.execute, "INSERT OR REPLACE INTO entry_revisions(entry_no,rev,action,origin,recorded_by) VALUES (1,1,'delete','human','me')")

    def test_draft_approval(self):
        self.draft(1, "create"); self.put(1, 1, "create", draft=1)
        self.ng("決着", self.c.execute, "UPDATE drafts SET reason='x' WHERE id=1")
        self.ng("決着", self.c.execute, "INSERT INTO draft_lines VALUES (1,1,'debit',1,1)")
        self.ng("下書きと", self.put, 2, 1, "create", draft=1)
        self.draft(2, "update", 1, 1)
        self.ng("仕訳がない", self.c.execute, "UPDATE drafts SET status='approved',decided_at='x' WHERE id=2")
        self.put(1, 2, "update")  # 案のあとに人が直した
        self.ng("下書きと", self.put, 1, 3, "update", draft=2)

    def test_closing_records(self):
        c = self.c
        closed = lambda: [r[0] for r in c.execute("SELECT year FROM closed_years ORDER BY year")]
        c.execute("INSERT INTO closings(id,year,action) VALUES (1,2027,'close'),(2,2028,'close')")
        c.execute("INSERT INTO closing_balances VALUES (1,2,500)")
        self.assertEqual(closed(), [2027, 2028])
        c.execute("INSERT INTO closings(year,action) VALUES (2028,'reopen')")
        self.assertEqual(closed(), [2027])
        self.ng("書き換え", c.execute, "UPDATE closings SET year=2026")
        self.ng("書き換え", c.execute, "INSERT OR REPLACE INTO closing_balances VALUES (1,2,900)")
        self.ng("消せません", c.execute, "DELETE FROM closing_balances")
        self.ng("消せません", c.execute, "DELETE FROM closings")

    def test_monthly_once(self):
        self.c.execute("INSERT INTO recurring_rules(id,name,day_of_month,summary,start_month) VALUES (1,'家賃',27,'家賃','2027-01')")
        self.draft(1, "create", rule=1, month="2027-06")
        self.ng("UNIQUE", self.draft, 2, "create", rule=1, month="2027-06")
        self.c.execute("UPDATE drafts SET status='rejected',decided_at='x' WHERE id=1")
        self.draft(2, "create", rule=1, month="2027-06")

if __name__ == "__main__": unittest.main()
