//! 開始残高から決算書まで。金額は画面のモックの見本と同じ考え方で、手で計算した
use application::{AutoKind, EntryInput, Error, Ledger, LineInput, Opening, Side};
use infrastructure::SqliteLedger;

fn new() -> Ledger {
    Ledger::new(Box::new(SqliteLedger::in_memory().unwrap()))
}

fn id(l: &Ledger, name: &str) -> i64 {
    l.accounts().unwrap().into_iter().find(|a| a.name == name).unwrap().id
}

/// `借方 / 貸方` の仕訳を1つ入れる
fn put(l: &mut Ledger, year: u16, date: &str, accounts: &str, amount: i64) -> i64 {
    let (debit, credit) = accounts.split_once(" / ").unwrap();
    let line = |side, name| LineInput { side, account_id: id(l, name), amount: amount.to_string() };
    let lines = vec![line(Side::Debit, debit), line(Side::Credit, credit)];
    l.register(year, &EntryInput { date: date.into(), summary: accounts.into(), partner: "".into(), lines }).unwrap()
}

fn open(l: &mut Ledger, rev: i64, year: u16, items: &[(&str, &str)]) -> Result<(), Error> {
    let items = items.iter().map(|(name, amount)| (id(l, name), amount.to_string())).collect();
    l.set_opening(&Opening { rev, year, items })
}

/// 科目の (年初, いま)
fn of(l: &Ledger, year: u16, name: &str) -> (i64, i64) {
    let books = l.books(year).unwrap();
    books.balances.iter().find(|b| b.account.name == name).map_or((0, 0), |b| (b.opening, b.amount))
}

/// 資産と、負債・資本・利益の合計は、年初もいまも必ず同じ
fn balanced(l: &Ledger, year: u16) {
    let books = l.books(year).unwrap();
    let sum = |f: fn(&application::Balance) -> i64, kinds: &[application::Kind]| -> i64 {
        books.balances.iter().filter(|b| kinds.contains(&b.account.kind)).map(f).sum()
    };
    use application::Kind::*;
    assert_eq!(sum(|b| b.opening, &[Asset]), sum(|b| b.opening, &[Liability, Equity]));
    assert_eq!(sum(|b| b.amount, &[Asset]), sum(|b| b.amount, &[Liability, Equity]) + books.profit);
}

fn sample() -> Ledger {
    let mut l = new();
    open(&mut l, 0, 2027, &[("普通預金", "500,000"), ("車両運搬具", "200000円"), ("未払金", "30000"), ("現金", "")])
        .unwrap();
    let (rent, power) = (id(&l, "地代家賃"), id(&l, "水道光熱費"));
    l.set_ratio(2027, rent, "35").unwrap();
    l.set_ratio(2027, power, "35%").unwrap();
    put(&mut l, 2027, "6/25", "普通預金 / 売上", 400_000);
    put(&mut l, 2027, "6/27", "地代家賃 / 普通預金", 80_000);
    put(&mut l, 2027, "6/13", "水道光熱費 / 未払金", 5201);
    put(&mut l, 2027, "6/30", "事業主貸 / 普通預金", 100_000);
    put(&mut l, 2027, "7/1", "現金 / 事業主借", 3000);
    l
}

#[test]
fn a_year_from_opening_to_books() {
    let l = sample();
    balanced(&l, 2027);
    assert_eq!(of(&l, 2027, "元入金"), (670_000, 670_000));
    assert_eq!(of(&l, 2027, "普通預金"), (500_000, 720_000));
    assert_eq!(of(&l, 2027, "地代家賃"), (0, 28_000));
    assert_eq!(of(&l, 2027, "水道光熱費"), (0, 1820)); // 1820.35円の1円未満を切り捨てる
    assert_eq!(of(&l, 2027, "事業主貸"), (0, 100_000 + 52_000 + 3381));
    let books = l.books(2027).unwrap();
    assert_eq!(books.profit, 400_000 - 28_000 - 1820);
    let kinds: Vec<_> = books.auto.iter().map(|a| (a.kind, a.date.as_str())).collect();
    assert_eq!(
        kinds,
        [(AutoKind::Opening, "2027-01-01"), (AutoKind::Share, "2027-12-31"), (AutoKind::Share, "2027-12-31")]
    );
    // 開始残高は、ふつうの仕訳の一覧には出さない
    assert_eq!(l.entries(2027).unwrap().len(), 5);
}

#[test]
fn carries_over_and_follows_the_past() {
    let mut l = sample();
    balanced(&l, 2028);
    assert_eq!(of(&l, 2028, "普通預金"), (720_000, 720_000));
    assert_eq!(of(&l, 2028, "未払金"), (35_201, 35_201));
    assert_eq!(of(&l, 2028, "事業主貸"), (0, 0));
    assert_eq!(of(&l, 2028, "事業主借"), (0, 0));
    assert_eq!(of(&l, 2028, "売上"), (0, 0));
    // 元入金 670,000 + 事業主借 3,000 + 利益 370,180 − 事業主貸 155,381
    assert_eq!(of(&l, 2028, "元入金"), (887_799, 887_799));
    assert_eq!(l.books(2028).unwrap().auto[0].kind, AutoKind::CarryOver);

    // 前の年を直すと、次の年も、その次の年も変わる
    put(&mut l, 2027, "12/1", "普通預金 / 売上", 1000);
    assert_eq!(of(&l, 2028, "普通預金").0, 721_000);
    put(&mut l, 2028, "1/5", "普通預金 / 売上", 500);
    assert_eq!(of(&l, 2029, "普通預金").0, 721_500);
    balanced(&l, 2029);
    // 使い始めより前の年には、何もない
    assert!(l.books(2026).unwrap().balances.is_empty());
}

#[test]
fn ratio_is_kept_until_changed() {
    let mut l = new();
    let rent = id(&l, "地代家賃");
    l.set_ratio(2027, rent, "35").unwrap();
    for year in [2027, 2028, 2029] {
        put(&mut l, year, "6/27", "地代家賃 / 普通預金", 1000);
    }
    l.set_ratio(2028, rent, "50").unwrap();
    l.set_ratio(2029, rent, "100").unwrap();
    assert_eq!([2027, 2028, 2029].map(|y| of(&l, y, "地代家賃").1), [350, 500, 1000]);
    assert_eq!([2026, 2027, 2028, 2030].map(|y| l.ratios(y).unwrap().len()), [0, 1, 1, 0]);
    let bank = id(&l, "普通預金");
    assert!(matches!(l.set_ratio(2027, bank, "35"), Err(Error::NotExpense)));
    assert!(matches!(l.set_ratio(2027, rent, "120"), Err(Error::BadPercent)));
}

#[test]
fn ledger_ends_at_the_balance() {
    let l = sample();
    let rows = l.postings(2027, id(&l, "普通預金")).unwrap();
    let seen: Vec<_> = rows.iter().map(|p| (p.date.as_str(), p.debit, p.credit, p.balance)).collect();
    assert_eq!(
        seen,
        [
            ("2027-01-01", 500_000, 0, 500_000),
            ("2027-06-25", 400_000, 0, 900_000),
            ("2027-06-27", 0, 80_000, 820_000),
            ("2027-06-30", 0, 100_000, 720_000),
        ]
    );
    assert_eq!((rows[0].no, rows[1].others.as_slice()), (None, &["売上".to_string()][..]));
    // どの科目も、元帳の最後の残高が決算書と同じ
    for year in [2027, 2028] {
        for b in l.books(year).unwrap().balances {
            let last = l.postings(year, b.account.id).unwrap().last().map(|p| p.balance);
            assert_eq!(last, Some(b.amount), "{year} {}", b.account.name);
        }
    }
}

#[test]
fn opening_can_be_fixed_cleared_and_set_again() {
    let mut l = new();
    assert_eq!(l.opening().unwrap(), Opening::default());
    open(&mut l, 0, 2027, &[("普通預金", "100")]).unwrap();
    // 1版ができたあとに、まだないと思って保存する
    assert!(matches!(open(&mut l, 0, 2027, &[("普通預金", "200")]), Err(Error::Conflict)));
    // 借金のほうが多い
    open(&mut l, 1, 2027, &[("普通預金", "100"), ("借入金", "300")]).unwrap();
    assert_eq!(of(&l, 2027, "元入金"), (-200, -200));
    balanced(&l, 2027);
    let saved = l.opening().unwrap();
    assert_eq!((saved.rev, saved.year, saved.items.len()), (2, 2027, 2));

    open(&mut l, 2, 2027, &[("普通預金", "0")]).unwrap();
    assert!(l.books(2027).unwrap().balances.is_empty());
    let empty = l.opening().unwrap();
    assert_eq!((empty.rev, empty.items.len()), (3, 0));
    open(&mut l, 3, 2028, &[("普通預金", "700")]).unwrap();
    assert_eq!((of(&l, 2027, "普通預金").0, of(&l, 2028, "普通預金").0), (0, 700));

    for name in ["事業主貸", "元入金", "売上"] {
        assert!(matches!(open(&mut l, 4, 2028, &[(name, "1")]), Err(Error::NotOpening)), "{name}");
    }
    assert!(matches!(open(&mut l, 4, 2028, &[("現金", "1"), ("現金", "2")]), Err(Error::SameAccount(_))));
    assert!(matches!(open(&mut l, 4, 2028, &[("現金", "-1")]), Err(Error::Invalid(_))));
}

#[test]
fn opening_is_not_an_ordinary_entry() {
    let mut l = new();
    open(&mut l, 0, 2027, &[("普通預金", "100")]).unwrap();
    assert!(matches!(l.remove(1, 1, ""), Err(Error::NotFound)));
    assert_eq!(l.opening().unwrap().rev, 1);
}
