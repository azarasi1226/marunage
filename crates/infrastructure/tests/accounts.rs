//! 勘定科目を探す、足す、直す、消す
use application::{
    Account, AccountId, AccountInput, EntryInput, EntryNo, Error, Kind, Ledger, LineInput, Place, Side, Standard,
    guess_place, places_for,
};
use common::{new_ledger as new, rev};

mod common;

fn get(l: &Ledger, name: &str) -> Account {
    l.all_accounts().unwrap().into_iter().find(|a| a.name == name).unwrap_or_else(|| panic!("{name}"))
}

fn input(name: &str, place: Place) -> AccountInput {
    AccountInput { name: name.into(), place, shown: true }
}

/// 見当の付いた場所に足す
fn add(l: &mut Ledger, kind: Kind, name: &str) -> AccountId {
    let place = guess_place(kind, name).unwrap();
    l.add_account(kind, &input(name, place)).unwrap()
}

fn spend(l: &mut Ledger, debit: AccountId) -> EntryNo {
    let line = |side, account_id| LineInput { side, account_id: Some(account_id), amount: "100".into() };
    let lines = vec![line(Side::Debit, debit), line(Side::Credit, get(l, "現金").id)];
    let input = EntryInput { date: "1/5".into(), summary: "x".into(), partner: "".into(), lines };
    l.register(2027, &input).unwrap()
}

#[test]
fn a_new_ledger_has_every_standard_account() {
    let accounts = new().all_accounts().unwrap();
    assert_eq!(accounts.len(), Standard::ALL.len());
    for (a, s) in accounts.iter().zip(Standard::ALL) {
        let saved = (a.name.as_str(), a.reading.as_str(), a.kind, a.place, a.standard, a.shown);
        assert_eq!(saved, (s.name(), s.reading(), s.kind(), s.place(), Some(*s), s.shown()));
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
    for (kind, name, place) in [
        (Kind::Asset, "みどり銀行", Place::OtherDeposit),
        (Kind::Asset, "敷金", Place::OwnAsset),
        (Kind::Liability, "あおばカード", Place::Payable),
        (Kind::Expense, "材料仕入", Place::Purchases),
        (Kind::Expense, "支払手数料", Place::OwnCost),
        (Kind::Revenue, "広告収入", Place::Sales),
    ] {
        add(&mut l, kind, name);
        assert_eq!(get(&l, name).place, place, "{name}");
    }
    assert_eq!(places_for(Kind::Revenue), [Place::Sales]);
    assert!(places_for(Kind::Equity).is_empty());
    assert!(!places_for(Kind::Asset).contains(&Place::OwnerDraw));
    assert!(!places_for(Kind::Expense).contains(&Place::Cash));
    assert!(!places_for(Kind::Expense).contains(&Place::ClosingStock));
    let (cash, capital) = (input("変な科目", Place::Cash), input("資本金", Place::Cash));
    assert!(matches!(l.add_account(Kind::Expense, &cash), Err(Error::BadPlace)));
    assert!(matches!(l.add_account(Kind::Equity, &capital), Err(Error::FixedAccount)));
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
    // はじめからある科目は、名前も載る場所も変えられない。選ぶときに出すかだけを変えられる
    let rent = get(&l, "地代家賃");
    assert!(matches!(l.change_account(rent.id, &input("家賃", rent.place)), Err(Error::StandardName)));
    assert!(matches!(l.change_account(rent.id, &input("地代家賃", there)), Err(Error::BadPlace)));
    l.change_account(rent.id, &AccountInput { shown: false, ..input("地代家賃", rent.place) }).unwrap();
    assert!(!get(&l, "地代家賃").shown);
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
    l.remove(no, rev(1), "").unwrap();
    assert!(matches!(l.delete_account(used), Err(Error::AccountInUse)));
    let rent = get(&l, "地代家賃").id;
    assert!(matches!(l.delete_account(rent), Err(Error::FixedAccount)));
    assert!(get(&l, "使う").is_own());
}

#[test]
fn only_accounts_used_to_pay_are_wallets() {
    let mut l = new();
    for (kind, name) in [(Kind::Asset, "PayPay"), (Kind::Liability, "楽天カード"), (Kind::Expense, "雑品")] {
        add(&mut l, kind, name);
    }
    let accounts = l.all_accounts().unwrap();
    let mut names: Vec<_> = accounts.iter().filter(|a| a.is_wallet()).map(|a| a.name.as_str()).collect();
    names.sort_unstable();
    let mut expected = ["現金", "当座預金", "普通預金", "PayPay", "未払金", "楽天カード"];
    expected.sort_unstable();
    assert_eq!(names, expected);
}
