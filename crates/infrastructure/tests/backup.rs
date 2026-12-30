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
    l.restore_backup(&backup.path).unwrap();
    assert_eq!(summaries(&l), ["前"]);
    // 戻したあとも、続きを入れて、開き直せる
    put(&mut l, "続き");
    drop(l);
    let mut l = dir.ledger();
    assert_eq!(summaries(&l), ["前", "続き"]);
    // 戻す前の帳簿にも戻せる
    let before = l.backups().unwrap();
    // 本人が押したものではないので、自動にする
    assert_eq!(before.iter().map(|b| b.auto).collect::<Vec<_>>(), [true, false]);
    l.restore_backup(&before[0].path).unwrap();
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
        assert_eq!(l.restore_backup(&backup.path), Err(Error::BadBackup), "{i}");
        assert_eq!(l.glance(&backup.path), Err(Error::BadBackup), "{i}");
    }
    backup.path = dir.path().join("ない.db");
    assert_eq!(l.restore_backup(&backup.path), Err(Error::BadBackup));
    assert!(!backup.path.exists());
    // 使えないファイルを選んでも、バックアップは増えない
    assert_eq!(l.backups().unwrap().len(), 1);
    assert_eq!(summaries(&l), ["前"]);
}

#[test]
fn saves_by_itself_only_after_a_change() {
    let dir = Folder::new("auto");
    let mut l = dir.ledger();
    assert!(!l.auto_backup().unwrap());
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
    assert!(l.auto_backup().unwrap());
    assert!(!l.auto_backup().unwrap());
    put(&mut l, "y");
    assert!(l.auto_backup().unwrap()); // 同じ日なら増えない
    let backups = l.backups().unwrap();
    assert_eq!(backups.iter().filter(|b| b.auto).count(), 30);
    assert!(backups[0].auto && backups[0].made_at.as_str() > "2026");
    // 自分で取ったものと、ほかのファイルは消さない
    assert_eq!(backups.last().unwrap().made_at, "2020-01-01 00:00:00");
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 30 + 3);
}

#[test]
fn names_line_up_from_old_to_new() {
    let dir = Folder::new("order");
    let mut l = dir.ledger();
    put(&mut l, "x");
    // 同じ分に続けて取っても、時刻が重ならない
    l.save_backup().unwrap();
    l.auto_backup().unwrap();
    l.save_backup().unwrap();
    let backups = l.backups().unwrap();
    assert_eq!(backups.iter().map(|b| b.auto).collect::<Vec<_>>(), [false, true, false]);
    let names: Vec<_> = backups.iter().map(|b| b.path.file_name().unwrap().to_str().unwrap()).collect();
    assert!(names.is_sorted_by(|a, b| a > b), "{names:?}");
    let (at, name) = (&backups[2].made_at, names[2]);
    assert_eq!(name, format!("まるなげ会計 {}時{}分 手動.db", &at[..13], &at[14..]));
}

#[test]
fn reads_names_given_by_older_versions() {
    let dir = Folder::new("names");
    let mut l = dir.ledger();
    put(&mut l, "x");
    l.save_backup().unwrap();
    let made = l.backups().unwrap().remove(0);
    let at = |name: String| {
        let path = made.path.with_file_name(name);
        fs::write(&path, "").unwrap();
        l.backup_at(&path).map(|b| (b.made_at, b.auto))
    };
    assert_eq!(at("marunage-20200101-030405-auto.db".into()), Some(("2020-01-01 03:04:05".into(), true)));
    // 時刻のないものは、書かれた時刻を出す。書かれた日が名前と違えば出さない
    let today = made.made_at[..10].replace('-', "");
    assert_eq!(at(format!("marunage-{today}-auto.db")).unwrap().0.len(), 19);
    assert_eq!(at("marunage-20200101-auto.db".into()), Some(("2020-01-01".into(), true)));
    assert_eq!(at("まるなげ会計 2020-01-01 03時04分05秒 手動.db".into()), Some(("2020-01-01 03:04:05".into(), false)));
    for other in ["まるなげ会計 2020-01-01 自動.db", "まるなげ会計 2020-1-1 03時04分 自動.db", "まるなげ会計.db"]
    {
        assert_eq!(at(other.into()), None, "{other}");
    }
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
    l.restore_backup(&backup.path).unwrap();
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
        assert!(l.restore_backup(&path).is_err());
    }
}

#[test]
fn picks_up_what_was_not_saved_last_time() {
    let dir = Folder::new("again");
    let mut l = dir.ledger();
    put(&mut l, "x");
    assert!(l.auto_backup().unwrap());
    drop(l);
    // 開き直しただけなら、何もしない
    let mut l = dir.ledger();
    assert!(!l.auto_backup().unwrap());
    put(&mut l, "y");
    drop(l); // 保存せずに終わった
    let l = dir.ledger();
    assert!(l.auto_backup().unwrap());
    // ファイルを消されたら、変わっていなくても取り直す
    let made = l.backups().unwrap();
    assert_eq!(made.len(), 1);
    fs::remove_file(&made[0].path).unwrap();
    assert!(l.auto_backup().unwrap());
    assert_eq!(l.backups().unwrap().len(), 1);
}

#[test]
fn leaves_the_backup_of_another_ledger_alone() {
    let (old, new) = (Folder::new("old-pc"), Folder::new("new-pc"));
    let (mut a, mut b) = (old.ledger(), new.ledger());
    let shared = a.backup_folder().unwrap();
    put(&mut a, "古いPC");
    a.auto_backup().unwrap();
    let kept = fs::read(&a.backups().unwrap()[0].path).unwrap();
    b.set_backup_folder(&shared).unwrap();
    for summary in ["新しいPC", "続き"] {
        put(&mut b, summary);
        assert!(b.auto_backup().unwrap());
    }
    let made = b.backups().unwrap();
    assert_eq!((made.len(), made.iter().filter(|m| fs::read(&m.path).unwrap() == kept).count()), (2, 1));
}

#[test]
fn shows_what_is_inside_before_restoring() {
    let dir = Folder::new("glance");
    let mut l = dir.ledger();
    put(&mut l, "前");
    l.save_backup().unwrap();
    let file = l.backups().unwrap().remove(0).path;
    let moved = dir.path().join("友達から.db");
    fs::copy(&file, &moved).unwrap();
    put(&mut l, "後");
    let (now, then) = l.glance(&moved).unwrap();
    assert_eq!((now.entries, then.entries), (2, 1));
    assert_eq!(then.years, Some((2027, 2027)));
    assert_eq!(then.last, Some(("2027-01-05".into(), "前".into())));
    assert!(l.backup_at(&file).is_some() && l.backup_at(&moved).is_none());
    let empty = new_ledger().glance(&moved).unwrap().0;
    assert_eq!(empty, application::Glance::default());
}
