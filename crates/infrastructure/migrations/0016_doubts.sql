ALTER TABLE sources ADD COLUMN doubt INTEGER NOT NULL DEFAULT 0 CHECK (doubt IN (0,1)); -- 紙の明細で、残高か合計と合わないところがあるか
