-- まるなげ会計 データベースの原本(SQLite)
-- 接続するたびに PRAGMA foreign_keys = ON を実行すること。
-- 「--」の説明は tools/gen_er.py が読み取り、docs/tech/er.html を作る。
-- 新しい帳簿は、これだけで作る。形を変えるときは、このファイルを直し、前の版の帳簿を直すSQL(番号のファイル)も足す。
-- はじめからある科目は domain の Standard にあり、ここには書かない。

-- 科目と決算書

-- @ accounts 勘定科目
CREATE TABLE accounts (
  id         INTEGER PRIMARY KEY, -- 番号
  standard   TEXT UNIQUE, -- はじめからある科目の印。自分で足した科目なら空
  name       TEXT NOT NULL UNIQUE, -- 科目名
  kind       TEXT NOT NULL CHECK (kind IN ('asset','liability','equity','revenue','expense')), -- 資産・負債・資本・収益・費用
  place      TEXT NOT NULL, -- 決算書のどこに載るかの印
  sort_order INTEGER NOT NULL, -- 並び順
  is_active  INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1)), -- 選ぶときに出すか
  reading    TEXT NOT NULL DEFAULT '' -- 読みがな(検索に使う)
) STRICT;

-- @ business_ratios 家事按分
CREATE TABLE business_ratios (
  year       INTEGER NOT NULL, -- 会計年度
  account_id INTEGER NOT NULL REFERENCES accounts(id), -- 科目
  ratio_bp   INTEGER NOT NULL CHECK (ratio_bp BETWEEN 0 AND 10000), -- 事業割合(35%は3500)
  PRIMARY KEY (year, account_id)
) STRICT;

-- @ stocks 年末の在庫
CREATE TABLE stocks (
  year   INTEGER PRIMARY KEY, -- 会計年度
  amount INTEGER NOT NULL CHECK (amount BETWEEN 0 AND 999999999999) -- 12月31日の在庫の金額
) STRICT;

-- 帳簿。仕訳は足すだけで、直しても消しても前の版が残る

-- @ entries 仕訳
CREATE TABLE entries (
  no         INTEGER PRIMARY KEY AUTOINCREMENT, -- 仕訳番号(再利用しない)
  kind       TEXT NOT NULL DEFAULT 'normal' CHECK (kind IN ('normal','opening')), -- ふつうの仕訳か開始仕訳か
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 最初に登録した日時
) STRICT;

-- @ entry_revisions 仕訳の版
CREATE TABLE entry_revisions (
  entry_no    INTEGER NOT NULL REFERENCES entries(no), -- 仕訳番号
  rev         INTEGER NOT NULL CHECK (rev >= 1), -- 何版目か
  action      TEXT NOT NULL CHECK (action IN ('create','update','delete','restore')), -- 作成・変更・削除・復元
  date        TEXT CHECK (date IS NULL OR date(date) IS date), -- 取引日
  summary     TEXT, -- 摘要
  partner     TEXT, -- 取引先
  origin      TEXT NOT NULL CHECK (origin IN ('human','ai')), -- 内容を作ったのは、ユーザーかAIか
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

-- 使い始めの残高は、帳簿に1つだけ
CREATE UNIQUE INDEX uq_entries_opening ON entries(kind) WHERE kind = 'opening';
CREATE INDEX idx_revisions_date ON entry_revisions(date);
CREATE INDEX idx_lines_match ON entry_lines(account_id, side, amount);
CREATE INDEX idx_lines_amount ON entry_lines(amount, side);

-- 仕訳は「entries → entry_lines → entry_revisions」の順に、1つのトランザクションで入れる。
-- 版を入れる瞬間に、番号の続き・貸借・下書き・締めた年でないかを調べる。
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
  SELECT RAISE(ABORT, '締めた年の仕訳は変えられません')
   WHERE EXISTS (SELECT 1 FROM closed_years WHERE year >= CAST(substr(NEW.date, 1, 4) AS INTEGER)
      OR year >= (SELECT CAST(substr(date, 1, 4) AS INTEGER) FROM entry_revisions
                   WHERE entry_no = NEW.entry_no AND date IS NOT NULL ORDER BY rev DESC LIMIT 1));
END;

-- INSERT OR REPLACE による上書きも止める
CREATE TRIGGER entries_no_replace BEFORE INSERT ON entries WHEN EXISTS (SELECT 1 FROM entries WHERE no = NEW.no)
BEGIN SELECT RAISE(ABORT, '帳簿は書き換えられません'); END;
CREATE TRIGGER lines_closed BEFORE INSERT ON entry_lines
WHEN EXISTS (SELECT 1 FROM entry_revisions WHERE entry_no = NEW.entry_no AND rev = NEW.rev)
BEGIN SELECT RAISE(ABORT, '登録済みの版には足せません'); END;
CREATE TRIGGER entries_no_update BEFORE UPDATE ON entries BEGIN SELECT RAISE(ABORT, '帳簿は書き換えられません'); END;
CREATE TRIGGER entries_no_delete BEFORE DELETE ON entries BEGIN SELECT RAISE(ABORT, '帳簿は消せません'); END;
CREATE TRIGGER revisions_no_update BEFORE UPDATE ON entry_revisions BEGIN SELECT RAISE(ABORT, '帳簿は書き換えられません'); END;
CREATE TRIGGER revisions_no_delete BEFORE DELETE ON entry_revisions BEGIN SELECT RAISE(ABORT, '帳簿は消せません'); END;
CREATE TRIGGER lines_no_update BEFORE UPDATE ON entry_lines BEGIN SELECT RAISE(ABORT, '帳簿は書き換えられません'); END;
CREATE TRIGGER lines_no_delete BEFORE DELETE ON entry_lines BEGIN SELECT RAISE(ABORT, '帳簿は消せません'); END;

-- 今の内容。画面と集計はこの2つを読む
CREATE VIEW current_entries AS
SELECT r.*, e.kind, e.created_at
  FROM entry_revisions r JOIN entries e ON e.no = r.entry_no
 WHERE r.rev = (SELECT MAX(rev) FROM entry_revisions WHERE entry_no = r.entry_no)
   AND r.action <> 'delete';
CREATE VIEW current_lines AS
SELECT c.date, c.summary, c.partner, c.kind, l.*
  FROM current_entries c JOIN entry_lines l ON l.entry_no = c.entry_no AND l.rev = c.rev;

-- 年の締め。締めた記録も足すだけ。締めるときは「closing_balances → closings」の順に、1つのトランザクションで入れる

-- @ closings 年の締め
CREATE TABLE closings (
  id          INTEGER PRIMARY KEY, -- 番号
  year        INTEGER NOT NULL, -- 会計年度
  action      TEXT NOT NULL CHECK (action IN ('close','reopen')), -- 締めたか、外したか
  recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 締めた日時、外した日時
) STRICT;

-- @ closing_balances 締めたときの、翌年に移す残高
CREATE TABLE closing_balances (
  closing_id INTEGER NOT NULL REFERENCES closings(id) DEFERRABLE INITIALLY DEFERRED, -- 年の締め
  account_id INTEGER NOT NULL REFERENCES accounts(id), -- 科目
  amount     INTEGER NOT NULL CHECK (amount <> 0), -- 借方の合計 − 貸方の合計
  PRIMARY KEY (closing_id, account_id)
) STRICT;

CREATE INDEX idx_closings_year ON closings(year, id);

CREATE TRIGGER closings_no_replace BEFORE INSERT ON closings WHEN EXISTS (SELECT 1 FROM closings WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closings_close BEFORE INSERT ON closings
WHEN NEW.action = 'close' AND EXISTS (SELECT 1 FROM closed_years WHERE year >= NEW.year)
BEGIN SELECT RAISE(ABORT, 'もう締めています'); END;
CREATE TRIGGER closings_reopen BEFORE INSERT ON closings
WHEN NEW.action = 'reopen' AND NOT EXISTS (SELECT 1 FROM closed_years WHERE year = NEW.year)
BEGIN SELECT RAISE(ABORT, '締めていません'); END;
CREATE TRIGGER closings_no_update BEFORE UPDATE ON closings BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closings_no_delete BEFORE DELETE ON closings BEGIN SELECT RAISE(ABORT, '締めの記録は消せません'); END;
CREATE TRIGGER closing_balances_closed BEFORE INSERT ON closing_balances
WHEN EXISTS (SELECT 1 FROM closings WHERE id = NEW.closing_id)
BEGIN SELECT RAISE(ABORT, '締めの記録には足せません'); END;
CREATE TRIGGER closing_balances_no_update BEFORE UPDATE ON closing_balances BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closing_balances_no_delete BEFORE DELETE ON closing_balances BEGIN SELECT RAISE(ABORT, '締めの記録は消せません'); END;

-- 今締めている年と、その締めの番号
CREATE VIEW closed_years AS
SELECT year, id FROM closings c
 WHERE action = 'close' AND id = (SELECT MAX(id) FROM closings WHERE year = c.year);

-- 締めた年の割合と在庫は変えられない。一度も使っていない科目の割合だけは、科目と一緒に消せる
CREATE TRIGGER ratios_closed_insert BEFORE INSERT ON business_ratios
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= NEW.year)
BEGIN SELECT RAISE(ABORT, '締めた年の家事按分は変えられません'); END;
CREATE TRIGGER ratios_closed_update BEFORE UPDATE ON business_ratios
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= min(OLD.year, NEW.year))
BEGIN SELECT RAISE(ABORT, '締めた年の家事按分は変えられません'); END;
CREATE TRIGGER ratios_closed_delete BEFORE DELETE ON business_ratios
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= OLD.year)
 AND EXISTS (SELECT 1 FROM entry_lines WHERE account_id = OLD.account_id)
BEGIN SELECT RAISE(ABORT, '締めた年の家事按分は変えられません'); END;
CREATE TRIGGER stocks_closed_insert BEFORE INSERT ON stocks
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= NEW.year)
BEGIN SELECT RAISE(ABORT, '締めた年の在庫は変えられません'); END;
CREATE TRIGGER stocks_closed_update BEFORE UPDATE ON stocks
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= min(OLD.year, NEW.year))
BEGIN SELECT RAISE(ABORT, '締めた年の在庫は変えられません'); END;
CREATE TRIGGER stocks_closed_delete BEFORE DELETE ON stocks
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= OLD.year)
BEGIN SELECT RAISE(ABORT, '締めた年の在庫は変えられません'); END;

-- 取り込み

-- @ sources 取り込んだファイル
CREATE TABLE sources (
  id          INTEGER PRIMARY KEY, -- 番号
  kind        TEXT NOT NULL CHECK (kind IN ('statement','bill','receipt')), -- 銀行やカードの明細・料金の一覧・領収書
  file_name   TEXT NOT NULL, -- 元のファイル名
  path        TEXT, -- 領収書の画像かPDFの場所。中身は写さない
  sha256      TEXT NOT NULL UNIQUE, -- 中身の照合値
  year        INTEGER NOT NULL, -- どの年に取り込むか
  account_id  INTEGER REFERENCES accounts(id), -- どの口座の明細か、何で払ったか(未定なら空)
  unread      INTEGER NOT NULL, -- 日付か金額の片方しか読めなかった行の数
  old         INTEGER NOT NULL, -- 使い始めより前なので除いた行の数
  doubt       INTEGER NOT NULL CHECK (doubt IN (0,1)), -- 紙の明細で、残高か合計と合わないところがあるか
  imported_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')), -- 取り込み日時
  sorted_at   TEXT -- 仕分けて下書きにした日時(まだなら空)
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

-- 下書き

-- @ change_sets 承認待ちセッション
CREATE TABLE change_sets (
  id         INTEGER PRIMARY KEY, -- 番号
  title      TEXT NOT NULL, -- 題名
  year       INTEGER NOT NULL, -- 日付の決まっていない下書きを、どの年の分とするか
  created_by TEXT NOT NULL, -- 作った人やAIの名前
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 作成日時
) STRICT;

-- @ drafts 下書き
CREATE TABLE drafts (
  id             INTEGER PRIMARY KEY, -- 番号
  change_set_id  INTEGER NOT NULL REFERENCES change_sets(id), -- 承認待ちセッション
  action         TEXT NOT NULL CHECK (action IN ('create','update','delete')), -- 追加・変更・削除
  entry_no       INTEGER, -- 直す仕訳(追加なら空)
  base_rev       INTEGER, -- 案を作ったときの版
  date           TEXT CHECK (date IS NULL OR date(date) IS date), -- 取引日
  summary        TEXT, -- 摘要
  partner        TEXT, -- 取引先
  reason         TEXT NOT NULL, -- 提案の理由
  source_item_id INTEGER REFERENCES source_items(id), -- もとの明細
  status         TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','rejected')), -- 承認待ち・承認・却下
  decided_at     TEXT, -- 承認か却下をした日時
  apart          INTEGER NOT NULL DEFAULT 0 CHECK (apart IN (0,1)), -- 同じ領収書に見えても全部入れると、ユーザーが決めたか
  FOREIGN KEY (entry_no, base_rev) REFERENCES entry_revisions(entry_no, rev),
  CHECK ((action = 'create') = (entry_no IS NULL)),
  CHECK ((entry_no IS NULL) = (base_rev IS NULL)),
  CHECK ((status = 'pending') = (decided_at IS NULL))
) STRICT;

-- @ draft_lines 下書きの行
CREATE TABLE draft_lines (
  draft_id   INTEGER NOT NULL REFERENCES drafts(id) ON DELETE CASCADE, -- 下書き
  line_no    INTEGER NOT NULL, -- 行番号
  side       TEXT NOT NULL CHECK (side IN ('debit','credit')), -- 借方か貸方か
  account_id INTEGER REFERENCES accounts(id), -- 科目(未定なら空)
  amount     INTEGER CHECK (amount > 0), -- 金額(未定なら空)
  PRIMARY KEY (draft_id, line_no)
) STRICT;

-- @ distinct_drafts 別の支払いだと決めた仕訳
CREATE TABLE distinct_drafts (
  draft_id INTEGER NOT NULL REFERENCES drafts(id) ON DELETE CASCADE, -- 下書き
  entry_no INTEGER NOT NULL REFERENCES entries(no), -- 帳簿にある仕訳
  PRIMARY KEY (draft_id, entry_no)
) STRICT;

CREATE INDEX idx_drafts_set ON drafts(change_set_id);
CREATE INDEX idx_drafts_item ON drafts(source_item_id);
-- 同じ明細からの追加は、却下したものを除いて1件だけ
CREATE UNIQUE INDEX uq_drafts_item ON drafts(source_item_id) WHERE action = 'create' AND status <> 'rejected';

-- 承認か却下をした下書きは変えられない。却下だけは、中身をそのままにして、承認待ちに戻せる
CREATE TRIGGER drafts_no_replace BEFORE INSERT ON drafts WHEN EXISTS (SELECT 1 FROM drafts WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, '下書きは上書きできません'); END;
CREATE TRIGGER drafts_start BEFORE INSERT ON drafts WHEN NEW.status <> 'pending'
BEGIN SELECT RAISE(ABORT, '下書きは承認待ちから始めます'); END;
CREATE TRIGGER drafts_approve BEFORE UPDATE ON drafts
WHEN NEW.status = 'approved' AND NOT EXISTS (SELECT 1 FROM entry_revisions WHERE draft_id = NEW.id)
BEGIN SELECT RAISE(ABORT, '仕訳がないので承認にできません'); END;
CREATE TRIGGER drafts_frozen BEFORE UPDATE ON drafts
WHEN OLD.status <> 'pending' AND NOT (OLD.status = 'rejected' AND NEW.status = 'pending'
  AND (NEW.id, NEW.change_set_id, NEW.action, NEW.entry_no, NEW.base_rev, NEW.date, NEW.summary, NEW.partner, NEW.reason, NEW.source_item_id, NEW.apart)
   IS (OLD.id, OLD.change_set_id, OLD.action, OLD.entry_no, OLD.base_rev, OLD.date, OLD.summary, OLD.partner, OLD.reason, OLD.source_item_id, OLD.apart))
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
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
CREATE TRIGGER distinct_drafts_insert BEFORE INSERT ON distinct_drafts
WHEN (SELECT status FROM drafts WHERE id = NEW.draft_id) <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER distinct_drafts_update BEFORE UPDATE ON distinct_drafts
WHEN EXISTS (SELECT 1 FROM drafts WHERE id IN (OLD.draft_id, NEW.draft_id) AND status <> 'pending')
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER distinct_drafts_delete BEFORE DELETE ON distinct_drafts
WHEN (SELECT status FROM drafts WHERE id = OLD.draft_id) <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;

-- チャット

-- @ chats チャット
CREATE TABLE chats (
  id         INTEGER PRIMARY KEY, -- 番号
  year       INTEGER NOT NULL, -- どの年のチャットか
  title      TEXT NOT NULL CHECK (title <> ''), -- 題名
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 始めた日時
) STRICT;

-- @ chat_messages チャットの言葉
CREATE TABLE chat_messages (
  chat_id       INTEGER NOT NULL REFERENCES chats(id), -- チャット
  no            INTEGER NOT NULL, -- 何番目か
  kind          TEXT NOT NULL CHECK (kind IN ('asked','answered','did','drafted')), -- 頼んだこと・返事・作業・下書き
  text          TEXT NOT NULL DEFAULT '', -- 文章か、作業の名前
  detail        TEXT NOT NULL DEFAULT '', -- 作業の内容
  change_set_id INTEGER REFERENCES change_sets(id), -- 出した承認待ちセッション
  created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')), -- 日時
  PRIMARY KEY (chat_id, no),
  CHECK ((kind = 'drafted') = (change_set_id IS NOT NULL))
) STRICT;

-- ミスチェックで、人が決めたこと

-- @ watches 抜け漏れで人が決めたこと
CREATE TABLE watches (
  id       INTEGER PRIMARY KEY, -- 番号
  name     TEXT NOT NULL, -- 数字や記号を除いた名前
  accounts TEXT NOT NULL, -- 科目の番号(借方/貸方)
  hidden   INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0,1)), -- 行ごと出さないか
  UNIQUE (name, accounts)
) STRICT;

-- @ watch_skips 来なかった月
CREATE TABLE watch_skips (
  watch_id INTEGER NOT NULL REFERENCES watches(id) ON DELETE CASCADE, -- 決めた相手
  month    TEXT NOT NULL CHECK (month GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]'), -- 月
  PRIMARY KEY (watch_id, month)
) STRICT;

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

-- 設定

-- @ preferences 画面の設定
CREATE TABLE preferences (
  name  TEXT PRIMARY KEY NOT NULL, -- 設定の名前
  value TEXT NOT NULL -- 選んだもの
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

CREATE TRIGGER log_no_replace BEFORE INSERT ON setting_log WHEN EXISTS (SELECT 1 FROM setting_log WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, '履歴は書き換えられません'); END;
CREATE TRIGGER log_no_update BEFORE UPDATE ON setting_log BEGIN SELECT RAISE(ABORT, '履歴は書き換えられません'); END;
CREATE TRIGGER log_no_delete BEFORE DELETE ON setting_log BEGIN SELECT RAISE(ABORT, '履歴は消せません'); END;
