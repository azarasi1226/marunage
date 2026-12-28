-- 使い始めの残高は、帳簿に1つだけ
CREATE UNIQUE INDEX uq_entries_opening ON entries(kind) WHERE kind = 'opening';
