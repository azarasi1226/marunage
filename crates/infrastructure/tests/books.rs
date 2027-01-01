//! 開始残高から決算書まで。金額は画面のモックの見本と同じ考え方で、手で計算した
use application::{
    AccountId, AutoKind, Date, EntryInput, EntryNo, Error, Ledger, LedgerAccount, LineInput, Opening, Place, Printer,
    Rev, Sheet, Side,
};
use common::{Folder, later, new_ledger as new, nth, rev};
use infrastructure::PdfPrinter;

mod common;

fn id(l: &Ledger, name: &str) -> AccountId {
    l.all_accounts().unwrap().into_iter().find(|a| a.name == name).unwrap().id
}

/// `借方 / 貸方` の仕訳を1つ入れる
fn put(l: &mut Ledger, year: u16, date: &str, accounts: &str, amount: i64) -> EntryNo {
    let (debit, credit) = accounts.split_once(" / ").unwrap();
    let line = |side, name| LineInput { side, account_id: Some(id(l, name)), amount: amount.to_string() };
    let lines = vec![line(Side::Debit, debit), line(Side::Credit, credit)];
    l.register(year, &EntryInput { date: date.into(), summary: accounts.into(), partner: "".into(), lines }).unwrap()
}

fn open(l: &mut Ledger, rev: i64, year: u16, items: &[(&str, &str)]) -> Result<(), Error> {
    let items = items.iter().map(|(name, amount)| (Some(id(l, name)), amount.to_string())).collect();
    l.set_opening(&Opening { rev: Rev::new(rev), year, items })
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

/// 紙に出す帳簿は、画面の決算書と同じ金額になる
#[test]
fn a_year_on_paper() {
    let mut l = sample();
    // 命令に見える摘要も、そのままの文字で載せる
    let odd = "#panic() $x$ *a* [b] \\ \"c\" ".repeat(3);
    let line = |side, name| LineInput { side, account_id: Some(id(&l, name)), amount: "700".into() };
    let lines = vec![line(Side::Debit, "消耗品費"), line(Side::Credit, "現金")];
    l.register(2027, &EntryInput { date: "8/1".into(), summary: odd, partner: "#店".into(), lines }).unwrap();
    put(&mut l, 2027, "8/2", "現金 / 雑収入", 2000);
    put(&mut l, 2027, "8/3", "売上 / 現金", 1000);
    put(&mut l, 2027, "8/4", "仕入 / 現金", 3000);
    put(&mut l, 2027, "8/5", "諸会費 / 現金", 400);
    l.set_stock(2027, "1000").unwrap();
    let (books, p) = (l.books(2027).unwrap(), l.printout(2027, Date::new(2028, 2, 1).unwrap()).unwrap());
    assert!(!p.closed && p.profit.gain == books.profit);
    let f = &p.profit;
    assert_eq!((f.sales, f.months[5], f.months[7], f.other), (401_000, (400_000, 0), (-1000, 3000), 2000));
    assert_eq!(f.months.iter().map(|m| m.0).sum::<i64>() + f.home + f.other, f.sales);
    assert_eq!(f.costs.rows.iter().map(|r| r.amount).sum::<i64>(), f.costs.amount);
    // 用紙にない科目は最後。使っていない行も載る
    let names: Vec<_> = f.costs.rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!((names[0], names[17], names[18], names.len()), ("租税公課", "雑費", "諸会費", 19));
    let goods: Vec<_> = f.goods.rows.iter().map(|r| r.amount).collect();
    assert_eq!((goods, f.goods.amount), (vec![0, 3000, 1000], 2000));
    let b = &p.balance;
    for (part, count) in [(&b.assets, 17), (&b.debts, 7), (&b.capital, 3)] {
        assert_eq!(part.rows.len(), count);
        assert_eq!(part.rows.iter().map(|r| r.amount).sum::<i64>(), part.amount);
        assert_eq!(part.rows.iter().map(|r| r.opening).sum::<i64>(), part.opening);
    }
    assert_eq!(b.assets.amount, b.debts.amount + b.capital.amount);
    assert_eq!(b.assets.opening, b.debts.opening + b.capital.opening);
    for LedgerAccount { name, rows, .. } in &p.ledger {
        assert_eq!(rows.last().unwrap().balance, of(&l, 2027, name).1, "{name}");
        assert_eq!(rows, &l.postings(2027, id(&l, name)).unwrap());
    }
    assert!(books.balances.iter().all(|b| p.ledger.iter().any(|a| b.account.name == a.name.as_str())));
    let sum =
        |side| -> i64 { p.journal.iter().flat_map(|r| &r.lines).filter(|l| l.side == side).map(|l| l.amount).sum() };
    assert_eq!(sum(Side::Debit), sum(Side::Credit));
    let named: Vec<_> = p.journal.iter().filter(|r| r.no.is_none()).map(|r| r.summary.as_str()).collect();
    assert_eq!(named, ["開始残高", "年末の在庫を費用から外す", "水道光熱費の私用分", "地代家賃の私用分"]);

    let all = PdfPrinter.print(&p, &Sheet::ALL).unwrap();
    assert_eq!((all.starts().len(), &all.starts()[..3], all.count() > 3), (4, &[0, 1, 2][..], true));
    let picture = all.picture(0, 500).unwrap();
    assert_eq!((picture.height, picture.pixels.len()), (500, (picture.width * 500 * 4) as usize));
    assert!(all.picture(all.count(), 500).is_none());
    // 選んだ表だけにすると、ページは詰まる
    let one = PdfPrinter.print(&p, &[Sheet::BalanceSheet]).unwrap();
    assert_eq!((one.count(), one.starts()), (1, &[0][..]));
    assert_eq!(p.file_name(&Sheet::ALL), "2027年 帳簿と決算書.pdf");
    assert_eq!(p.file_name(&[Sheet::ProfitStatement, Sheet::Journal]), "2027年 損益計算書と仕訳帳.pdf");
    // 仕訳のない年
    let empty = l.printout(2020, Date::new(2028, 2, 1).unwrap()).unwrap();
    assert_eq!(PdfPrinter.print(&empty, &Sheet::ALL).unwrap().starts(), [0, 1, 2, 3]);

    let dir = Folder::new("print");
    let path = dir.path().join("a.pdf");
    all.save(&path).unwrap();
    assert!(std::fs::read(&path).unwrap().starts_with(b"%PDF"));
    assert!(matches!(all.save(&path.join("ない.pdf")), Err(Error::Print(_))));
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
    assert_eq!(l.saved_opening().unwrap(), Opening::default());
    open(&mut l, 0, 2027, &[("普通預金", "100")]).unwrap();
    // 1版ができたあとに、まだないと思って保存する
    assert!(matches!(open(&mut l, 0, 2027, &[("普通預金", "200")]), Err(Error::Conflict)));
    // 借金のほうが多い
    open(&mut l, 1, 2027, &[("普通預金", "100"), ("借入金", "300")]).unwrap();
    assert_eq!(of(&l, 2027, "元入金"), (-200, -200));
    balanced(&l, 2027);
    let saved = l.saved_opening().unwrap();
    assert_eq!((saved.rev, saved.year, saved.items.len()), (Rev::new(2), 2027, 2));

    open(&mut l, 2, 2027, &[("普通預金", "0")]).unwrap();
    assert!(l.books(2027).unwrap().balances.is_empty());
    let empty = l.saved_opening().unwrap();
    assert_eq!((empty.rev, empty.items.len()), (Rev::new(3), 0));
    open(&mut l, 3, 2028, &[("普通預金", "700")]).unwrap();
    assert_eq!((of(&l, 2027, "普通預金").0, of(&l, 2028, "普通預金").0), (0, 700));

    for name in ["事業主貸", "元入金", "売上"] {
        assert!(matches!(open(&mut l, 4, 2028, &[(name, "1")]), Err(Error::NotOpening)), "{name}");
    }
    assert!(matches!(open(&mut l, 4, 2028, &[("現金", "1"), ("現金", "2")]), Err(Error::SameAccount(_))));
    assert!(matches!(open(&mut l, 4, 2028, &[("現金", "-1")]), Err(Error::BadAmount)));
}

#[test]
fn books_can_start_in_a_past_year() {
    let mut l = new();
    let today = Date::new(2027, 5, 1).unwrap();
    assert_eq!(l.start_choices(today).unwrap(), (2020..=2027).rev().collect::<Vec<_>>());
    // 残高が1つもなくても、選んだ年は残る
    open(&mut l, 0, 2022, &[]).unwrap();
    assert_eq!((l.start_year().unwrap(), l.saved_opening().unwrap()), (Some(2022), Opening::default()));
    // 仕訳を入れるまでは、どちらにも変えられる
    open(&mut l, 0, 2027, &[("普通預金", "100")]).unwrap();
    open(&mut l, 1, 2024, &[("普通預金", "500")]).unwrap();
    put(&mut l, 2024, "4/1", "普通預金 / 売上", 1000);
    // 仕訳のある年より後からは始められず、何も変わらない
    assert_eq!(l.start_choices(today).unwrap(), [2024, 2023, 2022, 2021, 2020]);
    assert_eq!(open(&mut l, 2, 2025, &[("普通預金", "9")]), Err(Error::StartTooLate(2024)));
    assert_eq!(open(&mut l, 2, 2025, &[]), Err(Error::StartTooLate(2024)));
    assert_eq!(l.entries(2024).unwrap().len(), 1);
    // さかのぼると、そこから順につながる
    open(&mut l, 2, 2022, &[("普通預金", "300")]).unwrap();
    put(&mut l, 2023, "4/1", "普通預金 / 売上", 20);
    assert_eq!([2022, 2023, 2024, 2025].map(|y| of(&l, y, "普通預金").0), [300, 300, 320, 1320]);
    balanced(&l, 2025);
    // 締めたら変えられない
    l.close(2022, later()).unwrap();
    assert_eq!(l.start_choices(today).unwrap(), [2022]);
    assert_eq!(open(&mut l, 3, 2021, &[]), Err(Error::Closed(2022)));
}

/// 使い始めより前の年に仕訳を入れても、残高につながらない
#[test]
fn years_before_the_start_stay_shut() {
    let today = Date::new(2027, 1, 10).unwrap();
    let mut l = new();
    // 決めるまでは、前の年からも始められる
    assert_eq!(l.open_years(today).unwrap(), 2026..=2027);
    put(&mut l, 2027, "1/5", "普通預金 / 売上", 1000);
    assert_eq!(l.open_years(today).unwrap(), 2026..=2027);
    // 残高がなくても、年を決めたら前の年は開けない
    open(&mut l, 0, 2027, &[]).unwrap();
    assert_eq!(l.open_years(today).unwrap(), 2027..=2027);
    open(&mut l, 0, 2027, &[("普通預金", "100")]).unwrap();
    assert_eq!(l.open_years(today).unwrap(), 2027..=2027);
    // 使い始めの年を前に変えれば開ける
    open(&mut l, 1, 2026, &[("普通預金", "100")]).unwrap();
    assert_eq!(l.open_years(today).unwrap(), 2026..=2027);
}

#[test]
fn opening_is_not_an_ordinary_entry() {
    let mut l = new();
    open(&mut l, 0, 2027, &[("普通預金", "100")]).unwrap();
    assert!(matches!(l.remove(nth(1), rev(1), ""), Err(Error::NotFound)));
    assert_eq!(l.saved_opening().unwrap().rev, Rev::new(1));
}

#[test]
fn closed_year_is_locked_and_keeps_its_balance() {
    let mut l = sample();
    put(&mut l, 2028, "1/5", "普通預金 / 売上", 500);
    assert!(l.books(2028).unwrap().provisional);
    assert!(matches!(l.close(2028, later()), Err(Error::CloseFirst(2027))));
    assert!(matches!(l.close(2026, later()), Err(Error::NothingToClose(2026))));
    assert!(matches!(l.reopen(2027), Err(Error::NotClosed(2027))));
    let before = l.books(2028).unwrap();
    l.close(2027, later()).unwrap();
    // 締めても金額は変わらず、「仮」だけが外れる
    let after = l.books(2028).unwrap();
    assert_eq!((after.provisional, &after.balances), (false, &before.balances));
    assert!(!l.books(2027).unwrap().provisional);
    assert!(matches!(l.close(2027, later()), Err(Error::Closed(2027))));

    // 足す、直す、消す、割合を変える、開始残高を変える、がどれもできない
    let rent = id(&l, "地代家賃");
    let e = l.entries(2027).unwrap().remove(0);
    let line = |side, name| LineInput { side, account_id: Some(id(&l, name)), amount: "1".into() };
    let lines = vec![line(Side::Debit, "現金"), line(Side::Credit, "売上")];
    let input =
        |date: &str| EntryInput { date: date.into(), summary: "x".into(), partner: "".into(), lines: lines.clone() };
    let (this, next) = (input("12/31"), input("1/1"));
    assert!(matches!(l.register(2027, &this), Err(Error::Closed(2027))));
    assert!(matches!(l.register(2026, &this), Err(Error::Closed(2026))));
    assert!(matches!(l.revise(e.no, e.rev, 2027, &this, ""), Err(Error::Closed(2027))));
    // 次の年へ動かすのも、締めた年を変えることになる
    assert!(matches!(l.revise(e.no, e.rev, 2028, &next, ""), Err(Error::Closed(2027))));
    assert!(matches!(l.remove(e.no, e.rev, ""), Err(Error::Closed(2027))));
    assert!(matches!(l.set_ratio(2027, rent, "50"), Err(Error::Closed(2027))));
    assert!(matches!(open(&mut l, 1, 2027, &[("現金", "1")]), Err(Error::Closed(2027))));
    assert!(matches!(open(&mut l, 1, 2028, &[]), Err(Error::Closed(2027))));
    // 次の年は直せる。締めた年へは動かせない
    let no = l.register(2028, &next).unwrap();
    assert!(matches!(l.revise(no, rev(1), 2027, &this, ""), Err(Error::Closed(2027))));
    assert_eq!(l.books(2027).unwrap(), {
        l.reopen(2027).unwrap();
        l.books(2027).unwrap()
    });
}

#[test]
fn reopening_opens_later_years_and_shows_what_changed() {
    let mut l = sample();
    for year in [2027, 2028, 2029] {
        l.close(year, later()).unwrap();
    }
    assert_eq!(l.closed_through().unwrap(), Some(2029));
    assert_eq!(l.reopen(2028).unwrap(), [2028, 2029]);
    assert_eq!(l.closed_through().unwrap(), Some(2027));
    assert_eq!(l.reopen(2027).unwrap(), [2027]);
    assert_eq!(l.closed_through().unwrap(), None);
    assert!(l.closing_changes(2027).unwrap().is_empty());

    put(&mut l, 2027, "12/1", "普通預金 / 売上", 1000);
    let changes = l.closing_changes(2027).unwrap();
    let seen: Vec<_> = changes.iter().map(|c| (c.account.name.as_str(), c.before, c.after)).collect();
    assert_eq!(seen, [("普通預金", 720_000, 721_000), ("元入金", 887_799, 888_799)]);
    l.close(2027, later()).unwrap();
    assert!(l.closing_changes(2027).unwrap().is_empty());
    assert_eq!(of(&l, 2028, "普通預金").0, 721_000);
    balanced(&l, 2028);
}

#[test]
fn a_year_closes_after_its_drafts_are_decided() {
    let dir = Folder::new("closing");
    let (mut l, mut ai) = (dir.ledger(), application::Assistant::new(Box::new(dir.store()), "AI"));
    put(&mut l, 2027, "6/25", "普通預金 / 売上", 400_000);
    let e = l.entries(2027).unwrap().remove(0);
    let input = |proposal| application::DraftInput { proposal, reason: "二重".into() };
    let delete = [input(application::Proposal::Delete { no: e.no, rev: e.rev })];
    // 日付のない案は、頼んだ年の分になる
    let blank = EntryInput { date: "".into(), summary: "見本".into(), partner: "".into(), lines: vec![] };
    ai.propose(2028, "2つの年", &[delete[0].clone(), input(application::Proposal::Create(blank))]).unwrap();
    let count = |l: &Ledger, year| l.pending_in(year).unwrap().iter().map(|s| s.drafts.len()).sum::<usize>();
    assert_eq!((count(&l, 2027), count(&l, 2028), l.pending().unwrap().len()), (1, 1, 1));

    assert_eq!(l.close(2027, Date::new(2027, 12, 31).unwrap()), Err(Error::YearNotOver(2027)));
    assert_eq!(l.close(2027, later()), Err(Error::DraftsLeft(2027, 1)));
    let id = l.pending_in(2027).unwrap()[0].drafts[0].draft.id;
    l.reject(&[id]).unwrap();
    l.close(2027, later()).unwrap();
    // 締めた年の案は、出すこともできない
    assert_eq!(ai.propose(2027, "消す", &delete), Err(Error::Closed(2027)));
    assert_eq!((l.entries(2027).unwrap().len(), l.pending().unwrap().len()), (1, 1));
    l.reopen(2027).unwrap();
    ai.propose(2027, "消す", &delete).unwrap();
    let sets = l.pending_in(2027).unwrap();
    l.approve(&[&sets[0].drafts[0].draft]).unwrap();
}

#[test]
fn statements_add_up_to_the_profit() {
    let mut l = sample();
    for (accounts, amount) in [
        ("仕入 / 未払金", 3000),
        ("専従者給与 / 普通預金", 50_000),
        ("貸倒引当金繰入額 / 貸倒引当金", 700),
        ("貸倒引当金 / 貸倒引当金戻入額", 200),
        ("普通預金 / 雑収入", 40),
        ("諸会費 / 現金", 60),
    ] {
        let (debit, credit) = accounts.split_once(" / ").unwrap();
        for name in [debit, credit] {
            let id = l.all_accounts().unwrap().into_iter().find(|a| a.name == name).unwrap().id;
            l.show_account(id).unwrap();
        }
        put(&mut l, 2027, "12/20", accounts, amount);
    }
    l.set_stock(2027, "800").unwrap();
    balanced(&l, 2027);
    let books = l.books(2027).unwrap();
    let p = books.profit_statement();
    assert_eq!((p.sales.amount, p.goods.amount, p.family.amount, p.reserve.amount), (400_040, 2200, 50_000, 500));
    assert_eq!(p.costs.amount, 28_000 + 1820 + 60);
    assert_eq!(p.costs.items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["地代家賃", "水道光熱費", "諸会費"]);
    assert_eq!(p.costs.items[2].place, Place::OwnCost);
    assert_eq!(books.profit, p.sales.amount - p.goods.amount - p.costs.amount - p.family.amount - p.reserve.amount);
    let b = books.balance_sheet();
    assert_eq!(b.assets.amount, b.debts.amount + b.capital.amount + books.profit);
    assert_eq!(b.assets.opening, b.debts.opening + b.capital.opening);
    let bank = b.assets.items.iter().find(|i| i.name == "普通預金").unwrap();
    assert_eq!(bank.place, Place::OtherDeposit);
}

#[test]
fn stock_moves_the_cost_of_unsold_goods_to_the_next_year() {
    let mut l = new();
    open(&mut l, 0, 2027, &[("普通預金", "500000"), ("商品", "100000")]).unwrap();
    let goods = |l: &Ledger, year| {
        let p = l.books(year).unwrap().profit_statement();
        let items: Vec<_> = p.goods.items.iter().map(|i| (i.name.clone(), i.amount)).collect();
        (items, p.goods.amount, l.books(year).unwrap().profit)
    };
    let row = |name: &str, n: i64| (name.to_string(), n);
    // 数えるまでは、年初の在庫をそのまま持っている
    put(&mut l, 2027, "6/1", "仕入 / 普通預金", 300_000);
    assert_eq!(goods(&l, 2027), (vec![row("仕入", 300_000)], 300_000, -300_000));
    assert_eq!(of(&l, 2027, "商品"), (100_000, 100_000));
    assert!(l.stock_missing(2027).unwrap());
    assert!(!l.stock_missing(2026).unwrap());

    l.set_stock(2027, "80,000").unwrap();
    assert!(!l.stock_missing(2027).unwrap());
    let items = vec![row("期首商品棚卸高", 100_000), row("仕入", 300_000), row("期末商品棚卸高", -80_000)];
    assert_eq!(goods(&l, 2027), (items, 320_000, -320_000));
    assert_eq!(of(&l, 2027, "商品"), (100_000, 80_000));
    let auto: Vec<_> = l.books(2027).unwrap().auto.iter().map(|a| (a.kind, a.lines[0].amount)).collect();
    use AutoKind::*;
    assert_eq!(auto, [(Opening, 500_000), (OpeningStock, 100_000), (ClosingStock, 80_000)]);
    let last = l.postings(2027, id(&l, "商品")).unwrap();
    assert_eq!(last.iter().map(|p| p.balance).collect::<Vec<_>>(), [100_000, 0, 80_000]);

    // 年末の在庫は、次の年の年初の在庫になる。売り切れば0円
    l.set_stock(2028, "0").unwrap();
    assert_eq!(goods(&l, 2028), (vec![row("期首商品棚卸高", 80_000)], 80_000, -80_000));
    assert_eq!(of(&l, 2028, "商品"), (80_000, 0));
    balanced(&l, 2027);
    balanced(&l, 2028);
    balanced(&l, 2029);
    assert!(!l.stock_missing(2029).unwrap());

    assert!(matches!(l.set_stock(2027, "-1"), Err(Error::BadStock)));
    l.close(2027, later()).unwrap();
    assert!(matches!(l.set_stock(2027, "1"), Err(Error::Closed(2027))));
    l.set_stock(2028, "").unwrap();
    assert_eq!(goods(&l, 2028), (vec![], 0, 0));
    assert!(l.stock_missing(2028).unwrap());
}

/// 差し引き0円の科目と、自動の仕訳だけに出る科目も数える。ほかの年の科目は数えない
#[test]
fn accounts_in_use() {
    let mut l = sample();
    put(&mut l, 2027, "8/1", "消耗品費 / 現金", 500);
    put(&mut l, 2027, "8/2", "現金 / 消耗品費", 500);
    put(&mut l, 2028, "1/5", "通信費 / 現金", 100);
    let used = |year, name| l.books(year).unwrap().used.contains(&id(&l, name));
    assert!(["普通預金", "消耗品費", "車両運搬具", "事業主貸"].iter().all(|name| used(2027, name)));
    assert!(!used(2027, "通信費") && !used(2027, "旅費交通費"));
    assert!(used(2028, "通信費") && used(2028, "車両運搬具") && !used(2028, "消耗品費"));
}
