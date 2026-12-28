-- @ stocks 年末の在庫
CREATE TABLE stocks (
  year   INTEGER PRIMARY KEY, -- 会計年度
  amount INTEGER NOT NULL CHECK (amount BETWEEN 0 AND 999999999999) -- 12月31日の在庫の金額
) STRICT;

-- 売上原価の計算で使う科目に印を付ける。期首と期末の棚卸高は自動で計算するので、選ぶときに出さない
UPDATE accounts SET system_code = 'stock'
 WHERE is_own = 0 AND statement_line_id = (SELECT id FROM statement_lines WHERE name = '棚卸資産');
UPDATE accounts SET system_code = 'opening_stock', is_active = 0
 WHERE is_own = 0 AND statement_line_id = (SELECT id FROM statement_lines WHERE name = '期首商品棚卸高');
UPDATE accounts SET system_code = 'closing_stock', is_active = 0
 WHERE is_own = 0 AND statement_line_id = (SELECT id FROM statement_lines WHERE name = '期末商品棚卸高');
