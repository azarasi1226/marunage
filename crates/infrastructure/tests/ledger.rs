//! 画面と同じ入り口だけを使って、帳簿の動きを確かめる
use application::{AccountId, Action, EntryInput, Error, Filter, Ledger, LineInput, Side};
use common::{Folder, new_ledger, nth, rev};

mod common;

fn input(l: &Ledger, date: &str, debit: &str, credit: &str) -> EntryInput {
    let id = |name| l.accounts().unwrap().into_iter().find(|a| a.name == name).unwrap().id;
    EntryInput {
        date: date.into(),
        summary: "電気代 6月分".into(),
        partner: "".into(),
        lines: vec![
            LineInput { side: Side::Debit, account_id: Some(id("水道光熱費")), amount: debit.into() },
            LineInput { side: Side::Credit, account_id: Some(id("普通預金")), amount: credit.into() },
        ],
    }
}

#[test]
fn register_revise_remove() {
    let mut l = new_ledger();
    let no = l.register(2027, &input(&l, "6/13", "5,000", "5000")).unwrap();
    let e = &l.entries(2027).unwrap()[0];
    assert_eq!((e.accounts_label().as_str(), e.total(), e.rev), ("水道光熱費 / 普通預金", 5000, rev(1)));
    assert!(l.entries(2026).unwrap().is_empty());

    l.revise(no, rev(1), 2027, &input(&l, "6/13", "5200", "5200"), "金額の間違い").unwrap();
    assert_eq!(l.entries(2027).unwrap()[0].total(), 5200);
    // 1版を見ていた人の変更は止める
    assert!(matches!(l.remove(no, rev(1), ""), Err(Error::Conflict)));

    l.remove(no, rev(2), "二重だった").unwrap();
    assert!(l.entries(2027).unwrap().is_empty());
    let h = l.history(no).unwrap();
    assert_eq!(h.iter().map(|v| v.action).collect::<Vec<_>>(), [Action::Create, Action::Update, Action::Delete]);
    assert_eq!((h[0].total(), h[1].total()), (5000, 5200));
}

#[test]
fn failed_input_leaves_nothing() {
    let mut l = new_ledger();
    assert!(matches!(l.register(2027, &input(&l, "6/13", "5000", "4000")), Err(Error::Unbalanced { .. })));
    let mut bad = input(&l, "6/13", "5000", "5000");
    bad.lines[1].account_id = AccountId::new(9999);
    assert!(l.register(2027, &bad).is_err());
    assert!(matches!(l.remove(nth(1), rev(1), ""), Err(Error::NotFound)));
    assert_eq!(l.register(2027, &input(&l, "6/13", "1", "1")).unwrap(), nth(1));
}

#[test]
fn reopens_saved_file_and_two_windows_conflict() {
    let dir = Folder::new("test");
    let (mut a, mut b) = (dir.ledger(), dir.ledger());
    let no = a.register(2027, &input(&a, "0613", "5000", "5000")).unwrap();
    assert_eq!(b.entries(2027).unwrap().len(), 1);
    b.revise(no, rev(1), 2027, &input(&b, "6/14", "5100", "5100"), "").unwrap();
    assert!(matches!(a.revise(no, rev(1), 2027, &input(&a, "6/15", "1", "1"), ""), Err(Error::Conflict)));
    drop((a, b));
    assert_eq!(dir.ledger().entries(2027).unwrap()[0].date, "2027-06-14");
}

/// 打ち間違えた年の仕訳が、一覧から見えないところに入らないようにする
#[test]
fn entries_stay_in_the_open_year() {
    let mut l = new_ledger();
    let no = l.register(2027, &input(&l, "2027-06-13", "5000", "5000")).unwrap();
    for date in ["2072-06-13", "2026/6/13"] {
        let wrong = input(&l, date, "5000", "5000");
        assert_eq!(l.register(2027, &wrong), Err(Error::DateOutside(2027)));
        assert_eq!(l.revise(no, rev(1), 2027, &wrong, ""), Err(Error::DateOutside(2027)));
    }
    assert_eq!(l.entries(2027).unwrap().len(), 1);
}

#[test]
fn deleted_entry_can_be_restored() {
    let mut l = new_ledger();
    let no = l.register(2027, &input(&l, "6/13", "5000", "5000")).unwrap();
    assert!(l.restore(no).is_err());
    l.remove(no, rev(1), "").unwrap();
    l.restore(no).unwrap();
    let e = l.entries(2027).unwrap().remove(0);
    assert_eq!((e.no, e.rev, e.action, e.total()), (no, rev(3), Action::Restore, 5000));
    assert!(matches!(l.restore(no), Err(Error::Conflict)));
    assert!(matches!(l.restore(nth(99)), Err(Error::NotFound)));
}

#[test]
fn searches_entries() {
    let mut l = new_ledger();
    for (date, summary, partner, amount) in [
        ("6/13", "電気代 6月分", "みどり電力", "5200"),
        ("7/3", "ガス代", "あおばガス", "15200"),
        ("12/20", "SUICA", "ｱｵﾊﾞﾃﾞﾝｼ", "3000"),
    ] {
        let i = EntryInput { summary: summary.into(), partner: partner.into(), ..input(&l, date, amount, amount) };
        l.register(2027, &i).unwrap();
    }
    let find = |text: &str, month, account_id| -> Vec<i64> {
        let filter = Filter { text: text.into(), month, account_id };
        l.find_entries(2027, &filter).unwrap().entries.iter().map(|e| e.no.get()).collect()
    };
    for (text, hits) in [
        ("", &[1, 2, 3][..]),
        ("みどり", &[1]),
        ("5,200円", &[1]),
        ("５２００", &[1]),
        ("6/13", &[1]),
        ("2027-07-03", &[2]),
        ("suica", &[3]),
        ("アオバデンシ", &[3]),
        ("ｱｵﾊﾞ ﾃﾞﾝｼ", &[3]),
        ("水道光熱費\u{3000}ガス", &[2]),
        // 「-」も、ただの文字として探す
        ("水道 -ガス", &[]),
        ("ない", &[]),
    ] {
        assert_eq!(find(text, None, None), hits, "{text}");
    }
    assert_eq!(find("", Some(12), None), [3]);
    assert_eq!(find("", Some(1), None), [0; 0]);
    // 選べる月は、今選んでいる月には左右されない
    let months = |text: &str| {
        let filter = Filter { text: text.into(), month: Some(12), account_id: None };
        l.find_entries(2027, &filter).unwrap().months.into_iter().collect::<Vec<_>>()
    };
    assert_eq!((months(""), months("水道")), (vec![6, 7, 12], vec![6, 7, 12]));
    assert_eq!((months("ガス"), months("ない")), (vec![7], vec![]));
    let bank = l.accounts().unwrap().into_iter().find(|a| a.name == "普通預金").unwrap().id;
    assert_eq!(find("ガス", None, Some(bank)), [2]);
    assert_eq!(find("", None, AccountId::new(9999)), [0; 0]);
}

#[test]
fn refuses_missing_or_same_accounts() {
    let mut l = new_ledger();
    let mut i = input(&l, "6/13", "1", "1");
    i.lines[0].account_id = None;
    assert!(matches!(l.register(2027, &i), Err(Error::NoAccount)));
    i.lines[0].account_id = i.lines[1].account_id;
    assert!(l.register(2027, &i).unwrap_err().to_string().contains("同じ科目"));
}

#[test]
fn theme_is_remembered() {
    use application::{Accent, Theme};
    let mut l = new_ledger();
    assert_eq!(l.saved_theme().unwrap(), None);
    for theme in [Theme::Dark, Theme::Light] {
        l.set_theme(theme).unwrap();
        assert_eq!(l.saved_theme().unwrap(), Some(theme));
    }
    assert_eq!(l.saved_accent().unwrap(), Accent::Green);
    for accent in Accent::ALL {
        l.set_accent(accent).unwrap();
        assert_eq!((l.saved_accent().unwrap(), l.saved_theme().unwrap()), (accent, Some(Theme::Light)));
    }
}

#[test]
fn chosen_ai_is_remembered() {
    use application::ChosenAi;
    let mut l = new_ledger();
    // まだ選んでいなければ、見つかったClaudeを使う
    assert_eq!(l.saved_ai().unwrap(), ChosenAi::Claude);
    for ai in [ChosenAi::Off, ChosenAi::Claude] {
        l.set_ai(ai).unwrap();
        assert_eq!(l.saved_ai().unwrap(), ai);
    }
}
