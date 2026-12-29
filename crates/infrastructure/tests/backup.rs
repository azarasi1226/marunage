//! バックアップを取り、戻す
use application::{EntryInput, Error, Ledger, LineInput, Side};
use infrastructure::SqliteLedger;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// 終わったら消す、このテストだけのフォルダ
struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("marunage-{name}-{}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn open(folder: &Path) -> Ledger {
    Ledger::new(Box::new(SqliteLedger::open(&folder.join("ledger.db")).unwrap()))
}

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
    let mut l = open(&dir.0);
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
    let mut l = open(&dir.0);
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
    let mut l = open(&dir.0);
    put(&mut l, "前");
    l.save_backup().unwrap();
    let mut backup = l.backups().unwrap().remove(0);
    let good = fs::read(&backup.path).unwrap();
    let mut broken = good.clone();
    let middle = broken.len() / 2;
    broken[middle..middle + 4096].fill(0xff);
    for (i, bytes) in [vec![], b"hello".to_vec(), good[..good.len() / 2].to_vec(), broken].into_iter().enumerate() {
        backup.path = dir.0.join(format!("bad{i}.db"));
        fs::write(&backup.path, bytes).unwrap();
        assert_eq!(l.restore_backup(&backup), Err(Error::BadBackup), "{i}");
    }
    backup.path = dir.0.join("ない.db");
    assert_eq!(l.restore_backup(&backup), Err(Error::BadBackup));
    assert!(!backup.path.exists());
    assert_eq!(summaries(&l), ["前"]);
}

#[test]
fn saves_by_itself_only_after_a_change() {
    let dir = Folder::new("auto");
    let mut l = open(&dir.0);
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
    let mut l = open(&dir.0);
    put(&mut l, "x");
    let first = l.backup_folder().unwrap();
    assert_eq!(first, dir.0.join("backup"));
    l.save_backup().unwrap();
    let backup = l.backups().unwrap().remove(0);
    let other = dir.0.join("ほか's 場所");
    l.set_backup_folder(&other).unwrap();
    assert!(l.backups().unwrap().is_empty());
    l.restore_backup(&backup).unwrap();
    assert_eq!(l.backup_folder().unwrap(), other);
    assert_eq!(l.backups().unwrap().len(), 1);
    l.set_backup_folder(&first).unwrap();
    assert_eq!(l.backup_folder().unwrap(), first);
}

#[test]
fn keeps_the_file_as_it_was_before_updating_it() {
    let dir = Folder::new("update");
    let version = |name: &str| -> i64 {
        let db = rusqlite::Connection::open(dir.0.join(name)).unwrap();
        db.pragma_query_value(None, "user_version", |r| r.get(0)).unwrap()
    };
    // 最初の版の帳簿
    let db = rusqlite::Connection::open(dir.0.join("ledger.db")).unwrap();
    db.execute_batch(include_str!("../migrations/0001_init.sql")).unwrap();
    db.pragma_update(None, "user_version", 1).unwrap();
    drop(db);
    drop(open(&dir.0));
    assert_eq!(version("ledger.v1.db"), 1);
    assert!(version("ledger.db") > 1);
    // 古い版のバックアップも戻せる
    let mut l = open(&dir.0);
    let path = dir.0.join("ledger.v1.db");
    l.restore_backup(&application::Backup { made_at: String::new(), auto: false, path }).unwrap();
    put(&mut l, "x");
    assert_eq!(version("ledger.v1.db"), 1);
}

#[test]
fn drafts_and_books_survive_the_rebuilding() {
    let dir = Folder::new("rebuild");
    let path = dir.0.join("ledger.db");
    let db = rusqlite::Connection::open(&path).unwrap();
    let mut files: Vec<_> = std::fs::read_dir("migrations").unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    files.iter().take(16).for_each(|f| db.execute_batch(&std::fs::read_to_string(f).unwrap()).unwrap());
    db.execute_batch(
        "PRAGMA user_version=16; PRAGMA foreign_keys=ON;
         INSERT INTO change_sets (id, title, created_by) VALUES (1,'6月分','AI');
         INSERT INTO drafts (id, change_set_id, action, date, summary, reason, settled) VALUES
           (1,1,'create','2027-06-13','電気代','',0), (2,1,'create','2027-06-14','ガス代','',1), (3,1,'create','2027-06-15','水道代','',0);
         INSERT INTO draft_lines SELECT d.id, 1, 'debit', (SELECT id FROM accounts WHERE name='水道光熱費'), 500 FROM drafts d;
         INSERT INTO draft_lines SELECT d.id, 2, 'credit', (SELECT id FROM accounts WHERE name='普通預金'), 500 FROM drafts d;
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
    let all = |db: &rusqlite::Connection, sql: &str| -> Vec<String> {
        db.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().map(|r| r.unwrap()).collect()
    };
    let drafts = "SELECT concat_ws('|', id, date, summary, status, decided_at, settled) FROM drafts ORDER BY id";
    let lines = "SELECT concat_ws('|', draft_id, line_no, side, account_id, amount) FROM draft_lines ORDER BY 1";
    let before = (all(&db, drafts), all(&db, lines));
    drop(db);

    let mut l = open(&dir.0);
    let waiting = l.pending().unwrap().remove(0).drafts;
    assert_eq!(waiting.len(), 1);
    assert_eq!(l.entries(2027).unwrap().len(), 1);
    // 残っている下書きも、これまでどおり承認できる
    l.approve(&[&waiting[0].draft]).unwrap();
    assert_eq!(l.entries(2027).unwrap().len(), 2);
    let db = rusqlite::Connection::open(&path).unwrap();
    assert_eq!(all(&db, lines), before.1);
    assert_eq!(all(&db, drafts)[0], before.0[0]);
    assert_eq!(all(&db, drafts)[2], before.0[2]);
    assert!(db.execute("DELETE FROM drafts WHERE id=1", []).is_err());
    assert!(all(&db, "SELECT name FROM sqlite_schema WHERE name LIKE '%recurring%' OR name LIKE 'saved%'").is_empty());
}

#[test]
fn things_no_longer_watched_become_hidden() {
    let dir = Folder::new("hidden");
    let db = rusqlite::Connection::open(dir.0.join("ledger.db")).unwrap();
    let mut files: Vec<_> = std::fs::read_dir("migrations").unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    files.iter().take(18).for_each(|f| db.execute_batch(&std::fs::read_to_string(f).unwrap()).unwrap());
    db.execute_batch(
        "PRAGMA user_version=18; PRAGMA foreign_keys=ON;
         INSERT INTO watches (id, name, accounts, stopped) VALUES (1,'電気代','23/10','2027-03'), (2,'ガス代','23/10',NULL);
         INSERT INTO watch_skips (watch_id, month) VALUES (2,'2027-05');",
    )
    .unwrap();
    drop(db);
    drop(open(&dir.0));
    let db = rusqlite::Connection::open(dir.0.join("ledger.db")).unwrap();
    let read = |sql: &str| -> String { db.query_row(sql, [], |r| r.get(0)).unwrap() };
    assert_eq!(read("SELECT group_concat(name || hidden) FROM (SELECT * FROM watches ORDER BY id)"), "電気代1,ガス代0");
    assert_eq!(read("SELECT watch_id || month FROM watch_skips"), "22027-05");
}
