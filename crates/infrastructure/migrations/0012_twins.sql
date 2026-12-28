ALTER TABLE drafts ADD COLUMN settled INTEGER NOT NULL DEFAULT 0 CHECK (settled IN (0,1)); -- 二重ではないと、本人が決めたか
CREATE INDEX idx_lines_match ON entry_lines(account_id, side, amount);
