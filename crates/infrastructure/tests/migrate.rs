//! 前の版の帳簿を開く
use application::{Account, Kind, Ledger, Place, Standard};
use common::Folder;
use rusqlite::Connection;
use std::path::Path;

mod common;

/// 版24の帳簿。はじめからある科目の名前を変えられたので、変えたものも入れておく
fn old_ledger(path: &Path) {
    let db = Connection::open(path).unwrap();
    db.execute_batch(include_str!("files/v24.sql")).unwrap();
    db.execute_batch(
        "UPDATE accounts SET name='電話代', reading='', is_active=0 WHERE name='通信費';
         INSERT INTO accounts (name, kind, statement_line_id, sort_order, is_own) VALUES
           ('通信費', 'expense', 6, 5241, 1), ('みどり銀行', 'asset', 32, 1191, 1);
         BEGIN;
         INSERT INTO entries (no) VALUES (1);
         INSERT INTO entry_lines
           SELECT 1, 1, 1, 'debit', id, name, 300 FROM accounts WHERE name='電話代';
         INSERT INTO entry_lines
           SELECT 1, 1, 2, 'credit', id, name, 300 FROM accounts WHERE name='みどり銀行';
         INSERT INTO entry_revisions (entry_no, rev, action, date, summary, origin, recorded_by)
           VALUES (1, 1, 'create', '2027-01-05', '電話', 'human', 'me');
         INSERT INTO business_ratios SELECT 2027, id, 4000 FROM accounts WHERE name='電話代';
         COMMIT;
         PRAGMA user_version = 24;",
    )
    .unwrap();
}

fn accounts(path: &Path, sql: &str) -> Vec<(i64, i64)> {
    let db = Connection::open(path).unwrap();
    let mut rows = db.prepare(sql).unwrap();
    rows.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect()
}

/// 表と索引の形。空白の違いは見ない
fn shape(path: &Path) -> Vec<(String, String)> {
    let db = Connection::open(path).unwrap();
    let mut rows = db.prepare("SELECT name, sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY name").unwrap();
    let tidy = |sql: String| {
        sql.lines()
            .map(|l| l.split(" --").next().unwrap())
            .collect::<Vec<_>>()
            .join(" ")
            .replace('"', "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    rows.query_map([], |r| Ok((r.get(0)?, tidy(r.get(1)?)))).unwrap().map(Result::unwrap).collect()
}

#[test]
fn version_24_becomes_the_present_form() {
    let (dir, fresh) = (Folder::new("v24"), Folder::new("v24-fresh"));
    let (path, new) = (dir.path().join("ledger.db"), fresh.path().join("ledger.db"));
    old_ledger(&path);
    let order = "SELECT id, sort_order FROM accounts ORDER BY id";
    let before = accounts(&path, order);
    let l = dir.ledger();
    drop(fresh.ledger());
    // 直す前の帳簿は、バックアップに残る
    let kept = l.backups().unwrap();
    assert!(kept.len() == 1 && kept[0].auto);
    let version = Connection::open(&kept[0].path).unwrap().pragma_query_value(None, "user_version", |r| r.get(0));
    assert_eq!(version, Ok(24));
    assert!(!dir.path().join("ledger.v24.db").exists());
    assert_eq!(shape(&path), shape(&new));
    // 番号と並びは変わらない
    assert_eq!(accounts(&path, order), before);

    let all = l.all_accounts().unwrap();
    for s in Standard::ALL {
        let a = all.iter().find(|a| a.is(*s)).unwrap();
        assert_eq!(
            (a.name.as_str(), a.reading.as_str(), a.kind, a.place),
            (s.name(), s.reading(), s.kind(), s.place())
        );
    }
    let own: Vec<_> = all.iter().filter(|a| a.is_own()).map(|a| (a.name.as_str(), a.kind, a.place)).collect();
    let expected = [("みどり銀行", Kind::Asset, Place::OtherDeposit), ("通信費(追加)", Kind::Expense, Place::OwnCost)];
    assert_eq!(own, expected);
    keeps_entries(&l, &all);
}

fn keeps_entries(l: &Ledger, all: &[Account]) {
    let phone = all.iter().find(|a| a.is(Standard::Communication)).unwrap();
    assert!(!phone.shown);
    let lines = l.entries(2027).unwrap().remove(0).lines;
    assert_eq!((lines[0].account_id, lines[0].amount), (Some(phone.id), 300));
    assert_eq!(l.ratios(2027).unwrap()[0].0, phone.id);
    assert_eq!(l.books(2027).unwrap().profit, -120);
}

/// 仕訳が先に変わった下書きは、前の版では残っていた
#[test]
fn stale_drafts_are_rejected_on_opening() {
    let dir = Folder::new("stale");
    let path = dir.path().join("ledger.db");
    old_ledger(&path);
    let sql = "BEGIN;
        INSERT INTO entry_lines SELECT 1, 2, line_no, side, account_id, account_name, 400 FROM entry_lines;
        INSERT INTO entry_revisions (entry_no, rev, action, date, summary, origin, recorded_by)
          VALUES (1, 2, 'update', '2027-01-05', '電話', 'human', 'me');
        INSERT INTO change_sets (id, title, year, created_by) VALUES (1, '見本', 2027, 'AI');
        INSERT INTO drafts (change_set_id, action, entry_no, base_rev, reason) VALUES
          (1, 'delete', 1, 1, '古い'), (1, 'delete', 1, 2, '新しい');
        COMMIT;";
    Connection::open(&path).unwrap().execute_batch(sql).unwrap();
    let drafts = dir.ledger().pending().unwrap().remove(0).drafts;
    assert_eq!(drafts.iter().map(|d| d.draft.reason.as_str()).collect::<Vec<_>>(), ["新しい"]);
}

/// 前の版は、別の支払いと答えた相手を覚えていなかった。そのとき近くにあった、同じ金額の仕訳とする
#[test]
fn settled_drafts_remember_which_entries() {
    let dir = Folder::new("settled");
    let path = dir.path().join("ledger.db");
    old_ledger(&path);
    let sql = "INSERT INTO change_sets (id, title, year, created_by) VALUES (1, '見本', 2027, 'AI');
        INSERT INTO drafts (id, change_set_id, action, date, summary, reason, settled) VALUES
          (1, 1, 'create', '2027-01-06', '電話', '見本', 1), (2, 1, 'create', '2027-01-06', '電話', '見本', 0),
          (3, 1, 'create', '2027-01-09', '電話', '見本', 1);
        INSERT INTO draft_lines
          SELECT d.id, l.line_no, l.side, l.account_id, l.amount FROM drafts d JOIN entry_lines l;";
    Connection::open(&path).unwrap().execute_batch(sql).unwrap();
    let drafts = dir.ledger().pending().unwrap().remove(0).drafts;
    assert_eq!(drafts.iter().map(|d| d.twins.len()).collect::<Vec<_>>(), [0, 1, 0]);
    assert_eq!(accounts(&path, "SELECT draft_id, entry_no FROM distinct_drafts"), [(1, 1)]);
}

/// 仕訳の版と締めの残高は、表を作り直すので、中身が残ることを確かめる
#[test]
fn entries_and_closings_survive() {
    let dir = Folder::new("closed");
    let path = dir.path().join("ledger.db");
    old_ledger(&path);
    let sql = "BEGIN;
        INSERT INTO entry_revisions (entry_no, rev, action, origin, recorded_by, reason) VALUES (1, 2, 'delete', 'human', 'me', '重複');
        INSERT INTO closings (id, year, action) VALUES (1, 2026, 'close'), (2, 2026, 'reopen'), (3, 2026, 'close');
        INSERT INTO closing_balances SELECT 1, id, 100 FROM accounts WHERE name='みどり銀行';
        INSERT INTO closing_balances SELECT 3, id, 200 FROM accounts WHERE name='みどり銀行';
        COMMIT;";
    Connection::open(&path).unwrap().execute_batch(sql).unwrap();
    let rows = || {
        let db = Connection::open(&path).unwrap();
        let read = |sql: &str| db.query_row(sql, [], |r| r.get::<_, String>(0)).unwrap();
        [
            read(
                "SELECT group_concat(concat_ws('/', entry_no, rev, action, date, summary, partner, origin, recorded_by, reason, draft_id, recorded_at)) FROM entry_revisions",
            ),
            read("SELECT group_concat(concat_ws('/', closing_id, account_id, amount)) FROM closing_balances"),
        ]
    };
    let before = rows();
    let mut l = dir.ledger();
    assert_eq!(rows(), before);
    assert_eq!(l.closed_through().unwrap(), Some(2026));
    assert_eq!(l.reopen(2026).unwrap(), [2026]);
}

#[test]
fn a_new_ledger_keeps_the_order_of_version_24() {
    let (old, new) = (Folder::new("order-old"), Folder::new("order-new"));
    let (a, b) = (old.path().join("ledger.db"), new.path().join("ledger.db"));
    Connection::open(&a).unwrap().execute_batch(include_str!("files/v24.sql")).unwrap();
    drop(new.ledger());
    let names = |path: &Path| -> Vec<(String, i64, bool)> {
        let db = Connection::open(path).unwrap();
        let mut rows = db.prepare("SELECT name, sort_order, is_active FROM accounts ORDER BY sort_order").unwrap();
        rows.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(Result::unwrap).collect()
    };
    // 開業費は、版24のあとで最初から出すようにした。前からの帳簿では変えない
    let mut old = names(&a);
    let startup = old.iter_mut().find(|r| r.0 == Standard::StartupCosts.name()).unwrap();
    assert!(!std::mem::replace(&mut startup.2, true));
    assert_eq!(old, names(&b));
}

#[test]
fn a_ledger_opens_even_if_the_given_way_name_is_taken() {
    let dir = Folder::new("taken");
    let path = dir.path().join("ledger.db");
    old_ledger(&path);
    // はじめからある科目どうしで名前を入れ替え、譲ったあとの名前も先に使っておく
    let sql = "UPDATE accounts SET name='仮' WHERE name='現金';
        UPDATE accounts SET name='現金' WHERE name='普通預金';
        UPDATE accounts SET name='普通預金' WHERE name='仮';
        INSERT INTO accounts (name, kind, statement_line_id, sort_order, is_own) VALUES
          ('通信費(追加)', 'expense', 6, 5242, 1);";
    Connection::open(&path).unwrap().execute_batch(sql).unwrap();
    let all = dir.ledger().all_accounts().unwrap();
    assert!(Standard::ALL.iter().all(|s| all.iter().any(|a| a.is(*s) && a.name == s.name())));
    assert_eq!(all.iter().filter(|a| a.is_own() && a.name.starts_with("通信費(追加")).count(), 2);
}

#[test]
fn the_old_ledger_stays_beside_when_the_folder_is_gone() {
    let dir = Folder::new("beside");
    old_ledger(&dir.path().join("ledger.db"));
    // フォルダを作れないようにする
    std::fs::write(dir.path().join("backup"), "").unwrap();
    dir.ledger();
    assert!(dir.path().join("ledger.v24.db").exists());
}
