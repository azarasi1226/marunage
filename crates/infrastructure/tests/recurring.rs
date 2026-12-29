//! 抜け漏れ。見つける決まりそのものはdomainで確かめ、ここでは帳簿とのつながりを確かめる
use application::{Date, EntryInput, Ledger, LineInput, MonthState, RecurringView, Side};
use infrastructure::SqliteLedger;

fn new() -> Ledger {
    Ledger::new(Box::new(SqliteLedger::in_memory().unwrap()))
}

fn put(l: &mut Ledger, year: u16, date: &str, summary: &str, legs: &[(Side, &str, &str)]) -> i64 {
    let accounts = l.all_accounts().unwrap();
    let line = |(side, name, amount): &(Side, &str, &str)| LineInput {
        side: *side,
        account_id: accounts.iter().find(|a| a.name == *name).unwrap().id,
        amount: (*amount).into(),
    };
    let lines = legs.iter().map(line).collect();
    l.register(year, &EntryInput { date: date.into(), summary: summary.into(), partner: "みほん不動産".into(), lines })
        .unwrap()
}

fn rent(l: &mut Ledger, year: u16, date: &str) -> i64 {
    let legs = [(Side::Debit, "地代家賃", "80000"), (Side::Credit, "普通預金", "80000")];
    put(l, year, date, &format!("家賃 {}月分", date.split('/').next().unwrap()), &legs)
}

/// `o`=来た `x`=抜け `-`=なくてよい `.`=来ない
fn look(l: &Ledger, year: u16) -> (Vec<RecurringView>, String) {
    let all = l.recurrings(year, Date::new(2027, 8, 1).unwrap()).unwrap();
    let sign = |s| match s {
        MonthState::Came => 'o',
        MonthState::Missing => 'x',
        MonthState::Excused => '-',
        MonthState::Waiting => 'w',
        MonthState::Blank => '.',
    };
    let signs: String = all.items.iter().flat_map(|r| &r.months).map(|m| sign(m.state)).collect();
    assert_eq!(all.missing, signs.as_bytes().chunks(12).filter(|r| r.contains(&b'x')).count());
    (all.items, signs)
}

#[test]
fn fills_and_excuses_missing_months() {
    let mut l = new();
    for date in ["1/27", "2/26", "3/27", "6/27"] {
        rent(&mut l, 2027, date);
    }
    let (items, signs) = look(&l, 2027);
    assert_eq!(signs, "oooxxo......");
    let r = items[0].clone();
    assert_eq!((r.item.name.as_str(), r.accounts.as_str(), r.item.steady), ("家賃", "地代家賃 / 普通預金", true));
    assert_eq!(r.months[3].date.to_string(), "2027-04-27");
    assert_eq!(
        (r.item.summary(r.months[3].month).as_str(), r.item.last.partner.as_str()),
        ("家賃 4月分", "みほん不動産")
    );
    let no = rent(&mut l, 2027, "4/27");
    assert_eq!(look(&l, 2027).1, "ooooxo......");

    l.skip_month(&r.item, r.months[4].month, true).unwrap();
    assert_eq!(look(&l, 2027).1, "oooo-o......");
    l.skip_month(&r.item, r.months[4].month, false).unwrap();
    assert_eq!(look(&l, 2027).1, "ooooxo......");

    // 消した仕訳は、来ていない
    l.remove(no, 1, "").unwrap();
    assert_eq!(look(&l, 2027).1, "oooxxo......");
}

#[test]
fn hidden_things_stay_away_until_put_back() {
    let mut l = new();
    for month in 7..=12 {
        rent(&mut l, 2026, &format!("{month}/27"));
    }
    let (items, signs) = look(&l, 2027);
    assert_eq!(signs, "xxxxxx......");
    let key = items[0].item.key.clone();
    l.skip_month(&items[0].item, items[0].months[1].month, true).unwrap();
    l.hide_item(&key, true).unwrap();
    // どの年にも出ない。名前は、近ごろの仕訳の書き方で出す
    assert_eq!([2025, 2026, 2027].map(|y| look(&l, y).1), ["", "", ""]);
    let hidden = |l: &Ledger, year| {
        let all = l.recurrings(year, Date::new(2027, 8, 1).unwrap()).unwrap().hidden;
        all.into_iter().map(|h| (h.name, h.accounts)).collect::<Vec<_>>()
    };
    assert_eq!(hidden(&l, 2027), [("家賃".into(), "地代家賃 / 普通預金".into())]);
    assert_eq!(hidden(&l, 2035).len(), 1);
    // 戻しても、「この月はなし」は覚えている
    l.hide_item(&key, false).unwrap();
    assert_eq!((look(&l, 2027).1.as_str(), hidden(&l, 2027).len()), ("x-xxxx......", 0));
}

#[test]
fn things_with_missing_months_come_first() {
    let mut l = new();
    for month in 1..=7 {
        let legs = [(Side::Debit, "通信費", "5000"), (Side::Credit, "普通預金", "5000")];
        put(&mut l, 2027, &format!("{month}/5"), "電話", &legs);
        if month != 4 {
            rent(&mut l, 2027, &format!("{month}/27"));
        }
    }
    // 日にちは電話が先でも、抜けのある家賃が上に来る
    let (items, signs) = look(&l, 2027);
    assert_eq!(items.iter().map(|r| r.item.name.as_str()).collect::<Vec<_>>(), ["家賃", "電話"]);
    assert_eq!(signs, "oooxooo.....ooooooo.....");
}

#[test]
fn nothing_is_missing_until_its_day_has_passed() {
    let mut l = new();
    for month in 1..=12 {
        rent(&mut l, 2026, &format!("{month}/20"));
    }
    let missing = |month, day| l.recurrings(2027, Date::new(2027, month, day).unwrap()).unwrap().missing;
    assert_eq!([missing(1, 1), missing(1, 20), missing(1, 31)], [0, 0, 1]);
    // まだ来ていない月は、抜けにしない
    let all = l.recurrings(2027, Date::new(2027, 3, 10).unwrap()).unwrap();
    let states: Vec<_> = all.items[0].months.iter().map(|m| m.state == MonthState::Missing).collect();
    assert_eq!(states, [vec![true; 2], vec![false; 10]].concat());
}

#[test]
fn split_entries_are_found_too() {
    let mut l = new();
    for date in ["1/27", "2/27", "3/27"] {
        let legs = [
            (Side::Debit, "地代家賃", "80000"),
            (Side::Debit, "水道光熱費", "3000"),
            (Side::Credit, "普通預金", "83000"),
        ];
        put(&mut l, 2027, date, "家賃と水道代", &legs);
    }
    let r = look(&l, 2027).0.remove(0);
    assert_eq!((r.item.last.amount, r.accounts.as_str()), (83_000, "水道光熱費、地代家賃 / 普通預金"));
    assert_eq!((r.item.last.debits.len(), r.item.last.credits.len()), (2, 1));
}
