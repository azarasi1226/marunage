//! 表記ゆれと二重登録。見つける決まりそのものはdomainで確かめ、ここでは帳簿とのつながりを確かめる
use application::{EntryInput, Error, Ledger, LineInput, Side};
use infrastructure::SqliteLedger;

fn new() -> Ledger {
    Ledger::new(Box::new(SqliteLedger::in_memory().unwrap()))
}

fn put(l: &mut Ledger, year: u16, date: &str, summary: &str, amount: &str) -> i64 {
    let accounts = l.all_accounts().unwrap();
    let line = |(side, name)| LineInput {
        side,
        account_id: accounts.iter().find(|a| a.name == name).unwrap().id,
        amount: amount.into(),
    };
    let lines = [(Side::Debit, "通信費"), (Side::Credit, "未払金")].map(line).into();
    l.register(year, &EntryInput { date: date.into(), summary: summary.into(), partner: "みほん社".into(), lines })
        .unwrap()
}

fn summary(l: &Ledger, no: i64) -> (String, String) {
    let e = l.entries(2027).unwrap().into_iter().find(|e| e.no == no).unwrap();
    (e.summary, e.partner)
}

#[test]
fn spellings_are_aligned_and_put_back() {
    let mut l = new();
    put(&mut l, 2026, "11/5", "ChatGPT 11月分", "3000");
    put(&mut l, 2026, "12/5", "ChatGPT 12月分", "3000");
    let no = put(&mut l, 2027, "1/5", "ChatGTP 1月分", "3000");
    let found = l.mistakes(2027).unwrap();
    assert!(found.doubles.is_empty() && l.mistakes(2026).unwrap().typos.is_empty());
    let view = &found.typos[0];
    assert_eq!((view.parts.join("|"), view.typo.entries.len(), view.typo.often), ("ChatG|TP|PT|".into(), 1, 2));

    l.align_typo(&view.typo).unwrap();
    assert_eq!(summary(&l, no), ("ChatGPT 1月分".into(), "みほん社".into()));
    assert!(l.mistakes(2027).unwrap().typos.is_empty());
    assert_eq!(l.align_typo(&view.typo), Err(Error::Conflict));
    l.undo_align(&view.typo).unwrap();
    assert_eq!(summary(&l, no).0, "ChatGTP 1月分");
    assert_eq!(l.undo_align(&view.typo), Err(Error::Conflict));

    let again = l.mistakes(2027).unwrap().typos.remove(0).typo;
    l.keep_typo(&again, true).unwrap();
    let mut found = l.mistakes(2027).unwrap();
    assert!(found.typos.is_empty());
    // 除外済みから戻す
    let kept = found.kept_typos.remove(0);
    assert_eq!((kept.name.as_str(), kept.right.as_str()), ("ChatGPT", "ChatGTP"));
    l.keep_typo(&kept, false).unwrap();
    assert_eq!(l.mistakes(2027).unwrap().typos.len(), 1);
    l.close(2026).unwrap();
    l.close(2027).unwrap();
    assert!(l.mistakes(2027).unwrap().typos.is_empty());
}

#[test]
fn doubles_are_removed_or_kept() {
    let mut l = new();
    let first = put(&mut l, 2027, "5/14", "東京ガス", "4902");
    let second = put(&mut l, 2027, "5/14", "ガス代", "4902");
    put(&mut l, 2027, "5/15", "ガス代", "4902");
    let found = l.mistakes(2027).unwrap().doubles.remove(0);
    let entries: Vec<_> = found.double.entries.iter().map(|b| (b.no, b.rev)).collect();
    assert_eq!((found.accounts.as_str(), entries), ("通信費 / 未払金", vec![(first, 1), (second, 1)]));

    l.remove(second, 1, "").unwrap();
    assert!(l.mistakes(2027).unwrap().doubles.is_empty());
    l.restore(second).unwrap();
    assert_eq!(l.mistakes(2027).unwrap().doubles.len(), 1);
    l.keep_double(&found.double, true).unwrap();
    let mut view = l.mistakes(2027).unwrap();
    assert!(view.doubles.is_empty());
    // 除外済みから戻す
    let kept = view.kept_doubles.remove(0);
    assert_eq!(kept.entries.iter().map(|b| b.no).collect::<Vec<_>>(), [first, second]);
    assert!(l.mistakes(2026).unwrap().kept_doubles.is_empty());
    l.keep_double(&kept, false).unwrap();
    assert_eq!(l.mistakes(2027).unwrap().doubles.len(), 1);
}
