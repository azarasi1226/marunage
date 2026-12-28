//! 勘定科目を探す、足す、直す、消す
use application::{Account, AccountInput, EntryInput, Error, Kind, Ledger, LineInput, Side, Statement};
use infrastructure::SqliteLedger;

fn new() -> Ledger {
    Ledger::new(Box::new(SqliteLedger::in_memory().unwrap()))
}

fn get(l: &Ledger, name: &str) -> Account {
    l.all_accounts().unwrap().into_iter().find(|a| a.name == name).unwrap_or_else(|| panic!("{name}"))
}

fn place(l: &Ledger, name: &str) -> (Option<String>, Option<String>) {
    let id = get(l, name).place;
    let p = l.places().unwrap().into_iter().find(|p| p.id == id).unwrap();
    (p.section, p.name)
}

fn input(name: &str, place: i64) -> AccountInput {
    AccountInput { name: name.into(), place, shown: true }
}

/// 見当の付いた場所に足す
fn add(l: &mut Ledger, kind: Kind, name: &str) -> i64 {
    let place = l.guess_place(kind, name).unwrap().id;
    l.add_account(kind, &input(name, place)).unwrap()
}

fn spend(l: &mut Ledger, debit: i64) -> i64 {
    let line = |side, account_id| LineInput { side, account_id, amount: "100".into() };
    let lines = vec![line(Side::Debit, debit), line(Side::Credit, get(l, "現金").id)];
    let input = EntryInput { date: "1/5".into(), summary: "x".into(), partner: "".into(), lines };
    l.register(2027, &input).unwrap()
}

#[test]
fn every_standard_account_has_its_place() {
    let l = new();
    let some = |s: &str| Some(s.to_string());
    for (name, section, line) in [
        ("売上", None, some("売上(収入)金額")),
        ("雑収入", None, some("売上(収入)金額")),
        ("仕入", some("売上原価"), some("仕入金額")),
        ("地代家賃", some("経費"), some("地代家賃")),
        ("諸会費", some("経費"), None),
        ("専従者給与", None, some("専従者給与")),
        ("普通預金", some("資産の部"), some("その他の預金")),
        ("商品", some("資産の部"), some("棚卸資産")),
        ("開業費", some("資産の部"), None),
        ("未払金", some("負債の部"), some("未払金")),
        ("元入金", some("資本の部"), some("元入金")),
    ] {
        assert_eq!(place(&l, name), (section, line), "{name}");
    }
    let places = l.places().unwrap();
    for a in l.all_accounts().unwrap() {
        assert!(!a.reading.is_empty(), "{}", a.name);
        let p = places.iter().find(|p| p.id == a.place).unwrap();
        assert_eq!(p.statement == Statement::Profit, matches!(a.kind, Kind::Revenue | Kind::Expense), "{}", a.name);
    }
}

#[test]
fn finds_by_name_and_reading() {
    let mut l = new();
    let names = |l: &Ledger, text| -> Vec<String> {
        l.find_accounts(text).unwrap().into_iter().map(|a| a.name.to_string()).collect()
    };
    assert_eq!(names(&l, "やちん"), ["地代家賃"]);
    assert_eq!(names(&l, "ヤチン"), ["地代家賃"]);
    assert_eq!(names(&l, " 家賃 "), ["地代家賃"]);
    assert!(names(&l, "ない科目").is_empty());
    // ふだん出さない科目も見つかるが、後ろに並ぶ
    assert_eq!(names(&l, "預金"), ["普通預金", "当座預金", "定期預金"]);
    assert!(!names(&l, "").contains(&"専従者給与".to_string()));
    // 一度使えば、次から出る
    let id = get(&l, "専従者給与").id;
    l.show_account(id).unwrap();
    assert!(names(&l, "").contains(&"専従者給与".to_string()));
    assert_eq!(get(&l, "専従者給与").reading, "せんじゅうしゃきゅうよ");
}

#[test]
fn guesses_and_limits_places() {
    let mut l = new();
    for (kind, name, section, line) in [
        (Kind::Asset, "みどり銀行", Some("資産の部"), Some("その他の預金")),
        (Kind::Asset, "敷金", Some("資産の部"), None),
        (Kind::Liability, "あおばカード", Some("負債の部"), Some("未払金")),
        (Kind::Expense, "材料仕入", Some("売上原価"), Some("仕入金額")),
        (Kind::Expense, "支払手数料", Some("経費"), None),
        (Kind::Revenue, "広告収入", None, Some("売上(収入)金額")),
    ] {
        add(&mut l, kind, name);
        assert_eq!(place(&l, name), (section.map(Into::into), line.map(Into::into)), "{name}");
    }
    assert_eq!(l.places_for(Kind::Revenue).unwrap().len(), 1);
    assert!(l.places_for(Kind::Equity).unwrap().is_empty());
    let lines =
        |l: &Ledger, kind| -> Vec<_> { l.places_for(kind).unwrap().into_iter().filter_map(|p| p.name).collect() };
    assert!(!lines(&l, Kind::Asset).contains(&"事業主貸".to_string()));
    assert!(!lines(&l, Kind::Expense).contains(&"現金".to_string()));
    let cash = get(&l, "現金").place;
    assert!(matches!(l.add_account(Kind::Expense, &input("変な科目", cash)), Err(Error::BadPlace)));
    assert!(matches!(l.add_account(Kind::Equity, &input("資本金", cash)), Err(Error::FixedAccount)));
}

#[test]
fn renames_without_touching_history() {
    let mut l = new();
    let id = add(&mut l, Kind::Expense, "手数料");
    let no = spend(&mut l, id);
    let there = get(&l, "手数料").place;
    l.change_account(id, &input("支払手数料", there)).unwrap();
    assert_eq!(l.entries(2027).unwrap()[0].accounts_label(), "支払手数料 / 現金");
    assert_eq!(l.history(no).unwrap()[0].accounts_label(), "手数料 / 現金");
    for (name, e) in [("", "名前を入れて"), ("売 上", "空白"), ("a/b", "空白"), ("現金", "同じ名前")]
    {
        let error = l.change_account(id, &input(name, there)).unwrap_err().to_string();
        assert!(error.contains(e), "{name}: {error}");
    }
    // 標準の科目は、名前は変えられるが、載る場所は変えられない
    let rent = get(&l, "地代家賃");
    l.change_account(rent.id, &input("家賃", rent.place)).unwrap();
    assert!(get(&l, "家賃").reading.is_empty());
    assert!(matches!(l.change_account(rent.id, &input("家賃", there)), Err(Error::BadPlace)));
    let capital = get(&l, "元入金");
    assert!(matches!(l.change_account(capital.id, &input("資本金", capital.place)), Err(Error::FixedAccount)));
}

#[test]
fn deletes_only_unused_own_accounts() {
    let mut l = new();
    let (used, unused) = (add(&mut l, Kind::Expense, "使う"), add(&mut l, Kind::Expense, "使わない"));
    let no = spend(&mut l, used);
    l.set_ratio(2027, unused, "50").unwrap();
    l.delete_account(unused).unwrap();
    assert!(l.ratios(2027).unwrap().is_empty());
    assert!(matches!(l.delete_account(used), Err(Error::AccountInUse)));
    // 仕訳を消しても履歴に残っているので、科目は消せない
    l.remove(no, 1, "").unwrap();
    assert!(matches!(l.delete_account(used), Err(Error::AccountInUse)));
    let rent = get(&l, "地代家賃").id;
    assert!(matches!(l.delete_account(rent), Err(Error::FixedAccount)));
    assert!(get(&l, "使う").own);
}

#[test]
fn only_accounts_used_to_pay_are_wallets() {
    let mut l = new();
    let places = l.places().unwrap();
    for (kind, name) in [(Kind::Asset, "PayPay"), (Kind::Liability, "楽天カード"), (Kind::Expense, "雑品")] {
        add(&mut l, kind, name);
    }
    let accounts = l.all_accounts().unwrap();
    let mut names: Vec<_> = accounts.iter().filter(|a| a.is_wallet(&places)).map(|a| a.name.as_str()).collect();
    names.sort_unstable();
    let mut expected = ["現金", "当座預金", "普通預金", "PayPay", "未払金", "楽天カード"];
    expected.sort_unstable();
    assert_eq!(names, expected);
}
