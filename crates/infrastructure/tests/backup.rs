//! バックアップを取り、戻す
use application::{EntryInput, Error, Ledger, LineInput, Side};
use common::{Folder, new_ledger};
use infrastructure::SqliteLedger;
use rusqlite::Connection;
use std::fs;

mod common;

fn put(l: &mut Ledger, summary: &str) {
    let accounts = l.accounts().unwrap();
    let line = |side, name| {
        let account_id = accounts.iter().find(|a| a.name == name).unwrap().id;
        LineInput { side, account_id: Some(account_id), amount: "100".into() }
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
fn newest_comes_first_even_on_the_same_day() {
    let dir = Folder::new("order");
    let mut l = dir.ledger();
    put(&mut l, "x");
    l.auto_backup().unwrap();
    let auto = l.backups().unwrap().remove(0);
    let day = auto.made_at[..10].replace('-', "");
    for time in ["000000", "235959"] {
        fs::write(auto.path.with_file_name(format!("marunage-{day}-{time}.db")), "").unwrap();
    }
    // 書かれた日が名前と違えば、時刻は出さない
    fs::write(auto.path.with_file_name("marunage-20200101-auto.db"), "").unwrap();
    let backups = l.backups().unwrap();
    assert_eq!(backups.iter().map(|b| b.auto).collect::<Vec<_>>(), [false, true, false, true]);
    assert_eq!((auto.made_at.len(), backups[3].made_at.as_str()), (19, "2020-01-01"));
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

#[test]
fn refuses_versions_it_does_not_know() {
    for other in [1, 23, 999] {
        let dir = Folder::new(&format!("unknown{other}"));
        let path = dir.path().join("ledger.db");
        drop(dir.ledger());
        Connection::open(&path).unwrap().pragma_update(None, "user_version", other).unwrap();
        assert!(SqliteLedger::open(&path).is_err());
        let left: i64 =
            Connection::open(&path).unwrap().pragma_query_value(None, "user_version", |r| r.get(0)).unwrap();
        assert_eq!(left, other);
        assert!(!dir.path().join(format!("ledger.v{other}.db")).exists());
        let mut l = new_ledger();
        assert!(l.restore_backup(&application::Backup { made_at: String::new(), auto: false, path }).is_err());
    }
}
