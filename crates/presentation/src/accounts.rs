//! 科目を選ぶ欄と、設定の科目。
use super::{App, list};
use crate::ui::{Account as Row, AccountData, AccountGroup, AppWindow};
use application::{Account, AccountInput, Error, Kind, Place, Result, Standard, Statement, guess_place, places_for};
use slint::{ComponentHandle, Model, SharedString};
use std::rc::Rc;

const AS_IS: &str = "そのままの名前で載せる";
/// 画面での分類の順番
const KINDS: [Kind; 5] = [Kind::Revenue, Kind::Expense, Kind::Asset, Kind::Liability, Kind::Equity];

fn kind_index(kind: Kind) -> i32 {
    KINDS.iter().position(|k| *k == kind).unwrap_or(0) as i32
}

fn place_name(place: Place) -> SharedString {
    place.name().unwrap_or(AS_IS).into()
}

/// 口座や支払い方法を選ぶときに、名前だけでは分かりにくい科目に添える説明
fn note(account: &Account) -> &'static str {
    match account.standard {
        Some(Standard::OwnerLoan) => "個人の財布・口座・カード",
        Some(Standard::Payable) => "事業用のカードなど、後払い",
        Some(Standard::Savings | Standard::CheckingDeposit) => "事業用の口座",
        Some(Standard::Cash) => "事業用の現金",
        _ => "",
    }
}

#[derive(Default)]
pub struct Desk {
    /// 開いている科目に選べる場所
    choices: Vec<Place>,
}

pub fn show(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<AccountData>();
    let ratios = app.ledger.borrow().ratios(app.year.get())?;
    let accounts = app.accounts.borrow();
    let row = |a: &Account| Row {
        name: a.name.as_str().into(),
        note: note(a).into(),
        reading: (&a.reading).into(),
        kind: kind_index(a.kind),
        place: place_name(a.place),
        shown: a.shown,
        fixed: a.is_fixed(),
        own: a.is_own(),
        share: ratios.iter().find(|r| r.0 == a.id).map(|r| r.1.to_string().into()).unwrap_or_default(),
    };
    data.set_accounts(list(accounts.iter().map(row)));
    let find = |standard| accounts.iter().position(|a| a.is(standard)).map_or(-1, |i| i as i32);
    data.set_draw(find(Standard::OwnerDraw));
    data.set_loan(find(Standard::OwnerLoan));
    data.set_as_is(AS_IS.into());
    data.set_charts(groups(app, &accounts, false, |_| true));
    Ok(())
}

fn groups(app: &App, hits: &[Account], wide: bool, keep: impl Fn(&Kind) -> bool) -> slint::ModelRc<AccountGroup> {
    list(KINDS.iter().enumerate().filter(|(_, k)| keep(k)).map(|(i, kind)| {
        let ids = hits.iter().filter(|a| a.kind == *kind).map(|a| app.index(a.id));
        // 資本は事業主借と元入金だけなので、足せない
        AccountGroup { kind: i as i32, ids: list(ids), addable: *kind != Kind::Equity, wide }
    }))
}

/// 帳票のどの部分に載るか。例: 貸借対照表の資産の部
fn part(place: Place) -> String {
    let statement = match place.statement() {
        Statement::Profit => "損益計算書",
        Statement::Balance => "貸借対照表",
    };
    match place.part() {
        Some(part) => format!("{statement}の{}", part.name()),
        None => statement.into(),
    }
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<AccountData>();
    let a = app.clone();
    data.on_part(move |i| {
        let choices = &a.account.borrow().choices;
        choices.get(i as usize).map(|p| part(*p).into()).unwrap_or_default()
    });
    let a = app.clone();
    data.on_search_account(move |text, used, scope, except| {
        a.with(|window| {
            let data = window.global::<AccountData>();
            let blank = text.trim().is_empty();
            let found =
                if blank && used { Ok(a.accounts.borrow().clone()) } else { a.ledger.borrow().find_accounts(&text) };
            let books = &a.books.borrow().now;
            let owner = |account: &Account| account.standard.is_some_and(Standard::is_owner);
            let keep = |account: &Account| match scope {
                1 => matches!(account.kind, Kind::Asset | Kind::Liability) && !account.is_fixed(),
                2 => account.kind == Kind::Expense,
                // はじめは支払いに使う科目だけを並べ、検索ではほかの資産と負債も出す
                3 if account.is(Standard::OwnerLoan) => true,
                3 if blank => account.is_wallet(),
                3 => matches!(account.kind, Kind::Asset | Kind::Liability) && !account.is_fixed(),
                4 => !owner(account),
                5 => !blank || !owner(account),
                _ => true,
            };
            let seen = |account: &Account| !used || books.used.contains(&account.id);
            let found: Vec<_> = found.unwrap_or_default().into_iter().filter(|a| keep(a) && seen(a)).collect();
            let found: Vec<_> = found.into_iter().filter(|hit| !except.iter().any(|i| i == a.index(hit.id))).collect();
            // Enterで決まる科目
            data.set_hit(found.first().filter(|_| !blank).map_or(-1, |first| a.index(first.id)));
            let groups = groups(&a, &found, scope == 3, |k| found.iter().any(|a| a.kind == *k));
            data.set_hits(groups);
        });
    });
    let a = app.clone();
    data.on_show_account(move |i| {
        if a.accounts.borrow().get(i as usize).is_none_or(|account| account.shown) {
            return;
        }
        // 入力の途中で呼ばれるので、読み直さずに科目だけを直す
        let shown = a.chosen(i).and_then(|id| a.ledger.borrow_mut().show_account(id));
        a.with(|window| match shown {
            Ok(()) => {
                let data = window.global::<AccountData>();
                a.accounts.borrow_mut()[i as usize].shown = true;
                let rows = data.get_accounts();
                if let Some(row) = rows.row_data(i as usize) {
                    rows.set_row_data(i as usize, Row { shown: true, ..row });
                }
            }
            Err(e) => a.fault(e),
        });
    });
    let a = app.clone();
    data.on_move_hit(move |step| {
        a.with(|window| {
            let data = window.global::<AccountData>();
            let ids: Vec<i32> = data.get_hits().iter().flat_map(|g| g.ids.iter().collect::<Vec<_>>()).collect();
            let at = ids.iter().position(|id| *id == data.get_hit()).map_or(0, |i| i as i32 + step);
            if let Some(id) = ids.get(at.clamp(0, ids.len().max(1) as i32 - 1) as usize) {
                data.set_hit(*id);
            }
        });
    });
    let a = app.clone();
    data.on_open_account(move |kind, i| a.with(|window| open(&a, window, kind, i)));
    let a = app.clone();
    data.on_close_account(move || a.with(close));
    let a = app.clone();
    data.on_account_named(move || {
        a.with(|window| {
            let data = window.global::<AccountData>();
            data.set_account_dirty(true);
            data.set_account_error("".into());
            if !data.get_account_placed() {
                guess(&a, window);
            }
        });
    });
    let a = app.clone();
    data.on_save_account(move || a.with(|window| finish(&a, window, save(&a, window))));
    let a = app.clone();
    data.on_delete_account(move || {
        a.with(|window| {
            let data = window.global::<AccountData>();
            let deleted = a.chosen(data.get_account_open()).and_then(|id| a.ledger.borrow_mut().delete_account(id));
            finish(&a, window, deleted);
        });
    });
}

fn guess(app: &App, window: &AppWindow) {
    let data = window.global::<AccountData>();
    let kind = KINDS[data.get_account_kind() as usize];
    let Ok(place) = guess_place(kind, &data.get_account_name()) else { return };
    set_place(app, window, place);
}

fn set_place(app: &App, window: &AppWindow, place: Place) {
    let data = window.global::<AccountData>();
    let at = app.account.borrow().choices.iter().position(|p| *p == place);
    data.set_account_place(at.map_or(-1, |i| i as i32));
}

fn open(app: &App, window: &AppWindow, kind: i32, i: i32) {
    let data = window.global::<AccountData>();
    let same = (data.get_account_kind(), data.get_account_open()) == (kind, i);
    if !app.can_leave() {
        return;
    }
    if same {
        return close(window);
    }
    let account = app.accounts.borrow().get(i as usize).cloned();
    // 標準の科目の場所は用紙で決まっているので、選ばせない
    let choices = match &account {
        Some(a) if !a.is_own() => vec![a.place],
        _ => places_for(KINDS[kind as usize]),
    };
    data.set_places(list(choices.iter().map(|p| place_name(*p))));
    app.account.borrow_mut().choices = choices;
    data.set_account_name(account.as_ref().map(|a| a.name.as_str().into()).unwrap_or_default());
    data.set_account_kind(kind);
    match &account {
        Some(a) => set_place(app, window, a.place),
        None => guess(app, window),
    }
    let ids = data.get_charts().row_data(kind as usize).unwrap_or_default().ids;
    data.set_account_at(ids.iter().position(|id| id == i).map_or(-1, |at| at as i32));
    data.set_account_placed(account.is_some());
    data.set_account_shown(account.as_ref().is_none_or(|a| a.shown));
    data.set_account_fixed(account.as_ref().is_some_and(|a| a.is_fixed()));
    data.set_account_own(account.as_ref().is_some_and(|a| a.is_own()));
    data.set_account_dirty(false);
    data.set_account_error("".into());
    data.set_account_open(i);
}

/// 直したままの科目があるか
pub fn held(window: &AppWindow) -> bool {
    let data = window.global::<AccountData>();
    data.get_account_kind() >= 0 && data.get_account_dirty()
}

fn close(window: &AppWindow) {
    let data = window.global::<AccountData>();
    data.set_account_dirty(false);
    data.set_account_kind(-1);
}

fn save(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<AccountData>();
    let place = app.account.borrow().choices.get(data.get_account_place() as usize).copied().ok_or(Error::BadPlace)?;
    let input = AccountInput { name: data.get_account_name().into(), place, shown: data.get_account_shown() };
    let mut ledger = app.ledger.borrow_mut();
    match app.account_id(data.get_account_open()) {
        None => ledger.add_account(KINDS[data.get_account_kind() as usize], &input).map(|_| ()),
        Some(id) => ledger.change_account(id, &input),
    }
}

fn finish(app: &App, window: &AppWindow, result: Result<()>) {
    let data = window.global::<AccountData>();
    match result {
        Ok(()) => {
            close(window);
            // 科目の番号がずれるので、設定の欄も作り直す
            app.reload(true);
        }
        Err(e) => data.set_account_error(e.to_string().into()),
    }
}
