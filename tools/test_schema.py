"""crates/infrastructure/migrations/init.sql の決まりを確かめる。 実行: python3 tools/test_schema.py"""
import pathlib, sqlite3, unittest
SQL = (pathlib.Path(__file__).parent.parent / "crates/infrastructure/migrations/init.sql").read_text("utf-8")

class Schema(unittest.TestCase):
    def setUp(self):
        self.c = sqlite3.connect(":memory:", isolation_level=None)
        self.addCleanup(self.c.close)
        self.c.execute("PRAGMA foreign_keys=ON")
        self.c.executescript(SQL)
        self.c.execute("INSERT INTO accounts(id,name,kind,place,sort_order) VALUES (1,'水道光熱費','expense','utilities',1),(2,'普通預金','asset','other_deposit',2)")
        self.c.execute("INSERT INTO change_sets(id,title,year,created_by) VALUES (1,'6月分',2027,'test')")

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

    def draft(self, id, action, no=None, base=None):
        self.c.execute("INSERT INTO drafts(id,change_set_id,action,entry_no,base_rev,reason) VALUES (?,1,?,?,?,'r')", (id, action, no, base))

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

    def test_rejected_can_only_go_back(self):
        self.draft(1, "create")
        self.c.execute("UPDATE drafts SET status='rejected', decided_at='x' WHERE id=1")
        self.ng("決着", self.c.execute, "UPDATE drafts SET reason='x' WHERE id=1")
        self.ng("決着", self.c.execute, "UPDATE drafts SET status='pending', decided_at=NULL, summary='x' WHERE id=1")
        self.c.execute("UPDATE drafts SET status='pending', decided_at=NULL WHERE id=1")
        self.put(1, 1, "create", draft=1)
        self.ng("決着", self.c.execute, "UPDATE drafts SET status='pending', decided_at=NULL WHERE id=1")

    def test_draft_approval(self):
        self.draft(1, "create"); self.put(1, 1, "create", draft=1)
        self.ng("決着", self.c.execute, "UPDATE drafts SET reason='x' WHERE id=1")
        self.ng("決着", self.c.execute, "INSERT INTO draft_lines VALUES (1,1,'debit',1,1)")
        self.ng("決着", self.c.execute, "INSERT INTO distinct_drafts VALUES (1,1)")
        self.ng("下書きと", self.put, 2, 1, "create", draft=1)
        self.draft(2, "update", 1, 1)
        self.ng("仕訳がない", self.c.execute, "UPDATE drafts SET status='approved',decided_at='x' WHERE id=2")
        self.put(1, 2, "update")  # 案のあとに人が直した
        self.ng("下書きと", self.put, 1, 3, "update", draft=2)

    def close(self, id, year, *balances):
        self.c.execute("BEGIN")
        try:
            self.c.executemany("INSERT INTO closing_balances VALUES (?,?,?)", [(id, a, n) for a, n in balances])
            self.c.execute("INSERT INTO closings(id,year,action) VALUES (?,?,'close')", (id, year))
            self.c.execute("COMMIT")
        except Exception:
            self.c.execute("ROLLBACK"); raise

    def test_closing_records(self):
        c = self.c
        closed = lambda: [r[0] for r in c.execute("SELECT year FROM closed_years ORDER BY year")]
        self.ng("締めていません", c.execute, "INSERT INTO closings(year,action) VALUES (2027,'reopen')")
        self.close(1, 2027, (2, 500), (1, -500)); self.close(2, 2028)
        self.assertEqual(closed(), [2027, 2028])
        self.ng("もう締めて", self.close, 3, 2028)
        self.ng("もう締めて", self.close, 3, 2026)
        c.execute("INSERT INTO closings(year,action) VALUES (2028,'reopen')")
        self.assertEqual(closed(), [2027])
        self.ng("締めていません", c.execute, "INSERT INTO closings(year,action) VALUES (2028,'reopen')")
        self.close(4, 2028)
        self.assertEqual(closed(), [2027, 2028])
        self.ng("書き換え", c.execute, "UPDATE closings SET year=2026")
        self.ng("足せません", c.execute, "INSERT OR REPLACE INTO closing_balances VALUES (1,2,900)")
        self.ng("足せません", c.execute, "INSERT INTO closing_balances VALUES (2,2,900)")
        self.ng("FOREIGN KEY", c.execute, "INSERT INTO closing_balances VALUES (9,2,900)")
        self.ng("書き換え", c.execute, "UPDATE closing_balances SET amount=1")
        self.ng("消せません", c.execute, "DELETE FROM closing_balances")
        self.ng("消せません", c.execute, "DELETE FROM closings")

    def test_closed_year_is_fixed(self):
        c = self.c
        c.execute("INSERT INTO accounts(id,name,kind,place,sort_order) VALUES (3,'使っていない科目','expense','own_cost',3)")
        self.put(1, 1, "create"); self.put(2, 1, "create", date="2028-01-05")
        c.execute("INSERT INTO business_ratios VALUES (2027,1,3000),(2027,3,3000),(2028,1,4000)")
        c.execute("INSERT INTO stocks VALUES (2027,100),(2028,200)")
        self.close(1, 2027)
        for date in ("2027-12-31", "2026-05-01"):
            self.ng("締めた年", self.put, 3, 1, "create", date=date)
        self.ng("締めた年", self.put, 1, 2, "update")
        self.ng("締めた年", self.put, 1, 2, "update", date="2028-02-01")  # 締めた年から動かす
        self.ng("締めた年", self.put, 1, 2, "delete")
        self.ng("締めた年", self.put, 2, 2, "update")  # 締めた年へ動かす
        for sql in ("INSERT INTO business_ratios VALUES (2026,1,5000)", "UPDATE business_ratios SET ratio_bp=1 WHERE year=2027",
                    "UPDATE business_ratios SET year=2027 WHERE year=2028", "DELETE FROM business_ratios WHERE year=2027 AND account_id=1",
                    "INSERT OR REPLACE INTO business_ratios VALUES (2027,1,1)",
                    "INSERT INTO stocks VALUES (2026,1)", "UPDATE stocks SET amount=1 WHERE year=2027",
                    "DELETE FROM stocks WHERE year=2027", "INSERT OR REPLACE INTO stocks VALUES (2027,1)"):
            self.ng("締めた年", c.execute, sql)
        # 締めていない年と、使っていない科目の割合は変えられる
        self.put(2, 2, "update", date="2028-03-01"); self.put(2, 3, "delete"); self.put(2, 4, "restore", date="2028-03-01")
        c.execute("UPDATE business_ratios SET ratio_bp=1 WHERE year=2028"); c.execute("DELETE FROM stocks WHERE year=2028")
        c.execute("DELETE FROM business_ratios WHERE account_id=3")
        c.execute("INSERT INTO closings(year,action) VALUES (2027,'reopen')")
        self.put(1, 2, "delete")

if __name__ == "__main__": unittest.main()
