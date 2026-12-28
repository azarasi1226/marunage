-- @ distinct_names 似ているが別のものだと決めた摘要
CREATE TABLE distinct_names (
  name  TEXT NOT NULL, -- 数字や記号を除いた摘要
  other TEXT NOT NULL CHECK (name < other), -- もう1つの摘要
  PRIMARY KEY (name, other)
) STRICT;

-- @ distinct_entries 二重登録ではないと決めた仕訳
CREATE TABLE distinct_entries (
  entry_no INTEGER NOT NULL REFERENCES entries(no), -- 仕訳
  other_no INTEGER NOT NULL REFERENCES entries(no) CHECK (entry_no < other_no), -- もう1つの仕訳
  PRIMARY KEY (entry_no, other_no)
) STRICT;
