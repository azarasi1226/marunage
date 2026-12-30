-- 版24の帳簿を直す。はじめからある科目に印を付け、決算書の場所も印にする。
-- 科目の番号は変えないので、仕訳はそのままつながる
CREATE TABLE new_accounts (
  id         INTEGER PRIMARY KEY, -- 番号
  standard   TEXT UNIQUE, -- はじめからある科目の印。自分で足した科目なら空
  name       TEXT NOT NULL UNIQUE, -- 科目名
  kind       TEXT NOT NULL CHECK (kind IN ('asset','liability','equity','revenue','expense')), -- 資産・負債・資本・収益・費用
  place      TEXT NOT NULL, -- 決算書のどこに載るかの印
  sort_order INTEGER NOT NULL, -- 並び順
  is_active  INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1)), -- 選ぶときに出すか
  reading    TEXT NOT NULL DEFAULT '' -- 読みがな(検索に使う)
) STRICT;

INSERT INTO new_accounts (id, standard, name, kind, place, sort_order, is_active, reading)
SELECT id,
  CASE WHEN is_own = 0 THEN CASE sort_order
    WHEN 1010 THEN 'cash' WHEN 1020 THEN 'checking_deposit' WHEN 1030 THEN 'time_deposit'
    WHEN 1040 THEN 'savings' WHEN 1050 THEN 'notes_receivable' WHEN 1060 THEN 'receivables'
    WHEN 1070 THEN 'securities' WHEN 1080 THEN 'prepaid' WHEN 1090 THEN 'loans_given' WHEN 1100 THEN 'stock'
    WHEN 1110 THEN 'buildings' WHEN 1120 THEN 'building_fixtures' WHEN 1130 THEN 'machinery'
    WHEN 1140 THEN 'vehicles' WHEN 1150 THEN 'tools' WHEN 1160 THEN 'land' WHEN 1170 THEN 'startup_costs'
    WHEN 1180 THEN 'tax_paid' WHEN 1190 THEN 'tax_refund' WHEN 1900 THEN 'owner_draw'
    WHEN 2010 THEN 'notes_payable' WHEN 2020 THEN 'trade_payable' WHEN 2030 THEN 'borrowings'
    WHEN 2040 THEN 'payable' WHEN 2050 THEN 'advances' WHEN 2060 THEN 'withheld' WHEN 2070 THEN 'reserve'
    WHEN 2080 THEN 'tax_received' WHEN 2090 THEN 'tax_due' WHEN 3010 THEN 'owner_loan'
    WHEN 3020 THEN 'capital' WHEN 4010 THEN 'sales' WHEN 4020 THEN 'home_use' WHEN 4030 THEN 'side_income'
    WHEN 4040 THEN 'reserve_back' WHEN 5010 THEN 'purchases' WHEN 5020 THEN 'taxes' WHEN 5030 THEN 'packing'
    WHEN 5040 THEN 'utilities' WHEN 5050 THEN 'travel' WHEN 5060 THEN 'communication'
    WHEN 5070 THEN 'advertising' WHEN 5080 THEN 'entertainment' WHEN 5090 THEN 'insurance'
    WHEN 5100 THEN 'repairs' WHEN 5110 THEN 'supplies' WHEN 5120 THEN 'depreciation' WHEN 5130 THEN 'welfare'
    WHEN 5140 THEN 'wages' WHEN 5150 THEN 'outsourcing' WHEN 5160 THEN 'interest' WHEN 5170 THEN 'rent'
    WHEN 5180 THEN 'bad_debts' WHEN 5190 THEN 'miscellaneous' WHEN 5200 THEN 'membership_fees'
    WHEN 5210 THEN 'opening_stock' WHEN 5220 THEN 'closing_stock' WHEN 5230 THEN 'family'
    WHEN 5240 THEN 'reserve_in'
  END END,
  name, kind,
  CASE statement_line_id
    WHEN 1 THEN 'sales' WHEN 3 THEN 'opening_stock' WHEN 4 THEN 'purchases' WHEN 5 THEN 'closing_stock'
    WHEN 7 THEN 'taxes' WHEN 8 THEN 'packing' WHEN 9 THEN 'utilities' WHEN 10 THEN 'travel'
    WHEN 11 THEN 'communication' WHEN 12 THEN 'advertising' WHEN 13 THEN 'entertainment'
    WHEN 14 THEN 'insurance' WHEN 15 THEN 'repairs' WHEN 16 THEN 'supplies' WHEN 17 THEN 'depreciation'
    WHEN 18 THEN 'welfare' WHEN 19 THEN 'wages' WHEN 20 THEN 'outsourcing' WHEN 21 THEN 'interest'
    WHEN 22 THEN 'rent' WHEN 23 THEN 'bad_debts' WHEN 24 THEN 'miscellaneous' WHEN 6 THEN 'own_cost'
    WHEN 25 THEN 'reserve_back' WHEN 26 THEN 'family' WHEN 27 THEN 'reserve_in' WHEN 28 THEN 'own_asset'
    WHEN 29 THEN 'cash' WHEN 30 THEN 'checking_deposit' WHEN 31 THEN 'time_deposit'
    WHEN 32 THEN 'other_deposit' WHEN 33 THEN 'notes_receivable' WHEN 34 THEN 'receivables'
    WHEN 35 THEN 'securities' WHEN 36 THEN 'inventory' WHEN 37 THEN 'prepaid' WHEN 38 THEN 'loans_given'
    WHEN 39 THEN 'buildings' WHEN 40 THEN 'building_fixtures' WHEN 41 THEN 'machinery' WHEN 42 THEN 'vehicles'
    WHEN 43 THEN 'tools' WHEN 44 THEN 'land' WHEN 45 THEN 'owner_draw' WHEN 46 THEN 'own_debt'
    WHEN 47 THEN 'notes_payable' WHEN 48 THEN 'trade_payable' WHEN 49 THEN 'borrowings' WHEN 50 THEN 'payable'
    WHEN 51 THEN 'advances' WHEN 52 THEN 'withheld' WHEN 53 THEN 'reserve' WHEN 55 THEN 'owner_loan'
    WHEN 56 THEN 'capital'
  END,
  sort_order, is_active, reading
FROM accounts;

DROP TABLE accounts;
ALTER TABLE new_accounts RENAME TO accounts;
DROP TABLE statement_lines;
