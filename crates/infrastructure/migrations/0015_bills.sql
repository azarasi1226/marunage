ALTER TABLE sources ADD COLUMN bill INTEGER NOT NULL DEFAULT 0 CHECK (bill IN (0,1)); -- 電気やガスなどの、料金の一覧か
ALTER TABLE sources ADD COLUMN old INTEGER NOT NULL DEFAULT 0; -- 締めた年か、使い始めより前なので除いた行の数
