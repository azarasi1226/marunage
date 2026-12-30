//! 年の切り替えと締め。
use super::{App, journal, list, mistake, yen};
use crate::ui::{AppWindow, Change, Page, YearData};
use application::Result;
use slint::ComponentHandle;
use std::rc::Rc;

pub fn show(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<YearData>();
    let (ledger, year, today) = (app.ledger.borrow(), app.year.get(), app.today);
    let next = ledger.next_to_close()?;
    let behind = next.filter(|y| app.books.borrow().now.provisional && *y < year).unwrap_or(0);
    data.set_behind(behind.into());
    data.set_late((today.year(), today.month(), today.day()) > (behind + 1, 3, 15));
    data.set_closed(app.closed()?);
    let closable = year < today.year() && next.is_some_and(|y| y <= year);
    data.set_closable(closable);
    // 締める画面に出すこと
    let row = |c: application::Change| Change {
        name: c.account.name.as_str().into(),
        before: yen(c.before),
        after: yen(c.after),
    };
    let changes = if closable { ledger.closing_changes(year)? } else { vec![] };
    data.set_changes(list(changes.into_iter().map(row)));
    data.set_stock_missing(closable && ledger.stock_missing(year)?);
    let first = ledger.start_year()?.unwrap_or(today.year()).min(today.year() - 1);
    data.set_newest(today.year().into());
    data.set_oldest(first.into());
    data.set_year(year.into());
    Ok(())
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<YearData>();
    let a = app.clone();
    data.on_switch_year(move |year| {
        if a.can_leave() {
            turn(&a, year as u16);
        }
    });
    let a = app.clone();
    data.on_ask_close(move |year| {
        if !a.can_leave() {
            return;
        }
        if a.year.get() != year as u16 {
            turn(&a, year as u16);
        }
        a.with(|window| window.set_page(Page::Closing));
    });
    let a = app.clone();
    data.on_close_year(move |year| {
        let closed = a.ledger.borrow_mut().close(year as u16, a.today);
        after(&a, closed);
    });
    let a = app.clone();
    data.on_ask_reopen(move || {
        let through = a.ledger.borrow().closed_through().ok().flatten().unwrap_or(0);
        let later: Vec<_> = (a.year.get() + 1..=through).map(|y| format!("{y}年")).collect();
        a.with(|window| {
            let data = window.global::<YearData>();
            if later.is_empty() { data.invoke_reopen() } else { data.set_also_open(later.join("と").into()) }
        });
    });
    let a = app.clone();
    data.on_reopen(move || {
        let opened = a.ledger.borrow_mut().reopen(a.year.get()).map(|_| ());
        after(&a, opened);
    });
}

/// 年を切り替える。書きかけの欄がないことは、先に確かめておく
pub fn turn(app: &App, year: u16) {
    app.year.set(year);
    start_over(app);
}

/// 途中のものを閉じて、いまの年を読み直す
fn start_over(app: &App) {
    mistake::forget(app);
    journal::leave(app);
    app.reload(true);
}

fn after(app: &App, result: Result<()>) {
    start_over(app);
    if let Err(e) = result {
        app.fault(e);
    }
}
