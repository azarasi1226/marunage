-- 「もう見張らない」を、月からではなく、行ごと出さないことに変える
ALTER TABLE watches ADD COLUMN hidden INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0,1)); -- 行ごと出さないか
UPDATE watches SET hidden = 1 WHERE stopped IS NOT NULL;
ALTER TABLE watches DROP COLUMN stopped;
