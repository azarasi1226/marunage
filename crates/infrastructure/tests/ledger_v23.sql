-- 版23の帳簿の形。from_0023.sql を確かめるテストだけが使う
BEGIN TRANSACTION;
CREATE TABLE accounts (
  id                INTEGER PRIMARY KEY,
  system_code       TEXT UNIQUE,
  name              TEXT NOT NULL UNIQUE,
  kind              TEXT NOT NULL CHECK (kind IN ('asset','liability','equity','revenue','expense')),
  statement_line_id INTEGER REFERENCES statement_lines(id),
  sort_order        INTEGER NOT NULL,
  is_active         INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1))
, reading TEXT NOT NULL DEFAULT '', is_own INTEGER NOT NULL DEFAULT 0 CHECK (is_own IN (0,1))) STRICT;
INSERT INTO "accounts" VALUES(1,NULL,'現金','asset',29,1010,1,'げんきん',0);
INSERT INTO "accounts" VALUES(2,NULL,'普通預金','asset',32,1040,1,'ふつうよきん',0);
INSERT INTO "accounts" VALUES(3,NULL,'定期預金','asset',31,1030,0,'ていきよきん',0);
INSERT INTO "accounts" VALUES(4,NULL,'売掛金','asset',34,1060,1,'うりかけきん',0);
INSERT INTO "accounts" VALUES(5,NULL,'前払金','asset',37,1080,1,'まえばらいきん',0);
INSERT INTO "accounts" VALUES(6,NULL,'車両運搬具','asset',42,1140,1,'しゃりょううんぱんぐ',0);
INSERT INTO "accounts" VALUES(7,NULL,'工具器具備品','asset',43,1150,1,'こうぐきぐびひん',0);
INSERT INTO "accounts" VALUES(8,'owner_draw','事業主貸','asset',45,1900,1,'じぎょうぬしかし',0);
INSERT INTO "accounts" VALUES(9,NULL,'買掛金','liability',48,2020,1,'かいかけきん',0);
INSERT INTO "accounts" VALUES(10,NULL,'未払金','liability',50,2040,1,'みばらいきん',0);
INSERT INTO "accounts" VALUES(11,NULL,'借入金','liability',49,2030,1,'かりいれきん',0);
INSERT INTO "accounts" VALUES(12,NULL,'前受金','liability',51,2050,1,'まえうけきん',0);
INSERT INTO "accounts" VALUES(13,NULL,'預り金','liability',52,2060,1,'あずかりきん',0);
INSERT INTO "accounts" VALUES(14,'owner_loan','事業主借','equity',55,3010,1,'じぎょうぬしかり',0);
INSERT INTO "accounts" VALUES(15,'capital','元入金','equity',56,3020,1,'もといれきん',0);
INSERT INTO "accounts" VALUES(16,NULL,'売上','revenue',1,4010,1,'うりあげ',0);
INSERT INTO "accounts" VALUES(17,NULL,'雑収入','revenue',1,4030,1,'ざつしゅうにゅう',0);
INSERT INTO "accounts" VALUES(18,NULL,'仕入','expense',4,5010,1,'しいれ',0);
INSERT INTO "accounts" VALUES(19,NULL,'租税公課','expense',7,5020,1,'そぜいこうか',0);
INSERT INTO "accounts" VALUES(20,NULL,'荷造運賃','expense',8,5030,1,'にづくりうんちん',0);
INSERT INTO "accounts" VALUES(21,NULL,'水道光熱費','expense',9,5040,1,'すいどうこうねつひ',0);
INSERT INTO "accounts" VALUES(22,NULL,'旅費交通費','expense',10,5050,1,'りょひこうつうひ',0);
INSERT INTO "accounts" VALUES(23,NULL,'通信費','expense',11,5060,1,'つうしんひ',0);
INSERT INTO "accounts" VALUES(24,NULL,'広告宣伝費','expense',12,5070,1,'こうこくせんでんひ',0);
INSERT INTO "accounts" VALUES(25,NULL,'接待交際費','expense',13,5080,1,'せったいこうさいひ',0);
INSERT INTO "accounts" VALUES(26,NULL,'損害保険料','expense',14,5090,1,'そんがいほけんりょう',0);
INSERT INTO "accounts" VALUES(27,NULL,'修繕費','expense',15,5100,1,'しゅうぜんひ',0);
INSERT INTO "accounts" VALUES(28,NULL,'消耗品費','expense',16,5110,1,'しょうもうひんひ',0);
INSERT INTO "accounts" VALUES(29,NULL,'減価償却費','expense',17,5120,1,'げんかしょうきゃくひ',0);
INSERT INTO "accounts" VALUES(30,NULL,'福利厚生費','expense',18,5130,1,'ふくりこうせいひ',0);
INSERT INTO "accounts" VALUES(31,NULL,'給料賃金','expense',19,5140,0,'きゅうりょうちんぎん',0);
INSERT INTO "accounts" VALUES(32,NULL,'外注工賃','expense',20,5150,1,'がいちゅうこうちん',0);
INSERT INTO "accounts" VALUES(33,NULL,'利子割引料','expense',21,5160,1,'りしわりびきりょう',0);
INSERT INTO "accounts" VALUES(34,NULL,'地代家賃','expense',22,5170,1,'ちだいやちん',0);
INSERT INTO "accounts" VALUES(35,NULL,'貸倒金','expense',23,5180,0,'かしだおれきん',0);
INSERT INTO "accounts" VALUES(36,NULL,'諸会費','expense',6,5200,1,'しょかいひ',0);
INSERT INTO "accounts" VALUES(37,NULL,'雑費','expense',24,5190,1,'ざっぴ',0);
INSERT INTO "accounts" VALUES(38,NULL,'家事消費等','revenue',1,4020,0,'かじしょうひとう',0);
INSERT INTO "accounts" VALUES(39,NULL,'貸倒引当金戻入額','revenue',25,4040,0,'かしだおれひきあてきんもどしいれがく',0);
INSERT INTO "accounts" VALUES(40,'opening_stock','期首商品棚卸高','expense',3,5210,0,'きしゅしょうひんたなおろしだか',0);
INSERT INTO "accounts" VALUES(41,'closing_stock','期末商品棚卸高','expense',5,5220,0,'きまつしょうひんたなおろしだか',0);
INSERT INTO "accounts" VALUES(42,NULL,'専従者給与','expense',26,5230,0,'せんじゅうしゃきゅうよ',0);
INSERT INTO "accounts" VALUES(43,NULL,'貸倒引当金繰入額','expense',27,5240,0,'かしだおれひきあてきんくりいれがく',0);
INSERT INTO "accounts" VALUES(44,NULL,'当座預金','asset',30,1020,0,'とうざよきん',0);
INSERT INTO "accounts" VALUES(45,NULL,'受取手形','asset',33,1050,0,'うけとりてがた',0);
INSERT INTO "accounts" VALUES(46,NULL,'有価証券','asset',35,1070,0,'ゆうかしょうけん',0);
INSERT INTO "accounts" VALUES(47,NULL,'貸付金','asset',38,1090,0,'かしつけきん',0);
INSERT INTO "accounts" VALUES(48,'stock','商品','asset',36,1100,0,'しょうひん',0);
INSERT INTO "accounts" VALUES(49,NULL,'建物','asset',39,1110,0,'たてもの',0);
INSERT INTO "accounts" VALUES(50,NULL,'建物附属設備','asset',40,1120,0,'たてものふぞくせつび',0);
INSERT INTO "accounts" VALUES(51,NULL,'機械装置','asset',41,1130,0,'きかいそうち',0);
INSERT INTO "accounts" VALUES(52,NULL,'土地','asset',44,1160,0,'とち',0);
INSERT INTO "accounts" VALUES(53,NULL,'開業費','asset',28,1170,0,'かいぎょうひ',0);
INSERT INTO "accounts" VALUES(54,NULL,'仮払消費税等','asset',28,1180,0,'かりばらいしょうひぜいとう',0);
INSERT INTO "accounts" VALUES(55,NULL,'未収消費税等','asset',28,1190,0,'みしゅうしょうひぜいとう',0);
INSERT INTO "accounts" VALUES(56,NULL,'支払手形','liability',47,2010,0,'しはらいてがた',0);
INSERT INTO "accounts" VALUES(57,NULL,'貸倒引当金','liability',53,2070,0,'かしだおれひきあてきん',0);
INSERT INTO "accounts" VALUES(58,NULL,'仮受消費税等','liability',46,2080,0,'かりうけしょうひぜいとう',0);
INSERT INTO "accounts" VALUES(59,NULL,'未払消費税等','liability',46,2090,0,'みばらいしょうひぜいとう',0);
CREATE TABLE business_ratios (
  year       INTEGER NOT NULL,
  account_id INTEGER NOT NULL REFERENCES accounts(id),
  ratio_bp   INTEGER NOT NULL CHECK (ratio_bp BETWEEN 0 AND 10000),
  PRIMARY KEY (year, account_id)
) STRICT;
CREATE TABLE change_sets (
  id         INTEGER PRIMARY KEY,
  title      TEXT NOT NULL,
  created_by TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
, year INTEGER NOT NULL DEFAULT 0) STRICT;
CREATE TABLE chat_messages (
  chat_id       INTEGER NOT NULL REFERENCES chats(id),
  no            INTEGER NOT NULL,
  kind          TEXT NOT NULL CHECK (kind IN ('asked','answered','did','drafted')),
  text          TEXT NOT NULL DEFAULT '',
  detail        TEXT NOT NULL DEFAULT '',
  change_set_id INTEGER REFERENCES change_sets(id),
  created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  PRIMARY KEY (chat_id, no),
  CHECK ((kind = 'drafted') = (change_set_id IS NOT NULL))
) STRICT;
CREATE TABLE chats (
  id         INTEGER PRIMARY KEY,
  title      TEXT NOT NULL CHECK (title <> ''),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
, year INTEGER NOT NULL DEFAULT 0) STRICT;
CREATE TABLE closing_balances (
  closing_id INTEGER NOT NULL REFERENCES closings(id),
  account_id INTEGER NOT NULL REFERENCES accounts(id),
  amount     INTEGER NOT NULL CHECK (amount <> 0),
  PRIMARY KEY (closing_id, account_id)
) STRICT;
CREATE TABLE closings (
  id          INTEGER PRIMARY KEY,
  year        INTEGER NOT NULL,
  action      TEXT NOT NULL CHECK (action IN ('close','reopen')),
  recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
) STRICT;
CREATE TABLE distinct_entries (
  entry_no INTEGER NOT NULL REFERENCES entries(no),
  other_no INTEGER NOT NULL REFERENCES entries(no) CHECK (entry_no < other_no),
  PRIMARY KEY (entry_no, other_no)
) STRICT;
CREATE TABLE distinct_names (
  name  TEXT NOT NULL,
  other TEXT NOT NULL CHECK (name < other),
  PRIMARY KEY (name, other)
) STRICT;
CREATE TABLE "draft_lines" (
  draft_id   INTEGER NOT NULL REFERENCES drafts(id) ON DELETE CASCADE,
  line_no    INTEGER NOT NULL,
  side       TEXT NOT NULL CHECK (side IN ('debit','credit')),
  account_id INTEGER REFERENCES accounts(id),
  amount     INTEGER CHECK (amount > 0),
  PRIMARY KEY (draft_id, line_no)
) STRICT;
CREATE TABLE "drafts" (
  id             INTEGER PRIMARY KEY,
  change_set_id  INTEGER NOT NULL REFERENCES change_sets(id),
  action         TEXT NOT NULL CHECK (action IN ('create','update','delete')),
  entry_no       INTEGER,
  base_rev       INTEGER,
  date           TEXT CHECK (date IS NULL OR date(date) IS date),
  summary        TEXT,
  partner        TEXT,
  reason         TEXT NOT NULL,
  source_item_id INTEGER REFERENCES source_items(id),
  status         TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','rejected')),
  decided_at     TEXT,
  settled        INTEGER NOT NULL DEFAULT 0 CHECK (settled IN (0,1)),
  FOREIGN KEY (entry_no, base_rev) REFERENCES entry_revisions(entry_no, rev),
  CHECK ((action = 'create') = (entry_no IS NULL)),
  CHECK ((entry_no IS NULL) = (base_rev IS NULL)),
  CHECK ((status = 'pending') = (decided_at IS NULL))
) STRICT;
CREATE TABLE entries (
  no         INTEGER PRIMARY KEY AUTOINCREMENT,
  kind       TEXT NOT NULL DEFAULT 'normal' CHECK (kind IN ('normal','opening')),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
) STRICT;
CREATE TABLE entry_lines (
  entry_no     INTEGER NOT NULL,
  rev          INTEGER NOT NULL,
  line_no      INTEGER NOT NULL,
  side         TEXT NOT NULL CHECK (side IN ('debit','credit')),
  account_id   INTEGER NOT NULL REFERENCES accounts(id),
  account_name TEXT NOT NULL,
  amount       INTEGER NOT NULL CHECK (amount > 0),
  PRIMARY KEY (entry_no, rev, line_no),
  FOREIGN KEY (entry_no, rev) REFERENCES entry_revisions(entry_no, rev) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE TABLE entry_revisions (
  entry_no    INTEGER NOT NULL REFERENCES entries(no),
  rev         INTEGER NOT NULL CHECK (rev >= 1),
  action      TEXT NOT NULL CHECK (action IN ('create','update','delete','restore')),
  date        TEXT CHECK (date IS NULL OR date(date) IS date),
  summary     TEXT,
  partner     TEXT,
  origin      TEXT NOT NULL CHECK (origin IN ('human','ai','rule','system')),
  recorded_by TEXT NOT NULL,
  reason      TEXT,
  draft_id    INTEGER UNIQUE REFERENCES drafts(id),
  recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  PRIMARY KEY (entry_no, rev),
  CHECK (action = 'delete' OR (date IS NOT NULL AND summary IS NOT NULL))
) STRICT;
CREATE TABLE preferences (
  name  TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL
) STRICT;
CREATE TABLE setting_log (
  id          INTEGER PRIMARY KEY,
  target      TEXT NOT NULL,
  target_key  TEXT NOT NULL,
  before_json TEXT CHECK (before_json IS NULL OR json_valid(before_json)),
  after_json  TEXT CHECK (after_json IS NULL OR json_valid(after_json)),
  changed_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
) STRICT;
CREATE TABLE source_items (
  id          INTEGER PRIMARY KEY,
  source_id   INTEGER NOT NULL REFERENCES sources(id),
  row_no      INTEGER NOT NULL,
  date        TEXT CHECK (date IS NULL OR date(date) IS date),
  amount      INTEGER,
  description TEXT NOT NULL,
  UNIQUE (source_id, row_no)
) STRICT;
CREATE TABLE sources (
  id          INTEGER PRIMARY KEY,
  kind        TEXT NOT NULL CHECK (kind IN ('csv','receipt')),
  file_name   TEXT NOT NULL,
  sha256      TEXT NOT NULL UNIQUE,
  imported_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
, account_id INTEGER REFERENCES accounts(id), unread INTEGER NOT NULL DEFAULT 0, sorted_at TEXT, path TEXT, bill INTEGER NOT NULL DEFAULT 0 CHECK (bill IN (0,1)), old INTEGER NOT NULL DEFAULT 0, doubt INTEGER NOT NULL DEFAULT 0 CHECK (doubt IN (0,1)), year INTEGER NOT NULL DEFAULT 0) STRICT;
CREATE TABLE statement_lines (
  id          INTEGER PRIMARY KEY,
  statement   TEXT NOT NULL CHECK (statement IN ('pl','bs')),
  parent_id   INTEGER REFERENCES statement_lines(id),
  name        TEXT NOT NULL,
  sort_order  INTEGER NOT NULL,
  visibility  TEXT NOT NULL DEFAULT 'always' CHECK (visibility IN ('always','nonzero','hidden')),
  invert_sign INTEGER NOT NULL DEFAULT 0 CHECK (invert_sign IN (0,1))
) STRICT;
INSERT INTO "statement_lines" VALUES(1,'pl',NULL,'売上(収入)金額',10,'always',0);
INSERT INTO "statement_lines" VALUES(2,'pl',NULL,'売上原価',20,'always',0);
INSERT INTO "statement_lines" VALUES(3,'pl',2,'期首商品棚卸高',30,'always',0);
INSERT INTO "statement_lines" VALUES(4,'pl',2,'仕入金額',40,'always',0);
INSERT INTO "statement_lines" VALUES(5,'pl',2,'期末商品棚卸高',50,'always',1);
INSERT INTO "statement_lines" VALUES(6,'pl',NULL,'経費',60,'always',0);
INSERT INTO "statement_lines" VALUES(7,'pl',6,'租税公課',70,'always',0);
INSERT INTO "statement_lines" VALUES(8,'pl',6,'荷造運賃',80,'always',0);
INSERT INTO "statement_lines" VALUES(9,'pl',6,'水道光熱費',90,'always',0);
INSERT INTO "statement_lines" VALUES(10,'pl',6,'旅費交通費',100,'always',0);
INSERT INTO "statement_lines" VALUES(11,'pl',6,'通信費',110,'always',0);
INSERT INTO "statement_lines" VALUES(12,'pl',6,'広告宣伝費',120,'always',0);
INSERT INTO "statement_lines" VALUES(13,'pl',6,'接待交際費',130,'always',0);
INSERT INTO "statement_lines" VALUES(14,'pl',6,'損害保険料',140,'always',0);
INSERT INTO "statement_lines" VALUES(15,'pl',6,'修繕費',150,'always',0);
INSERT INTO "statement_lines" VALUES(16,'pl',6,'消耗品費',160,'always',0);
INSERT INTO "statement_lines" VALUES(17,'pl',6,'減価償却費',170,'always',0);
INSERT INTO "statement_lines" VALUES(18,'pl',6,'福利厚生費',180,'always',0);
INSERT INTO "statement_lines" VALUES(19,'pl',6,'給料賃金',190,'always',0);
INSERT INTO "statement_lines" VALUES(20,'pl',6,'外注工賃',200,'always',0);
INSERT INTO "statement_lines" VALUES(21,'pl',6,'利子割引料',210,'always',0);
INSERT INTO "statement_lines" VALUES(22,'pl',6,'地代家賃',220,'always',0);
INSERT INTO "statement_lines" VALUES(23,'pl',6,'貸倒金',230,'always',0);
INSERT INTO "statement_lines" VALUES(24,'pl',6,'雑費',240,'always',0);
INSERT INTO "statement_lines" VALUES(25,'pl',NULL,'貸倒引当金の繰戻額',250,'always',0);
INSERT INTO "statement_lines" VALUES(26,'pl',NULL,'専従者給与',260,'always',0);
INSERT INTO "statement_lines" VALUES(27,'pl',NULL,'貸倒引当金の繰入額',270,'always',0);
INSERT INTO "statement_lines" VALUES(28,'bs',NULL,'資産の部',280,'always',0);
INSERT INTO "statement_lines" VALUES(29,'bs',28,'現金',290,'always',0);
INSERT INTO "statement_lines" VALUES(30,'bs',28,'当座預金',300,'always',0);
INSERT INTO "statement_lines" VALUES(31,'bs',28,'定期預金',310,'always',0);
INSERT INTO "statement_lines" VALUES(32,'bs',28,'その他の預金',320,'always',0);
INSERT INTO "statement_lines" VALUES(33,'bs',28,'受取手形',330,'always',0);
INSERT INTO "statement_lines" VALUES(34,'bs',28,'売掛金',340,'always',0);
INSERT INTO "statement_lines" VALUES(35,'bs',28,'有価証券',350,'always',0);
INSERT INTO "statement_lines" VALUES(36,'bs',28,'棚卸資産',360,'always',0);
INSERT INTO "statement_lines" VALUES(37,'bs',28,'前払金',370,'always',0);
INSERT INTO "statement_lines" VALUES(38,'bs',28,'貸付金',380,'always',0);
INSERT INTO "statement_lines" VALUES(39,'bs',28,'建物',390,'always',0);
INSERT INTO "statement_lines" VALUES(40,'bs',28,'建物附属設備',400,'always',0);
INSERT INTO "statement_lines" VALUES(41,'bs',28,'機械装置',410,'always',0);
INSERT INTO "statement_lines" VALUES(42,'bs',28,'車両運搬具',420,'always',0);
INSERT INTO "statement_lines" VALUES(43,'bs',28,'工具 器具 備品',430,'always',0);
INSERT INTO "statement_lines" VALUES(44,'bs',28,'土地',440,'always',0);
INSERT INTO "statement_lines" VALUES(45,'bs',28,'事業主貸',450,'always',0);
INSERT INTO "statement_lines" VALUES(46,'bs',NULL,'負債の部',460,'always',0);
INSERT INTO "statement_lines" VALUES(47,'bs',46,'支払手形',470,'always',0);
INSERT INTO "statement_lines" VALUES(48,'bs',46,'買掛金',480,'always',0);
INSERT INTO "statement_lines" VALUES(49,'bs',46,'借入金',490,'always',0);
INSERT INTO "statement_lines" VALUES(50,'bs',46,'未払金',500,'always',0);
INSERT INTO "statement_lines" VALUES(51,'bs',46,'前受金',510,'always',0);
INSERT INTO "statement_lines" VALUES(52,'bs',46,'預り金',520,'always',0);
INSERT INTO "statement_lines" VALUES(53,'bs',46,'貸倒引当金',530,'always',0);
INSERT INTO "statement_lines" VALUES(54,'bs',NULL,'資本の部',540,'always',0);
INSERT INTO "statement_lines" VALUES(55,'bs',54,'事業主借',550,'always',0);
INSERT INTO "statement_lines" VALUES(56,'bs',54,'元入金',560,'always',0);
CREATE TABLE stocks (
  year   INTEGER PRIMARY KEY,
  amount INTEGER NOT NULL CHECK (amount BETWEEN 0 AND 999999999999)
) STRICT;
CREATE TABLE watch_skips (
  watch_id INTEGER NOT NULL REFERENCES watches(id) ON DELETE CASCADE,
  month    TEXT NOT NULL CHECK (month GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]'),
  PRIMARY KEY (watch_id, month)
) STRICT;
CREATE TABLE watches (
  id       INTEGER PRIMARY KEY,
  name     TEXT NOT NULL,
  accounts TEXT NOT NULL,
  hidden INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0,1)),
  UNIQUE (name, accounts)
) STRICT;
CREATE INDEX idx_revisions_date    ON entry_revisions(date);
CREATE INDEX idx_lines_account     ON entry_lines(account_id);
CREATE INDEX idx_items_match       ON source_items(date, amount);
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
CREATE VIEW current_entries AS
SELECT r.*, e.kind, e.created_at
  FROM entry_revisions r JOIN entries e ON e.no = r.entry_no
 WHERE r.rev = (SELECT MAX(rev) FROM entry_revisions WHERE entry_no = r.entry_no)
   AND r.action <> 'delete';
CREATE VIEW current_lines AS
SELECT c.date, c.summary, c.partner, c.kind, l.*
  FROM current_entries c JOIN entry_lines l ON l.entry_no = c.entry_no AND l.rev = c.rev;
CREATE UNIQUE INDEX uq_entries_opening ON entries(kind) WHERE kind = 'opening';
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
CREATE VIEW closed_years AS
SELECT year, id FROM closings c
 WHERE action = 'close' AND id = (SELECT MAX(id) FROM closings WHERE year = c.year);
CREATE INDEX idx_lines_match ON entry_lines(account_id, side, amount);
CREATE INDEX idx_lines_amount ON entry_lines(amount, side);
CREATE INDEX idx_drafts_set ON drafts(change_set_id);
CREATE UNIQUE INDEX uq_drafts_item ON drafts(source_item_id) WHERE action = 'create' AND status <> 'rejected';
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
CREATE TRIGGER draft_lines_insert BEFORE INSERT ON draft_lines
WHEN (SELECT status FROM drafts WHERE id = NEW.draft_id) <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER draft_lines_update BEFORE UPDATE ON draft_lines
WHEN EXISTS (SELECT 1 FROM drafts WHERE id IN (OLD.draft_id, NEW.draft_id) AND status <> 'pending')
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER draft_lines_delete BEFORE DELETE ON draft_lines
WHEN (SELECT status FROM drafts WHERE id = OLD.draft_id) <> 'pending'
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
CREATE TRIGGER drafts_frozen BEFORE UPDATE ON drafts WHEN OLD.status <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
COMMIT;
PRAGMA user_version=23;
