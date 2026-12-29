//! バックアップを取り、戻す
use application::{EntryInput, Error, Ledger, LineInput, Side};
use common::{Folder, new_ledger};
use infrastructure::SqliteLedger;
use rusqlite::Connection;
use std::{fs, path::Path};

mod common;

fn put(l: &mut Ledger, summary: &str) {
    let accounts = l.accounts().unwrap();
    let line = |side, name| {
        let account_id = accounts.iter().find(|a| a.name == name).unwrap().id;
        LineInput { side, account_id, amount: "100".into() }
    };
    let lines = vec![line(Side::Debit, "消耗品費"), line(Side::Credit, "現金")];
    let input = EntryInput { date: "1/5".into(), summary: summary.into(), partner: "".into(), lines };
    l.register(2027, &input).unwrap();
}

fn summaries(l: &Ledger) -> Vec<String> {
    l.entries(2027).unwrap().into_iter().map(|e| e.summary).collect()
}

#[test]
fn restores_the_whole_ledger_and_keeps_the_present_one() {
    let dir = Folder::new("restore");
    let mut l = dir.ledger();
    assert!(l.backups().unwrap().is_empty());
    put(&mut l, "前");
    // 同じ秒の中で2つ取るので、名前を変えておく
    l.save_backup().unwrap();
    let made = l.backups().unwrap().remove(0);
    let old = made.path.with_file_name("marunage-20260102-030405.db");
    fs::rename(&made.path, &old).unwrap();
    put(&mut l, "後");

    let backup = l.backups().unwrap().remove(0);
    assert_eq!((backup.made_at.as_str(), backup.auto), ("2026-01-02 03:04:05", false));
    l.restore_backup(&backup).unwrap();
    assert_eq!(summaries(&l), ["前"]);
    // 戻したあとも、続きを入れて、開き直せる
    put(&mut l, "続き");
    drop(l);
    let mut l = dir.ledger();
    assert_eq!(summaries(&l), ["前", "続き"]);
    // 戻す前の帳簿にも戻せる
    let before = l.backups().unwrap();
    assert_eq!(before.len(), 2);
    l.restore_backup(&before[0]).unwrap();
    assert_eq!(summaries(&l), ["前", "後"]);
}

#[test]
fn refuses_files_that_are_not_ours() {
    let dir = Folder::new("refuse");
    let mut l = dir.ledger();
    put(&mut l, "前");
    l.save_backup().unwrap();
    let mut backup = l.backups().unwrap().remove(0);
    let good = fs::read(&backup.path).unwrap();
    let mut broken = good.clone();
    let middle = broken.len() / 2;
    broken[middle..middle + 4096].fill(0xff);
    for (i, bytes) in [vec![], b"hello".to_vec(), good[..good.len() / 2].to_vec(), broken].into_iter().enumerate() {
        backup.path = dir.path().join(format!("bad{i}.db"));
        fs::write(&backup.path, bytes).unwrap();
        assert_eq!(l.restore_backup(&backup), Err(Error::BadBackup), "{i}");
    }
    backup.path = dir.path().join("ない.db");
    assert_eq!(l.restore_backup(&backup), Err(Error::BadBackup));
    assert!(!backup.path.exists());
    assert_eq!(summaries(&l), ["前"]);
}

#[test]
fn saves_by_itself_only_after_a_change() {
    let dir = Folder::new("auto");
    let mut l = dir.ledger();
    l.auto_backup().unwrap();
    assert!(l.backups().unwrap().is_empty());
    put(&mut l, "x");
    let folder = l.backup_folder().unwrap();
    fs::create_dir_all(&folder).unwrap();
    for day in 10..45 {
        fs::write(folder.join(format!("marunage-202001{day}-auto.db")), "").unwrap();
    }
    for other in ["marunage-20200101-000000.db", "marunage-2020-auto.db", "写真.png"] {
        fs::write(folder.join(other), "").unwrap();
    }
    l.auto_backup().unwrap();
    l.auto_backup().unwrap(); // 同じ日なら増えない
    let backups = l.backups().unwrap();
    assert_eq!(backups.iter().filter(|b| b.auto).count(), 30);
    assert!(backups[0].auto && backups[0].made_at.as_str() > "2026");
    // 自分で取ったものと、ほかのファイルは消さない
    assert_eq!(backups.last().unwrap().made_at, "2020-01-01 00:00:00");
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 30 + 3);
}

#[test]
fn folder_stays_after_restoring() {
    let dir = Folder::new("folder");
    let mut l = dir.ledger();
    put(&mut l, "x");
    let first = l.backup_folder().unwrap();
    assert_eq!(first, dir.path().join("backup"));
    l.save_backup().unwrap();
    let backup = l.backups().unwrap().remove(0);
    let other = dir.path().join("ほか's 場所");
    l.set_backup_folder(&other).unwrap();
    assert!(l.backups().unwrap().is_empty());
    l.restore_backup(&backup).unwrap();
    assert_eq!(l.backup_folder().unwrap(), other);
    assert_eq!(l.backups().unwrap().len(), 1);
    l.set_backup_folder(&first).unwrap();
    assert_eq!(l.backup_folder().unwrap(), first);
}

/// 1つの原本にまとめる前の、最後の版の帳簿
fn old_ledger(path: &Path, version: i64) -> Connection {
    let db = Connection::open(path).unwrap();
    db.pragma_update(None, "foreign_keys", false).unwrap();
    db.execute_batch(include_str!("ledger_v23.sql")).unwrap();
    db.pragma_update(None, "user_version", version).unwrap();
    db.pragma_update(None, "foreign_keys", true).unwrap();
    db
}

fn version(path: &Path) -> i64 {
    Connection::open(path).unwrap().pragma_query_value(None, "user_version", |r| r.get(0)).unwrap()
}

fn all(db: &Connection, sql: &str) -> Vec<String> {
    db.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().map(|r| r.unwrap()).collect()
}

#[test]
fn keeps_the_file_as_it_was_before_updating_it() {
    let dir = Folder::new("update");
    let (path, kept) = (dir.path().join("ledger.db"), dir.path().join("ledger.v23.db"));
    drop(old_ledger(&path, 23));
    let mut l = dir.ledger();
    assert_eq!(version(&kept), 23);
    assert!(version(&path) > 23);
    // 古い版のバックアップも戻せる
    l.restore_backup(&application::Backup { made_at: String::new(), auto: false, path: kept.clone() }).unwrap();
    put(&mut l, "x");
    assert_eq!(version(&kept), 23);
}

#[test]
fn refuses_versions_it_does_not_know() {
    for other in [1, 22, 999] {
        let dir = Folder::new(&format!("unknown{other}"));
        let path = dir.path().join("ledger.db");
        drop(old_ledger(&path, other));
        assert!(SqliteLedger::open(&path).is_err());
        assert_eq!(version(&path), other);
        assert!(!dir.path().join(format!("ledger.v{other}.db")).exists());
        let mut l = new_ledger();
        assert!(l.restore_backup(&application::Backup { made_at: String::new(), auto: false, path }).is_err());
    }
}

/// 直した帳簿も、新しく作った帳簿も、同じ形になる
#[test]
fn updated_and_new_ledgers_have_the_same_shape() {
    let dir = Folder::new("shape");
    let (old, new) = (dir.path().join("old.db"), dir.path().join("new.db"));
    drop(old_ledger(&old, 23));
    let shape = |path: &Path| {
        drop(SqliteLedger::open(path).unwrap());
        let db = Connection::open(path).unwrap();
        let sql = "SELECT name || ' ' || sql FROM sqlite_schema WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY name";
        // 説明と、空白や引用符の違いは比べない
        let plain = |s: String| -> String {
            let code = s.lines().map(|l| l.split("--").next().unwrap_or_default());
            code.collect::<String>().chars().filter(|c| !c.is_whitespace() && *c != '"').collect()
        };
        let accounts = "SELECT concat_ws('|', name, reading, kind, statement_line_id, system_code, sort_order, is_active, is_own) FROM accounts ORDER BY sort_order";
        let lines =
            "SELECT concat_ws('|', id, statement, parent_id, name, sort_order) FROM statement_lines ORDER BY id";
        (all(&db, sql).into_iter().map(plain).collect::<Vec<_>>(), all(&db, accounts), all(&db, lines))
    };
    assert_eq!(shape(&old), shape(&new));
}

#[test]
fn drafts_and_books_survive_the_rebuilding() {
    let dir = Folder::new("rebuild");
    let path = dir.path().join("ledger.db");
    let db = old_ledger(&path, 23);
    db.execute_batch(
        "INSERT INTO sources (id, kind, bill, file_name, path, sha256, account_id, unread, old, doubt, year, sorted_at) VALUES
           (1,'csv',0,'a.csv',NULL,'a',4,1,2,1,2027,'x'), (2,'csv',1,'b.xlsx',NULL,'b',NULL,0,0,0,2027,NULL),
           (3,'receipt',0,'c.jpg','/c.jpg','c',NULL,0,0,0,2026,NULL);
         INSERT INTO source_items (id, source_id, row_no, date, amount, description) VALUES
           (1,1,1,'2027-06-13',-500,'デンキ'), (2,2,1,'2027-06-14',-600,'ガス'), (3,3,1,NULL,NULL,'店');
         INSERT INTO change_sets (id, title, year, created_by) VALUES (1,'6月分',2027,'AI');
         INSERT INTO drafts (id, change_set_id, action, date, summary, reason, settled, source_item_id) VALUES
           (1,1,'create','2027-06-13','電気代','',0,1), (2,1,'create','2027-06-14','ガス代','',1,NULL), (3,1,'create','2027-06-15','水道代','',0,NULL);
         INSERT INTO draft_lines SELECT d.id, 1, 'debit', (SELECT id FROM accounts WHERE name='水道光熱費'), 500 FROM drafts d;
         INSERT INTO draft_lines SELECT d.id, 2, 'credit', (SELECT id FROM accounts WHERE name='普通預金'), 500 FROM drafts d;
         INSERT INTO chats (id, title, year) VALUES (1,'電気代を入れて',2027);
         INSERT INTO chat_messages (chat_id, no, kind, text, change_set_id) VALUES (1,1,'asked','電気代を入れて',NULL), (1,2,'drafted','',1);
         BEGIN;
         INSERT INTO entries (no) VALUES (1);
         INSERT INTO entry_lines SELECT 1, 1, l.line_no, l.side, l.account_id, a.name, l.amount
           FROM draft_lines l JOIN accounts a ON a.id = l.account_id WHERE l.draft_id = 1;
         INSERT INTO entry_revisions (entry_no, rev, action, date, summary, origin, recorded_by, draft_id)
           VALUES (1,1,'create','2027-06-13','電気代','ai','本人',1);
         UPDATE drafts SET status='approved', decided_at='x' WHERE id=1;
         UPDATE drafts SET status='rejected', decided_at='x' WHERE id=3;
         COMMIT;",
    )
    .unwrap();
    // 作り直す表と、それを指している表の、全部の欄
    let queries = [
        "SELECT concat_ws('|', id, file_name, path, sha256, year, account_id, unread, old, doubt, imported_at, sorted_at) FROM sources ORDER BY id",
        "SELECT concat_ws('|', id, source_id, row_no, date, amount, description) FROM source_items ORDER BY id",
        "SELECT concat_ws('|', id, title, year, created_by, created_at) FROM change_sets",
        "SELECT concat_ws('|', id, change_set_id, date, summary, status, decided_at, settled, source_item_id) FROM drafts ORDER BY id",
        "SELECT concat_ws('|', draft_id, line_no, side, account_id, amount) FROM draft_lines ORDER BY 1",
        "SELECT concat_ws('|', id, title, year, created_at) FROM chats",
        "SELECT concat_ws('|', chat_id, no, kind, text, change_set_id) FROM chat_messages ORDER BY no",
        "SELECT concat_ws('|', entry_no, rev, date, summary, draft_id, recorded_at) FROM entry_revisions",
    ];
    let before = queries.map(|q| all(&db, q));
    drop(db);

    let mut l = dir.ledger();
    let db = Connection::open(&path).unwrap();
    assert_eq!(queries.map(|q| all(&db, q)), before);
    assert_eq!(all(&db, "SELECT kind FROM sources ORDER BY id"), ["statement", "bill", "receipt"]);
    assert!(db.execute("DELETE FROM drafts WHERE id=1", []).is_err());
    // 残っている下書きも、これまでどおり承認できる
    let waiting = l.pending().unwrap().remove(0).drafts;
    assert_eq!(waiting.len(), 1);
    assert_eq!(l.entries(2027).unwrap().len(), 1);
    l.approve(&[&waiting[0].draft]).unwrap();
    assert_eq!(l.entries(2027).unwrap().len(), 2);
}
