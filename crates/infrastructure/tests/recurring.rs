//! 抜けチェック。見つける決まりそのものはdomainで確かめ、ここでは帳簿とのつながりを確かめる
use application::{Date, EntryInput, Error, Ledger, LineInput, MonthState, RecurringView, Side};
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
    assert_eq!(l.fill_month(&r.item, 2027, "4/27", ""), Err(Error::BadAmount));
    let no = l.fill_month(&r.item, 2027, "4/27", "80,000").unwrap();
    let e = l.entries(2027).unwrap().into_iter().find(|e| e.no == no).unwrap();
    assert_eq!((e.date.as_str(), e.summary.as_str(), e.partner.as_str()), ("2027-04-27", "家賃", "みほん不動産"));
    assert_eq!((e.accounts_label().as_str(), e.total()), ("地代家賃 / 普通預金", 80_000));
    assert_eq!(look(&l, 2027).1, "ooooxo......");

    l.skip_month(&r.item, r.months[4].month).unwrap();
    assert_eq!(look(&l, 2027).1, "oooo-o......");
    l.resume_watching(&r.item, r.months[4].month).unwrap();
    assert_eq!(look(&l, 2027).1, "ooooxo......");

    // 消した仕訳は、来ていない
    l.remove(no, 1, "").unwrap();
    assert_eq!(look(&l, 2027).1, "oooxxo......");
    l.close(2027).unwrap();
    assert_eq!(l.fill_month(&r.item, 2027, "4/27", "80000"), Err(Error::Closed(2027)));
}

#[test]
fn stopped_things_stay_quiet() {
    let mut l = new();
    for month in 7..=12 {
        rent(&mut l, 2026, &format!("{month}/27"));
    }
    let (items, signs) = look(&l, 2027);
    assert_eq!(signs, "xxxxxx......");
    l.stop_watching(&items[0].item, items[0].months[1].month).unwrap();
    assert_eq!(look(&l, 2027).1, "x-----......");
    assert_eq!(look(&l, 2026).1, "......oooooo");
    assert_eq!(look(&l, 2025).1, "");
    l.resume_watching(&items[0].item, items[0].months[4].month).unwrap();
    assert_eq!(look(&l, 2027).1, "xxxxxx......");
}

#[test]
fn split_entries_need_the_full_form() {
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
    assert_eq!(l.fill_month(&r.item, 2027, "4/27", "83000"), Err(Error::ManyAccounts));
}
