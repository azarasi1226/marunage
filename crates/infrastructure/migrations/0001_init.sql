-- まるなげ確定申告 データベースの原本(SQLite)
-- 接続するたびに PRAGMA foreign_keys = ON を実行すること。
-- 「--」の説明は tools/gen_er.py が読み取り、docs/er.html を作る。

-- @ statement_lines 決算書の見出し
CREATE TABLE statement_lines (
  id          INTEGER PRIMARY KEY, -- 番号
  statement   TEXT NOT NULL CHECK (statement IN ('pl','bs')), -- 損益計算書か貸借対照表か
  parent_id   INTEGER REFERENCES statement_lines(id), -- 親の見出し
  name        TEXT NOT NULL, -- 見出しの名前
  sort_order  INTEGER NOT NULL, -- 並び順
  visibility  TEXT NOT NULL DEFAULT 'always' CHECK (visibility IN ('always','nonzero','hidden')), -- 表示の条件
  invert_sign INTEGER NOT NULL DEFAULT 0 CHECK (invert_sign IN (0,1)) -- 符号を反転するか
) STRICT;

-- @ accounts 勘定科目
CREATE TABLE accounts (
  id                INTEGER PRIMARY KEY, -- 番号
  system_code       TEXT UNIQUE, -- 計算で使う特別な科目の印(事業主貸、元入金など)
  name              TEXT NOT NULL UNIQUE, -- 科目名
  kind              TEXT NOT NULL CHECK (kind IN ('asset','liability','equity','revenue','expense')), -- 資産・負債・資本・収益・費用
  statement_line_id INTEGER REFERENCES statement_lines(id), -- 決算書の表示先
  sort_order        INTEGER NOT NULL, -- 並び順
  is_active         INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1)) -- 入力画面に出すか
) STRICT;

-- @ business_ratios 家事按分
CREATE TABLE business_ratios (
  year       INTEGER NOT NULL, -- 会計年度
  account_id INTEGER NOT NULL REFERENCES accounts(id), -- 科目
  ratio_bp   INTEGER NOT NULL CHECK (ratio_bp BETWEEN 0 AND 10000), -- 事業割合(35%は3500)
  PRIMARY KEY (year, account_id)
) STRICT;

-- @ sources 取り込んだファイル
CREATE TABLE sources (
  id          INTEGER PRIMARY KEY, -- 番号
  kind        TEXT NOT NULL CHECK (kind IN ('csv','receipt')), -- CSVかレシートか
  file_name   TEXT NOT NULL, -- 元のファイル名
  sha256      TEXT NOT NULL UNIQUE, -- 中身の照合値
  imported_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 取り込み日時
) STRICT;

-- @ source_items 明細の行
CREATE TABLE source_items (
  id          INTEGER PRIMARY KEY, -- 番号
  source_id   INTEGER NOT NULL REFERENCES sources(id), -- ファイル
  row_no      INTEGER NOT NULL, -- 行番号
  date        TEXT CHECK (date IS NULL OR date(date) IS date), -- 日付
  amount      INTEGER, -- 金額(出金はマイナス)
  description TEXT NOT NULL, -- 明細の原文
  UNIQUE (source_id, row_no)
) STRICT;

-- @ recurring_rules 毎月の仕訳
CREATE TABLE recurring_rules (
  id           INTEGER PRIMARY KEY, -- 番号
  name         TEXT NOT NULL UNIQUE, -- 名前
  day_of_month INTEGER NOT NULL CHECK (day_of_month BETWEEN 1 AND 31), -- 日にち(ない月は月末)
  summary      TEXT NOT NULL, -- 摘要のひな形
  partner      TEXT, -- 取引先
  start_month  TEXT NOT NULL CHECK (start_month GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]'), -- 開始月
  end_month    TEXT CHECK (end_month IS NULL OR end_month >= start_month) -- 終了月(続くなら空)
) STRICT;

-- @ recurring_rule_lines 毎月の仕訳の行
CREATE TABLE recurring_rule_lines (
  rule_id    INTEGER NOT NULL REFERENCES recurring_rules(id) ON DELETE CASCADE, -- 毎月の仕訳
  line_no    INTEGER NOT NULL, -- 行番号
  side       TEXT NOT NULL CHECK (side IN ('debit','credit')), -- 借方か貸方か
  account_id INTEGER NOT NULL REFERENCES accounts(id), -- 科目
  amount     INTEGER CHECK (amount > 0), -- 金額(毎月変わるなら空)
  PRIMARY KEY (rule_id, line_no)
) STRICT;

-- @ entries 仕訳
CREATE TABLE entries (
  no         INTEGER PRIMARY KEY AUTOINCREMENT, -- 仕訳番号(再利用しない)
  kind       TEXT NOT NULL DEFAULT 'normal' CHECK (kind IN ('normal','opening')), -- ふつうの仕訳か開始仕訳か
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 最初に登録した日時
) STRICT;

-- @ change_sets 変更案
CREATE TABLE change_sets (
  id         INTEGER PRIMARY KEY, -- 番号
  title      TEXT NOT NULL, -- 題名
  created_by TEXT NOT NULL, -- 作った人やAIの名前
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 作成日時
) STRICT;

-- @ drafts 下書き
CREATE TABLE drafts (
  id                INTEGER PRIMARY KEY, -- 番号
  change_set_id     INTEGER NOT NULL REFERENCES change_sets(id), -- 変更案
  action            TEXT NOT NULL CHECK (action IN ('create','update','delete')), -- 追加・変更・削除
  entry_no          INTEGER, -- 直す仕訳(追加なら空)
  base_rev          INTEGER, -- 案を作ったときの版
  date              TEXT CHECK (date IS NULL OR date(date) IS date), -- 取引日
  summary           TEXT, -- 摘要
  partner           TEXT, -- 取引先
  reason            TEXT NOT NULL, -- 提案の理由
  source_item_id    INTEGER REFERENCES source_items(id), -- もとの明細
  recurring_rule_id INTEGER REFERENCES recurring_rules(id), -- もとの毎月の仕訳
  recurring_month   TEXT, -- 何月分か
  status            TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','rejected')), -- 承認待ち・承認・却下
  decided_at        TEXT, -- 承認か却下をした日時
  FOREIGN KEY (entry_no, base_rev) REFERENCES entry_revisions(entry_no, rev),
  CHECK ((action = 'create') = (entry_no IS NULL)),
  CHECK ((entry_no IS NULL) = (base_rev IS NULL)),
  CHECK ((recurring_rule_id IS NULL) = (recurring_month IS NULL)),
  CHECK ((status = 'pending') = (decided_at IS NULL))
) STRICT;

-- @ draft_lines 下書きの行
CREATE TABLE draft_lines (
  draft_id   INTEGER NOT NULL REFERENCES drafts(id) ON DELETE CASCADE, -- 下書き
  line_no    INTEGER NOT NULL, -- 行番号
  side       TEXT NOT NULL CHECK (side IN ('debit','credit')), -- 借方か貸方か
  account_id INTEGER NOT NULL REFERENCES accounts(id), -- 科目
  amount     INTEGER CHECK (amount > 0), -- 金額(未定なら空)
  PRIMARY KEY (draft_id, line_no)
) STRICT;

-- @ entry_revisions 仕訳の版
CREATE TABLE entry_revisions (
  entry_no    INTEGER NOT NULL REFERENCES entries(no), -- 仕訳番号
  rev         INTEGER NOT NULL CHECK (rev >= 1), -- 何版目か
  action      TEXT NOT NULL CHECK (action IN ('create','update','delete','restore')), -- 作成・変更・削除・復元
  date        TEXT CHECK (date IS NULL OR date(date) IS date), -- 取引日
  summary     TEXT, -- 摘要
  partner     TEXT, -- 取引先
  origin      TEXT NOT NULL CHECK (origin IN ('human','ai','rule','system')), -- 内容を作ったのは誰か
  recorded_by TEXT NOT NULL, -- 登録・承認した人
  reason      TEXT, -- 変更の理由
  draft_id    INTEGER UNIQUE REFERENCES drafts(id), -- もとの下書き
  recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')), -- この版の登録日時
  PRIMARY KEY (entry_no, rev),
  CHECK (action = 'delete' OR (date IS NOT NULL AND summary IS NOT NULL))
) STRICT;

-- @ entry_lines 仕訳の行
CREATE TABLE entry_lines (
  entry_no     INTEGER NOT NULL, -- 仕訳番号
  rev          INTEGER NOT NULL, -- 何版目か
  line_no      INTEGER NOT NULL, -- 行番号
  side         TEXT NOT NULL CHECK (side IN ('debit','credit')), -- 借方か貸方か
  account_id   INTEGER NOT NULL REFERENCES accounts(id), -- 科目
  account_name TEXT NOT NULL, -- 登録したときの科目名
  amount       INTEGER NOT NULL CHECK (amount > 0), -- 金額(円)
  PRIMARY KEY (entry_no, rev, line_no),
  FOREIGN KEY (entry_no, rev) REFERENCES entry_revisions(entry_no, rev) DEFERRABLE INITIALLY DEFERRED
) STRICT;

-- @ setting_log 設定の履歴
CREATE TABLE setting_log (
  id          INTEGER PRIMARY KEY, -- 番号
  target      TEXT NOT NULL, -- 変えた表の名前
  target_key  TEXT NOT NULL, -- 変えた行
  before_json TEXT CHECK (before_json IS NULL OR json_valid(before_json)), -- 変更前
  after_json  TEXT CHECK (after_json IS NULL OR json_valid(after_json)), -- 変更後
  changed_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 変更日時
) STRICT;

-- @ saved_searches よく使う検索語
CREATE TABLE saved_searches (
  query     TEXT PRIMARY KEY NOT NULL, -- 検索語
  is_pinned INTEGER NOT NULL DEFAULT 0 CHECK (is_pinned IN (0,1)), -- ピン留め
  used_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 最後に使った日時
) STRICT;

CREATE INDEX idx_revisions_date    ON entry_revisions(date);
CREATE INDEX idx_lines_account     ON entry_lines(account_id);
CREATE INDEX idx_drafts_set        ON drafts(change_set_id);
CREATE INDEX idx_items_match       ON source_items(date, amount);
-- 同じ月の毎月の仕訳、同じ明細からの追加は、却下したものを除いて1件だけ
CREATE UNIQUE INDEX uq_drafts_rule ON drafts(recurring_rule_id, recurring_month) WHERE status <> 'rejected';
CREATE UNIQUE INDEX uq_drafts_item ON drafts(source_item_id) WHERE action = 'create' AND status <> 'rejected';

-- 仕訳は「entries → entry_lines → entry_revisions」の順に、1つのトランザクションで入れる。
-- 版を入れる瞬間に、番号の続き・貸借・下書きを調べる。
CREATE TRIGGER revisions_check BEFORE INSERT ON entry_revisions BEGIN
  SELECT RAISE(ABORT, '版の番号が続いていません')
   WHERE NEW.rev <> (SELECT COALESCE(MAX(rev), 0) + 1 FROM entry_revisions WHERE entry_no = NEW.entry_no);
  SELECT RAISE(ABORT, 'この操作はできません')
   WHERE NOT CASE (SELECT action FROM entry_revisions WHERE entry_no = NEW.entry_no ORDER BY rev DESC LIMIT 1)
     WHEN 'delete' THEN NEW.action = 'restore'
     ELSE NEW.action = CASE WHEN NEW.rev = 1 THEN 'create' WHEN NEW.action = 'delete' THEN 'delete' ELSE 'update' END END;
  SELECT RAISE(ABORT, '貸借が合いません')
   WHERE NEW.action <> 'delete' AND (
     SELECT COUNT(*) < 2 OR SUM(CASE side WHEN 'debit' THEN amount ELSE -amount END) <> 0
       FROM entry_lines WHERE entry_no = NEW.entry_no AND rev = NEW.rev);
  SELECT RAISE(ABORT, '削除の版に行は付けられません')
   WHERE NEW.action = 'delete' AND EXISTS (SELECT 1 FROM entry_lines WHERE entry_no = NEW.entry_no AND rev = NEW.rev);
  SELECT RAISE(ABORT, '下書きと合いません')
   WHERE NEW.draft_id IS NOT NULL AND NOT EXISTS (
     SELECT 1 FROM drafts WHERE id = NEW.draft_id AND status = 'pending' AND action = NEW.action
       AND (action = 'create' OR (entry_no = NEW.entry_no AND base_rev = NEW.rev - 1)));
END;

-- 帳簿は足すだけ(INSERT OR REPLACE による上書きも止める)
CREATE TRIGGER entries_no_replace BEFORE INSERT ON entries WHEN EXISTS (SELECT 1 FROM entries WHERE no = NEW.no)
BEGIN SELECT RAISE(ABORT, '帳簿は書き換えられません'); END;
CREATE TRIGGER log_no_replace BEFORE INSERT ON setting_log WHEN EXISTS (SELECT 1 FROM setting_log WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, '履歴は書き換えられません'); END;
CREATE TRIGGER lines_closed BEFORE INSERT ON entry_lines
WHEN EXISTS (SELECT 1 FROM entry_revisions WHERE entry_no = NEW.entry_no AND rev = NEW.rev)
BEGIN SELECT RAISE(ABORT, '登録済みの版には足せません'); END;
CREATE TRIGGER entries_no_update   BEFORE UPDATE ON entries         BEGIN SELECT RAISE(ABORT, '帳簿は書き換えられません'); END;
CREATE TRIGGER entries_no_delete   BEFORE DELETE ON entries         BEGIN SELECT RAISE(ABORT, '帳簿は消せません'); END;
CREATE TRIGGER revisions_no_update BEFORE UPDATE ON entry_revisions BEGIN SELECT RAISE(ABORT, '帳簿は書き換えられません'); END;
CREATE TRIGGER revisions_no_delete BEFORE DELETE ON entry_revisions BEGIN SELECT RAISE(ABORT, '帳簿は消せません'); END;
CREATE TRIGGER lines_no_update     BEFORE UPDATE ON entry_lines     BEGIN SELECT RAISE(ABORT, '帳簿は書き換えられません'); END;
CREATE TRIGGER lines_no_delete     BEFORE DELETE ON entry_lines     BEGIN SELECT RAISE(ABORT, '帳簿は消せません'); END;
CREATE TRIGGER log_no_update       BEFORE UPDATE ON setting_log     BEGIN SELECT RAISE(ABORT, '履歴は書き換えられません'); END;
CREATE TRIGGER log_no_delete       BEFORE DELETE ON setting_log     BEGIN SELECT RAISE(ABORT, '履歴は消せません'); END;

-- 決着した下書きは変えられない
CREATE TRIGGER drafts_frozen BEFORE UPDATE ON drafts WHEN OLD.status <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER drafts_approve BEFORE UPDATE ON drafts
WHEN NEW.status = 'approved' AND NOT EXISTS (SELECT 1 FROM entry_revisions WHERE draft_id = NEW.id)
BEGIN SELECT RAISE(ABORT, '仕訳がないので承認にできません'); END;
CREATE TRIGGER drafts_no_replace BEFORE INSERT ON drafts WHEN EXISTS (SELECT 1 FROM drafts WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, '下書きは上書きできません'); END;
CREATE TRIGGER drafts_start BEFORE INSERT ON drafts WHEN NEW.status <> 'pending'
BEGIN SELECT RAISE(ABORT, '下書きは承認待ちから始めます'); END;
CREATE TRIGGER drafts_no_delete BEFORE DELETE ON drafts WHEN OLD.status <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは消せません'); END;
CREATE TRIGGER draft_lines_insert BEFORE INSERT ON draft_lines
WHEN (SELECT status FROM drafts WHERE id = NEW.draft_id) <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER draft_lines_update BEFORE UPDATE ON draft_lines
WHEN EXISTS (SELECT 1 FROM drafts WHERE id IN (OLD.draft_id, NEW.draft_id) AND status <> 'pending')
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER draft_lines_delete BEFORE DELETE ON draft_lines
WHEN (SELECT status FROM drafts WHERE id = OLD.draft_id) <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;

-- 今の内容。画面と集計はこの2つを読む
CREATE VIEW current_entries AS
SELECT r.*, e.kind, e.created_at
  FROM entry_revisions r JOIN entries e ON e.no = r.entry_no
 WHERE r.rev = (SELECT MAX(rev) FROM entry_revisions WHERE entry_no = r.entry_no)
   AND r.action <> 'delete';
CREATE VIEW current_lines AS
SELECT c.date, c.summary, c.partner, c.kind, l.*
  FROM current_entries c JOIN entry_lines l ON l.entry_no = c.entry_no AND l.rev = c.rev;
