//! 帳簿と決算書、年の切り替えと締め。
use super::{App, Typing, day, list, yen};
use crate::ui::{Change, Data, Figure, Holding, Part, Posting};
use application::{Item, Result, Section, month_of};
use slint::{ModelRc, SharedString};
use std::{collections::BTreeSet, rc::Rc};

fn amount(n: i64) -> SharedString {
    if n == 0 { "".into() } else { yen(n) }
}

fn figure(name: &str, n: i64) -> Figure {
    Figure { name: name.into(), amount: yen(n), value: n as f32, ..Default::default() }
}

/// 用紙での名前。画面の名前と同じなら出さない
fn formal(item: &Item, name: &str) -> SharedString {
    item.line.as_deref().filter(|l| *l != name).unwrap_or_default().into()
}

fn part(name: &str, s: &Section, rows: Vec<Holding>, more: i64) -> Part {
    Part { name: name.into(), opening: yen(s.opening), amount: yen(s.amount + more), rows: list(rows) }
}

fn holdings(s: &Section) -> Vec<Holding> {
    let row = |i: &Item| Holding {
        name: (&i.name).into(),
        formal: formal(i, &i.name),
        opening: amount(i.opening),
        amount: yen(i.amount),
    };
    s.items.iter().map(row).collect()
}

pub fn show(app: &App, data: &Data) -> Result<()> {
    let year = app.year.get();
    let ledger = app.ledger.borrow();
    let books = ledger.books(year)?;
    let p = books.profit_statement(&app.places);
    data.set_sales(figure("売上", p.sales.amount));
    data.set_cost(figure("経費", p.costs.amount));
    let cost = |i: &Item| Figure { formal: formal(i, &i.name), ..figure(&i.name, i.amount) };
    data.set_costs(list(p.costs.items.iter().map(cost)));
    // 在庫のほうが多いと、引かずに足すことになる
    data.set_goods(Figure { amount: yen(p.goods.amount.abs()), ..figure("売上原価", p.goods.amount) });
    data.set_uses_stock(p.uses_stock);
    let closed = ledger.closed_through()?.is_some_and(|y| year <= y);
    let goods = |i: &Item| {
        let name = match i.line.as_deref() {
            Some("期首商品棚卸高") => "年初の在庫",
            Some("期末商品棚卸高") => "年末の在庫",
            _ => &i.name,
        };
        let sign = if i.amount < 0 { "−" } else { "+" };
        Figure { sign: sign.into(), formal: formal(i, name), ..figure(name, i.amount.abs()) }
    };
    let (last, parts): (Vec<_>, Vec<_>) =
        p.goods.items.iter().partition(|i| i.line.as_deref() == Some("期末商品棚卸高"));
    let mut parts: Vec<Figure> = parts.into_iter().map(goods).collect();
    if p.uses_stock && (!closed || books.stock.is_some()) {
        // 0円でも、まだ入れていなくても、入れる欄を出す
        let amount = books.stock.map(|n| yen(n.yen())).unwrap_or_default();
        let blank = Figure { name: "年末の在庫".into(), sign: "−".into(), amount, ..Default::default() };
        let last = last.into_iter().map(goods).next();
        parts.push(Figure { edit: !closed, formal: "期末商品棚卸高".into(), ..last.unwrap_or(blank) });
    }
    data.set_goods_parts(list(parts));
    data.set_stock_error("".into());
    data.set_family(figure("専従者給与", p.family.amount));
    data.set_reserve(Figure { amount: yen(p.reserve.amount.abs()), ..figure("貸倒引当金", p.reserve.amount) });
    data.set_gain(figure("利益", books.profit));

    let b = books.balance_sheet(&app.places);
    data.set_assets(part("資産の部", &b.assets, holdings(&b.assets), 0));
    data.set_debts(part("負債の部", &b.debts, holdings(&b.debts), 0));
    let mut own = holdings(&b.capital);
    own.push(Holding {
        name: "今年の利益".into(),
        formal: "青色申告特別控除前の所得金額".into(),
        amount: yen(books.profit),
        ..Default::default()
    });
    data.set_capital(part("資本の部", &b.capital, own, books.profit));

    let next = ledger.next_to_close()?;
    let behind = next.filter(|y| books.provisional && *y < year).unwrap_or(0);
    data.set_behind(behind.into());
    let today = (app.today.year, app.today.month, app.today.day);
    data.set_late(today > (behind + 1, 3, 15));
    data.set_closed(closed);
    data.set_closable(next == Some(year) && year < app.today.year);

    let first = ledger.start_year()?.unwrap_or(app.today.year).min(app.today.year - 1);
    data.set_newest(app.today.year.into());
    data.set_oldest(first.into());
    data.set_blank(ledger.start_year()?.is_none());
    data.set_year(year.into());
    *app.auto.borrow_mut() = books.auto;
    Ok(())
}

/// 総勘定元帳。月を選んだら、その前までの残高を最初に出す
fn postings(app: &App, account: i32, month: i32) -> Vec<Posting> {
    let id = app.account_id(account);
    let Ok(rows) = app.ledger.borrow().postings(app.year.get(), id) else { return vec![] };
    let in_month = |p: &application::Posting| month_of(&p.date).map_or(0, i32::from);
    let mut list = vec![];
    if month > 1
        && let Some(before) = rows.iter().rfind(|p| in_month(p) < month)
    {
        list.push(Posting {
            summary: format!("{}月までの残高", month - 1).into(),
            balance: yen(before.balance),
            ..Default::default()
        });
    }
    list.extend(rows.into_iter().filter(|p| month == 0 || in_month(p) == month).map(|p| {
        let more = if p.others.len() > 1 { "ほか" } else { "" };
        Posting {
            no: p.no.map_or_else(|| -(p.auto.unwrap_or(0) as i32) - 1, |no| no as i32),
            date: day(&p.date),
            summary: p.summary.into(),
            other: format!("{}{more}", p.others.first().map_or("", |s| s)).into(),
            debit: amount(p.debit),
            credit: amount(p.credit),
            balance: yen(p.balance),
        }
    }));
    list
}

/// その科目の動きがある月
fn posting_months(app: &App, account: i32) -> BTreeSet<u8> {
    let rows = app.ledger.borrow().postings(app.year.get(), app.account_id(account)).unwrap_or_default();
    rows.iter().filter_map(|p| month_of(&p.date)).collect()
}

pub fn wire(app: &Rc<App>, data: &Data) {
    let a = app.clone();
    data.on_posting_months(move |account| {
        a.with(|_, data| {
            data.get_version();
        });
        list(posting_months(&a, account).into_iter().map(i32::from))
    });
    let a = app.clone();
    data.on_postings(move |account, month| {
        // 帳簿が変わったら作り直してもらう
        a.with(|_, data| {
            data.get_version();
        });
        list(postings(&a, account, month))
    });
    let a = app.clone();
    data.on_find_account(move |name| {
        a.with(|_, data| {
            data.get_version();
        });
        a.index_of(&name)
    });
    let a = app.clone();
    data.on_switch_year(move |year| {
        if !a.keep_typed() {
            return;
        }
        a.year.set(year as u16);
        super::mistake::forget(&a);
        a.with(|window, data| {
            window.set_selected(-1);
            window.set_adding(false);
            data.set_dirty(false);
            data.set_can_undo(false);
            data.set_entry_notice("".into());
        });
        a.reload(true);
    });
    let a = app.clone();
    data.on_set_stock(move |text| {
        set_stock(&a, &text);
    });
    let a = app.clone();
    data.on_type_stock(move |text, saved| {
        a.typing.replace((text != saved).then_some(Typing::Stock(text)));
    });
    let a = app.clone();
    data.on_ask_close(move |year| {
        if !a.keep_typed() {
            return;
        }
        a.with(|_, data| match remains(&a, data, year as u16) {
            Ok(()) => data.set_closing(year),
            Err(e) => data.set_fault(e.to_string().into()),
        });
    });
    let a = app.clone();
    data.on_close_year(move |year| {
        let closed = a.ledger.borrow_mut().close(year as u16);
        after(&a, closed);
    });
    let a = app.clone();
    data.on_ask_reopen(move || {
        let through = a.ledger.borrow().closed_through().ok().flatten().unwrap_or(0);
        let later: Vec<_> = (a.year.get() + 1..=through).map(|y| format!("{y}年")).collect();
        a.with(
            |_, data| {
                if later.is_empty() { data.invoke_reopen() } else { data.set_also_open(later.join("と").into()) }
            },
        );
    });
    let a = app.clone();
    data.on_reopen(move || {
        let opened = a.ledger.borrow_mut().reopen(a.year.get()).map(|_| ());
        after(&a, opened);
    });
    data.set_changes(ModelRc::default());
}

/// 年末の在庫を保存する。保存できたかを返す
pub fn set_stock(app: &App, text: &str) -> bool {
    app.typing.take();
    let saved = app.ledger.borrow_mut().set_stock(app.year.get(), text);
    let done = saved.is_ok();
    match saved {
        Ok(()) => app.refresh(),
        Err(e) => app.with(|_, data| data.set_stock_error(e.to_string().into())),
    }
    done
}

/// 締める年に残っている仕事を、確かめる窓に出す
pub fn remains(app: &App, data: &Data, year: u16) -> Result<()> {
    let ledger = app.ledger.borrow();
    let missing = super::missing::find(app, &ledger, year)?.missing;
    let row = |c: application::Change| Change {
        name: c.account.name.as_str().into(),
        before: yen(c.before),
        after: yen(c.after),
    };
    data.set_changes(list(ledger.closing_changes(year)?.into_iter().map(row)));
    data.set_stock_missing(ledger.stock_missing(year)?);
    data.set_last_missing(missing as i32);
    data.set_last_doubles(ledger.mistakes(year)?.doubles.len() as i32);
    data.set_last_waiting(super::review::left(app, year) as i32);
    Ok(())
}

fn after(app: &App, result: Result<()>) {
    super::mistake::forget(app);
    app.with(|window, _| {
        window.set_selected(-1);
        window.set_adding(false);
    });
    app.reload(true);
    if let Err(e) = result {
        app.with(|_, data| data.set_fault(e.to_string().into()));
    }
}
