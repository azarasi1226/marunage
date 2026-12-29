-- まるなげ会計 データベースの原本(SQLite)
-- 接続するたびに PRAGMA foreign_keys = ON を実行すること。
-- 「--」の説明は tools/gen_er.py が読み取り、docs/er.html を作る。
-- 形を変えるときは、このファイルを直さず、次の番号のファイルを足す。

-- 科目と決算書

-- @ statement_lines 決算書の見出し
CREATE TABLE statement_lines (
  id          INTEGER PRIMARY KEY, -- 番号
  statement   TEXT NOT NULL CHECK (statement IN ('pl','bs')), -- 損益計算書か貸借対照表か
  parent_id   INTEGER REFERENCES statement_lines(id), -- 親の見出し
  name        TEXT NOT NULL, -- 見出しの名前
  sort_order  INTEGER NOT NULL -- 並び順
) STRICT;

-- @ accounts 勘定科目
CREATE TABLE accounts (
  id                INTEGER PRIMARY KEY, -- 番号
  system_code       TEXT UNIQUE, -- 計算で使う特別な科目の印(事業主貸、元入金、商品など)
  name              TEXT NOT NULL UNIQUE, -- 科目名
  kind              TEXT NOT NULL CHECK (kind IN ('asset','liability','equity','revenue','expense')), -- 資産・負債・資本・収益・費用
  statement_line_id INTEGER REFERENCES statement_lines(id), -- 決算書の表示先
  sort_order        INTEGER NOT NULL, -- 並び順
  is_active         INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1)), -- 選ぶときに出すか
  reading           TEXT NOT NULL DEFAULT '', -- 読みがな(検索に使う)
  is_own            INTEGER NOT NULL DEFAULT 0 CHECK (is_own IN (0,1)) -- 自分で足した科目か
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

-- 使い始めの残高は、帳簿に1つだけ
CREATE UNIQUE INDEX uq_entries_opening ON entries(kind) WHERE kind = 'opening';
CREATE INDEX idx_revisions_date ON entry_revisions(date);
CREATE INDEX idx_lines_match ON entry_lines(account_id, side, amount);
CREATE INDEX idx_lines_amount ON entry_lines(amount, side);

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

-- 年の締め。締めた記録も足すだけ

-- @ closings 年の締め
CREATE TABLE closings (
  id          INTEGER PRIMARY KEY, -- 番号
  year        INTEGER NOT NULL, -- 会計年度
  action      TEXT NOT NULL CHECK (action IN ('close','reopen')), -- 締めたか、外したか
  recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 締めた日時、外した日時
) STRICT;

-- @ closing_balances 締めたときの、翌年に移す残高
CREATE TABLE closing_balances (
  closing_id INTEGER NOT NULL REFERENCES closings(id), -- 年の締め
  account_id INTEGER NOT NULL REFERENCES accounts(id), -- 科目
  amount     INTEGER NOT NULL CHECK (amount <> 0), -- 借方の合計 − 貸方の合計
  PRIMARY KEY (closing_id, account_id)
) STRICT;

CREATE INDEX idx_closings_year ON closings(year, id);

CREATE TRIGGER closings_no_replace BEFORE INSERT ON closings WHEN EXISTS (SELECT 1 FROM closings WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closings_no_update BEFORE UPDATE ON closings BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closings_no_delete BEFORE DELETE ON closings BEGIN SELECT RAISE(ABORT, '締めの記録は消せません'); END;
CREATE TRIGGER closing_balances_no_replace BEFORE INSERT ON closing_balances
WHEN EXISTS (SELECT 1 FROM closing_balances WHERE closing_id = NEW.closing_id AND account_id = NEW.account_id)
BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closing_balances_no_update BEFORE UPDATE ON closing_balances BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closing_balances_no_delete BEFORE DELETE ON closing_balances BEGIN SELECT RAISE(ABORT, '締めの記録は消せません'); END;

-- 今締めている年と、その締めの番号
CREATE VIEW closed_years AS
SELECT year, id FROM closings c
 WHERE action = 'close' AND id = (SELECT MAX(id) FROM closings WHERE year = c.year);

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

-- @ change_sets 変更案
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
  change_set_id  INTEGER NOT NULL REFERENCES change_sets(id), -- 変更案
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
  settled        INTEGER NOT NULL DEFAULT 0 CHECK (settled IN (0,1)), -- 二重ではないと、本人が決めたか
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

CREATE INDEX idx_drafts_set ON drafts(change_set_id);
-- 同じ明細からの追加は、却下したものを除いて1件だけ
CREATE UNIQUE INDEX uq_drafts_item ON drafts(source_item_id) WHERE action = 'create' AND status <> 'rejected';

-- 承認か却下をした下書きは変えられない
CREATE TRIGGER drafts_no_replace BEFORE INSERT ON drafts WHEN EXISTS (SELECT 1 FROM drafts WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, '下書きは上書きできません'); END;
CREATE TRIGGER drafts_start BEFORE INSERT ON drafts WHEN NEW.status <> 'pending'
BEGIN SELECT RAISE(ABORT, '下書きは承認待ちから始めます'); END;
CREATE TRIGGER drafts_approve BEFORE UPDATE ON drafts
WHEN NEW.status = 'approved' AND NOT EXISTS (SELECT 1 FROM entry_revisions WHERE draft_id = NEW.id)
BEGIN SELECT RAISE(ABORT, '仕訳がないので承認にできません'); END;
CREATE TRIGGER drafts_frozen BEFORE UPDATE ON drafts WHEN OLD.status <> 'pending'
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
  change_set_id INTEGER REFERENCES change_sets(id), -- 出した変更案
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

-- はじめから入っているもの

-- 青色申告決算書(一般用)の行。親のある行は、その部分の中に載る
INSERT INTO statement_lines (id, statement, parent_id, name, sort_order) VALUES
  (1, 'pl', NULL, '売上(収入)金額', 10),
  (2, 'pl', NULL, '売上原価', 20),
  (3, 'pl', 2, '期首商品棚卸高', 30),
  (4, 'pl', 2, '仕入金額', 40),
  (5, 'pl', 2, '期末商品棚卸高', 50),
  (6, 'pl', NULL, '経費', 60),
  (7, 'pl', 6, '租税公課', 70),
  (8, 'pl', 6, '荷造運賃', 80),
  (9, 'pl', 6, '水道光熱費', 90),
  (10, 'pl', 6, '旅費交通費', 100),
  (11, 'pl', 6, '通信費', 110),
  (12, 'pl', 6, '広告宣伝費', 120),
  (13, 'pl', 6, '接待交際費', 130),
  (14, 'pl', 6, '損害保険料', 140),
  (15, 'pl', 6, '修繕費', 150),
  (16, 'pl', 6, '消耗品費', 160),
  (17, 'pl', 6, '減価償却費', 170),
  (18, 'pl', 6, '福利厚生費', 180),
  (19, 'pl', 6, '給料賃金', 190),
  (20, 'pl', 6, '外注工賃', 200),
  (21, 'pl', 6, '利子割引料', 210),
  (22, 'pl', 6, '地代家賃', 220),
  (23, 'pl', 6, '貸倒金', 230),
  (24, 'pl', 6, '雑費', 240),
  (25, 'pl', NULL, '貸倒引当金の繰戻額', 250),
  (26, 'pl', NULL, '専従者給与', 260),
  (27, 'pl', NULL, '貸倒引当金の繰入額', 270),
  (28, 'bs', NULL, '資産の部', 280),
  (29, 'bs', 28, '現金', 290),
  (30, 'bs', 28, '当座預金', 300),
  (31, 'bs', 28, '定期預金', 310),
  (32, 'bs', 28, 'その他の預金', 320),
  (33, 'bs', 28, '受取手形', 330),
  (34, 'bs', 28, '売掛金', 340),
  (35, 'bs', 28, '有価証券', 350),
  (36, 'bs', 28, '棚卸資産', 360),
  (37, 'bs', 28, '前払金', 370),
  (38, 'bs', 28, '貸付金', 380),
  (39, 'bs', 28, '建物', 390),
  (40, 'bs', 28, '建物附属設備', 400),
  (41, 'bs', 28, '機械装置', 410),
  (42, 'bs', 28, '車両運搬具', 420),
  (43, 'bs', 28, '工具 器具 備品', 430),
  (44, 'bs', 28, '土地', 440),
  (45, 'bs', 28, '事業主貸', 450),
  (46, 'bs', NULL, '負債の部', 460),
  (47, 'bs', 46, '支払手形', 470),
  (48, 'bs', 46, '買掛金', 480),
  (49, 'bs', 46, '借入金', 490),
  (50, 'bs', 46, '未払金', 500),
  (51, 'bs', 46, '前受金', 510),
  (52, 'bs', 46, '預り金', 520),
  (53, 'bs', 46, '貸倒引当金', 530),
  (54, 'bs', NULL, '資本の部', 540),
  (55, 'bs', 54, '事業主借', 550),
  (56, 'bs', 54, '元入金', 560);

-- 標準の科目。用紙に行がない科目は、部分(経費、資産の部など)につなぎ、科目の名前のまま載せる。
-- 計算が使う期首と期末の棚卸高は、選ぶときに出さない
INSERT INTO accounts (name, reading, kind, statement_line_id, system_code, sort_order, is_active)
SELECT column1, column2, column3, (SELECT id FROM statement_lines WHERE name = column4), column5, column6, column7 FROM (VALUES
  ('現金', 'げんきん', 'asset', '現金', NULL, 1010, 1),
  ('当座預金', 'とうざよきん', 'asset', '当座預金', NULL, 1020, 0),
  ('定期預金', 'ていきよきん', 'asset', '定期預金', NULL, 1030, 0),
  ('普通預金', 'ふつうよきん', 'asset', 'その他の預金', NULL, 1040, 1),
  ('受取手形', 'うけとりてがた', 'asset', '受取手形', NULL, 1050, 0),
  ('売掛金', 'うりかけきん', 'asset', '売掛金', NULL, 1060, 1),
  ('有価証券', 'ゆうかしょうけん', 'asset', '有価証券', NULL, 1070, 0),
  ('前払金', 'まえばらいきん', 'asset', '前払金', NULL, 1080, 1),
  ('貸付金', 'かしつけきん', 'asset', '貸付金', NULL, 1090, 0),
  ('商品', 'しょうひん', 'asset', '棚卸資産', 'stock', 1100, 0),
  ('建物', 'たてもの', 'asset', '建物', NULL, 1110, 0),
  ('建物附属設備', 'たてものふぞくせつび', 'asset', '建物附属設備', NULL, 1120, 0),
  ('機械装置', 'きかいそうち', 'asset', '機械装置', NULL, 1130, 0),
  ('車両運搬具', 'しゃりょううんぱんぐ', 'asset', '車両運搬具', NULL, 1140, 1),
  ('工具器具備品', 'こうぐきぐびひん', 'asset', '工具 器具 備品', NULL, 1150, 1),
  ('土地', 'とち', 'asset', '土地', NULL, 1160, 0),
  ('開業費', 'かいぎょうひ', 'asset', '資産の部', NULL, 1170, 0),
  ('仮払消費税等', 'かりばらいしょうひぜいとう', 'asset', '資産の部', NULL, 1180, 0),
  ('未収消費税等', 'みしゅうしょうひぜいとう', 'asset', '資産の部', NULL, 1190, 0),
  ('事業主貸', 'じぎょうぬしかし', 'asset', '事業主貸', 'owner_draw', 1900, 1),
  ('支払手形', 'しはらいてがた', 'liability', '支払手形', NULL, 2010, 0),
  ('買掛金', 'かいかけきん', 'liability', '買掛金', NULL, 2020, 1),
  ('借入金', 'かりいれきん', 'liability', '借入金', NULL, 2030, 1),
  ('未払金', 'みばらいきん', 'liability', '未払金', NULL, 2040, 1),
  ('前受金', 'まえうけきん', 'liability', '前受金', NULL, 2050, 1),
  ('預り金', 'あずかりきん', 'liability', '預り金', NULL, 2060, 1),
  ('貸倒引当金', 'かしだおれひきあてきん', 'liability', '貸倒引当金', NULL, 2070, 0),
  ('仮受消費税等', 'かりうけしょうひぜいとう', 'liability', '負債の部', NULL, 2080, 0),
  ('未払消費税等', 'みばらいしょうひぜいとう', 'liability', '負債の部', NULL, 2090, 0),
  ('事業主借', 'じぎょうぬしかり', 'equity', '事業主借', 'owner_loan', 3010, 1),
  ('元入金', 'もといれきん', 'equity', '元入金', 'capital', 3020, 1),
  ('売上', 'うりあげ', 'revenue', '売上(収入)金額', NULL, 4010, 1),
  ('家事消費等', 'かじしょうひとう', 'revenue', '売上(収入)金額', NULL, 4020, 0),
  ('雑収入', 'ざつしゅうにゅう', 'revenue', '売上(収入)金額', NULL, 4030, 1),
  ('貸倒引当金戻入額', 'かしだおれひきあてきんもどしいれがく', 'revenue', '貸倒引当金の繰戻額', NULL, 4040, 0),
  ('仕入', 'しいれ', 'expense', '仕入金額', NULL, 5010, 1),
  ('租税公課', 'そぜいこうか', 'expense', '租税公課', NULL, 5020, 1),
  ('荷造運賃', 'にづくりうんちん', 'expense', '荷造運賃', NULL, 5030, 1),
  ('水道光熱費', 'すいどうこうねつひ', 'expense', '水道光熱費', NULL, 5040, 1),
  ('旅費交通費', 'りょひこうつうひ', 'expense', '旅費交通費', NULL, 5050, 1),
  ('通信費', 'つうしんひ', 'expense', '通信費', NULL, 5060, 1),
  ('広告宣伝費', 'こうこくせんでんひ', 'expense', '広告宣伝費', NULL, 5070, 1),
  ('接待交際費', 'せったいこうさいひ', 'expense', '接待交際費', NULL, 5080, 1),
  ('損害保険料', 'そんがいほけんりょう', 'expense', '損害保険料', NULL, 5090, 1),
  ('修繕費', 'しゅうぜんひ', 'expense', '修繕費', NULL, 5100, 1),
  ('消耗品費', 'しょうもうひんひ', 'expense', '消耗品費', NULL, 5110, 1),
  ('減価償却費', 'げんかしょうきゃくひ', 'expense', '減価償却費', NULL, 5120, 1),
  ('福利厚生費', 'ふくりこうせいひ', 'expense', '福利厚生費', NULL, 5130, 1),
  ('給料賃金', 'きゅうりょうちんぎん', 'expense', '給料賃金', NULL, 5140, 0),
  ('外注工賃', 'がいちゅうこうちん', 'expense', '外注工賃', NULL, 5150, 1),
  ('利子割引料', 'りしわりびきりょう', 'expense', '利子割引料', NULL, 5160, 1),
  ('地代家賃', 'ちだいやちん', 'expense', '地代家賃', NULL, 5170, 1),
  ('貸倒金', 'かしだおれきん', 'expense', '貸倒金', NULL, 5180, 0),
  ('雑費', 'ざっぴ', 'expense', '雑費', NULL, 5190, 1),
  ('諸会費', 'しょかいひ', 'expense', '経費', NULL, 5200, 1),
  ('期首商品棚卸高', 'きしゅしょうひんたなおろしだか', 'expense', '期首商品棚卸高', 'opening_stock', 5210, 0),
  ('期末商品棚卸高', 'きまつしょうひんたなおろしだか', 'expense', '期末商品棚卸高', 'closing_stock', 5220, 0),
  ('専従者給与', 'せんじゅうしゃきゅうよ', 'expense', '専従者給与', NULL, 5230, 0),
  ('貸倒引当金繰入額', 'かしだおれひきあてきんくりいれがく', 'expense', '貸倒引当金の繰入額', NULL, 5240, 0)
);
