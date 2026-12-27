//! 画面と同じ入り口だけを使って、帳簿の動きを確かめる
use application::{Action, EntryInput, Error, Ledger, LineInput, Side};
use infrastructure::SqliteLedger;
use std::path::Path;

fn in_memory() -> Ledger {
    Ledger::new(Box::new(SqliteLedger::in_memory().unwrap()))
}

fn open(path: &Path) -> Ledger {
    Ledger::new(Box::new(SqliteLedger::open(path).unwrap()))
}

fn input(l: &Ledger, date: &str, debit: &str, credit: &str) -> EntryInput {
    let id = |name| l.accounts().unwrap().into_iter().find(|a| a.name == name).unwrap().id;
    EntryInput {
        date: date.into(),
        summary: "電気代 6月分".into(),
        partner: "".into(),
        lines: vec![
            LineInput { side: Side::Debit, account_id: id("水道光熱費"), amount: debit.into() },
            LineInput { side: Side::Credit, account_id: id("普通預金"), amount: credit.into() },
        ],
    }
}

#[test]
fn register_revise_remove() {
    let mut l = in_memory();
    let no = l.register(2027, &input(&l, "6/13", "5,000", "5000")).unwrap();
    let e = &l.entries(2027).unwrap()[0];
    assert_eq!((e.accounts_label().as_str(), e.total(), e.rev), ("水道光熱費 / 普通預金", 5000, 1));
    assert!(l.entries(2026).unwrap().is_empty());

    l.revise(no, 1, 2027, &input(&l, "6/13", "5200", "5200"), "金額の間違い").unwrap();
    assert_eq!(l.entries(2027).unwrap()[0].total(), 5200);
    // 1版を見ていた人の変更は止める
    assert!(matches!(l.remove(no, 1, ""), Err(Error::Conflict)));

    l.remove(no, 2, "二重だった").unwrap();
    assert!(l.entries(2027).unwrap().is_empty());
    let h = l.history(no).unwrap();
    assert_eq!(h.iter().map(|v| v.action).collect::<Vec<_>>(), [Action::Create, Action::Update, Action::Delete]);
    assert_eq!((h[0].total(), h[1].total()), (5000, 5200));
}

#[test]
fn failed_input_leaves_nothing() {
    let mut l = in_memory();
    assert!(matches!(l.register(2027, &input(&l, "6/13", "5000", "4000")), Err(Error::Invalid(_))));
    let mut bad = input(&l, "6/13", "5000", "5000");
    bad.lines[1].account_id = 9999;
    assert!(l.register(2027, &bad).is_err());
    assert!(matches!(l.remove(1, 1, ""), Err(Error::NotFound)));
    assert_eq!(l.register(2027, &input(&l, "6/13", "1", "1")).unwrap(), 1);
}

#[test]
fn reopens_saved_file_and_two_windows_conflict() {
    let dir = std::env::temp_dir().join(format!("marunage-test-{}", std::process::id()));
    let path = dir.join("ledger.db");
    let (mut a, mut b) = (open(&path), open(&path));
    let no = a.register(2027, &input(&a, "0613", "5000", "5000")).unwrap();
    assert_eq!(b.entries(2027).unwrap().len(), 1);
    b.revise(no, 1, 2027, &input(&b, "6/14", "5100", "5100"), "").unwrap();
    assert!(matches!(a.revise(no, 1, 2027, &input(&a, "6/15", "1", "1"), ""), Err(Error::Conflict)));
    drop((a, b));
    assert_eq!(open(&path).entries(2027).unwrap()[0].date, "2027-06-14");
    std::fs::remove_dir_all(dir).unwrap();
}
