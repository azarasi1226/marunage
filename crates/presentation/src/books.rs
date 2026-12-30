//! 帳簿と決算書。
use super::{App, day, journal, list, yen};
use crate::ui::{self, AppWindow, BooksData, Figure, Holding, Posting};
use application::{Books, Item, Part, Place, Result, Section, Standard, month_of};
use slint::{ComponentHandle, SharedString};
use std::{collections::BTreeSet, rc::Rc};

pub struct Desk {
    /// いまの年の集計
    pub now: Books,
    /// 打っている途中の、年末の在庫
    typing: Option<SharedString>,
}

impl Desk {
    pub fn new(now: Books) -> Self {
        Self { now, typing: None }
    }
}

fn amount(n: i64) -> SharedString {
    if n == 0 { "".into() } else { yen(n) }
}

fn figure(name: &str, n: i64) -> Figure {
    Figure { name: name.into(), amount: yen(n), value: n as f32, account: -1, ..Default::default() }
}

/// 用紙での名前。画面の名前と同じなら出さない
fn formal(item: &Item, name: &str) -> SharedString {
    item.place.name().filter(|l| *l != name).unwrap_or_default().into()
}

fn part(part: Part, s: &Section, rows: Vec<Holding>, more: i64) -> ui::Part {
    ui::Part { name: part.name().into(), opening: yen(s.opening), amount: yen(s.amount + more), rows: list(rows) }
}

fn holdings(app: &App, s: &Section) -> Vec<Holding> {
    let row = |i: &Item| Holding {
        account: app.index(i.account_id),
        name: (&i.name).into(),
        formal: formal(i, &i.name),
        opening: amount(i.opening),
        amount: yen(i.amount),
    };
    s.items.iter().map(row).collect()
}

pub fn show(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<BooksData>();
    let books = &app.books.borrow().now;
    let p = books.profit_statement();
    data.set_ledger(app.index_of(Standard::Savings));
    data.set_sales(Figure { account: app.index_of(Standard::Sales), ..figure("売上", p.sales.amount) });
    data.set_cost(figure("経費", p.costs.amount));
    let cost =
        |i: &Item| Figure { account: app.index(i.account_id), formal: formal(i, &i.name), ..figure(&i.name, i.amount) };
    data.set_costs(list(p.costs.items.iter().map(cost)));
    // 在庫のほうが多いと、引かずに足すことになる
    data.set_goods(Figure { amount: yen(p.goods.amount.abs()), ..figure("売上原価", p.goods.amount) });
    data.set_uses_stock(p.uses_stock);
    let closed = app.closed()?;
    let goods = |i: &Item| {
        // 在庫の2行は自動の計算なので、押せなくてよい
        let (name, account) = match i.place {
            Place::OpeningStock => ("年初の在庫", -1),
            Place::ClosingStock => ("年末の在庫", -1),
            _ => (i.name.as_str(), app.index(i.account_id)),
        };
        let sign = if i.amount < 0 { "−" } else { "+" };
        Figure { account, sign: sign.into(), formal: formal(i, name), ..figure(name, i.amount.abs()) }
    };
    let (last, parts): (Vec<_>, Vec<_>) = p.goods.items.iter().partition(|i| i.place == Place::ClosingStock);
    let mut parts: Vec<Figure> = parts.into_iter().map(goods).collect();
    if p.uses_stock && (!closed || books.stock.is_some()) {
        // 0円でも、まだ入れていなくても、入れる欄を出す
        let amount = books.stock.map(|n| yen(n.yen())).unwrap_or_default();
        let blank =
            Figure { name: "年末の在庫".into(), sign: "−".into(), amount, account: -1, ..Default::default() };
        let last = last.into_iter().map(goods).next();
        parts.push(Figure { edit: !closed, formal: Standard::ClosingStock.name().into(), ..last.unwrap_or(blank) });
    }
    data.set_goods_parts(list(parts));
    data.set_stock_error("".into());
    let family = Standard::Family;
    data.set_family(Figure { account: app.index_of(family), ..figure(family.name(), p.family.amount) });
    let reserve = Standard::Reserve;
    data.set_reserve(Figure {
        account: app.index_of(reserve),
        amount: yen(p.reserve.amount.abs()),
        ..figure(reserve.name(), p.reserve.amount)
    });
    data.set_gain(figure("利益", books.profit));

    let b = books.balance_sheet();
    data.set_assets(part(Part::Assets, &b.assets, holdings(app, &b.assets), 0));
    data.set_debts(part(Part::Debts, &b.debts, holdings(app, &b.debts), 0));
    let mut own = holdings(app, &b.capital);
    own.push(Holding {
        account: -1,
        name: "今年の利益".into(),
        formal: "青色申告特別控除前の所得金額".into(),
        amount: yen(books.profit),
        ..Default::default()
    });
    data.set_capital(part(Part::Capital, &b.capital, own, books.profit));
    Ok(())
}

fn rows(app: &App, account: i32) -> Result<Vec<application::Posting>> {
    app.ledger.borrow().postings(app.year.get(), app.chosen(account)?)
}

/// 総勘定元帳。月を選んだら、その前までの残高を最初に出す
fn postings(app: &App, account: i32, month: i32) -> Vec<Posting> {
    let Ok(rows) = rows(app, account) else { return vec![] };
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
            no: p.no.map_or_else(|| journal::auto_no(p.auto.unwrap_or(0)), journal::entry_no),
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
    let rows = rows(app, account).unwrap_or_default();
    rows.iter().filter_map(|p| month_of(&p.date)).collect()
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<BooksData>();
    let a = app.clone();
    data.on_posting_months(move |account| {
        a.watch();
        list(posting_months(&a, account).into_iter().map(i32::from))
    });
    let a = app.clone();
    data.on_postings(move |account, month| {
        a.watch();
        list(postings(&a, account, month))
    });
    let a = app.clone();
    data.on_set_stock(move |text| {
        set_stock(&a, &text);
    });
    let a = app.clone();
    data.on_type_stock(move |text, saved| {
        a.books.borrow_mut().typing = (text != saved).then_some(text);
    });
}

/// 打った在庫が残っていれば保存する。保存できなければ `false`
pub fn keep_typed(app: &App) -> bool {
    let typed = app.books.borrow_mut().typing.take();
    typed.is_none_or(|text| set_stock(app, &text))
}

/// 年末の在庫を保存する。保存できたかを返す
fn set_stock(app: &App, text: &str) -> bool {
    app.books.borrow_mut().typing = None;
    let saved = app.ledger.borrow_mut().set_stock(app.year.get(), text);
    let done = saved.is_ok();
    match saved {
        Ok(()) => app.refresh(),
        Err(e) => app.with(|window| window.global::<BooksData>().set_stock_error(e.to_string().into())),
    }
    done
}
