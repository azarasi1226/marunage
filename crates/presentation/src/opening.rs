//! 設定の、開始残高。
use super::{App, list, year, yen};
use crate::ui::{AppWindow, Leg, OpeningData};
use application::{AccountId, Opening, OpeningBalance, Result, Rev, format_yen, read_yen};
use slint::{ComponentHandle, Model};
use std::rc::Rc;

#[derive(Default)]
pub struct Desk {
    /// 見ている版
    rev: Option<Rev>,
    /// 選べる年。新しい順
    years: Vec<u16>,
}

pub fn show(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<OpeningData>();
    let ledger = app.ledger.borrow();
    let saved = ledger.saved_opening()?;
    app.opening.borrow_mut().rev = saved.rev;
    let leg = |(id, amount): &(Option<AccountId>, String)| Leg {
        account: app.index(*id),
        amount: read_yen(amount).map(yen).unwrap_or_default(),
    };
    let mut rows: Vec<Leg> = saved.items.iter().map(leg).collect();
    let locked = ledger.closed_through()?.is_some();
    if rows.is_empty() && !locked {
        // よく使うものを並べておく。空のままなら保存しない
        let blank = |standard| Leg { account: app.index_of(standard), amount: "".into() };
        rows = OpeningBalance::USUAL.map(blank).into_iter().filter(|l| l.account >= 0).collect();
    }
    let start = ledger.start_year()?.unwrap_or(app.year.get());
    let year = if saved.items.is_empty() { start } else { saved.year };
    let years = ledger.start_choices(app.today)?;
    data.set_years(list(years.iter().map(|y| format!("{y}年").into())));
    data.set_at(years.iter().position(|y| *y == year).map_or(-1, |i| i as i32));
    app.opening.borrow_mut().years = years;
    data.set_year(year.into());
    data.set_rows(list(rows));
    data.set_locked(locked);
    data.set_dirty(false);
    data.set_error("".into());
    drop(ledger);
    capital(app, &data);
    Ok(())
}

/// 直したままか
pub fn held(window: &AppWindow) -> bool {
    window.global::<OpeningData>().get_dirty()
}

fn input(app: &App, data: &OpeningData) -> Opening {
    let items = data.get_rows().iter().map(|l| (app.account_id(l.account), l.amount.to_string())).collect();
    Opening { rev: app.opening.borrow().rev, year: data.get_year() as u16, items }
}

/// 入力の途中でも、元入金を出しておく
fn capital(app: &App, data: &OpeningData) {
    let sum = app.ledger.borrow().opening_capital(&input(app, data)).ok().flatten();
    data.set_capital(sum.map(format_yen).unwrap_or_default().into());
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<OpeningData>();
    let a = app.clone();
    data.on_type(move |i, text| {
        a.with(|window| {
            let data = window.global::<OpeningData>();
            let rows = data.get_rows();
            if let Some(leg) = rows.row_data(i as usize) {
                rows.set_row_data(i as usize, Leg { amount: text, ..leg });
            }
            data.set_dirty(true);
            data.set_error("".into());
            capital(&a, &data);
        });
    });
    let a = app.clone();
    data.on_pick(move |i| {
        a.with(|window| {
            let data = window.global::<OpeningData>();
            let Some(year) = a.opening.borrow().years.get(i as usize).copied() else { return };
            if data.get_year() == i32::from(year) {
                return;
            }
            // 前の年の金額が、選んだ年の残高として残らないようにする
            let blank = |l: Leg| Leg { amount: "".into(), ..l };
            data.set_rows(list(data.get_rows().iter().map(blank).collect::<Vec<_>>()));
            data.set_year(year.into());
            data.set_at(i);
            data.set_dirty(true);
            data.set_error("".into());
            capital(&a, &data);
        });
    });
    let a = app.clone();
    data.on_add(move |account| {
        a.with(|window| {
            let data = window.global::<OpeningData>();
            let rows = data.get_rows();
            if account >= 0 && !rows.iter().any(|l| l.account == account) {
                let row = Leg { account, amount: "".into() };
                data.set_rows(list(rows.iter().chain([row]).collect::<Vec<_>>()));
            }
        });
    });
    let a = app.clone();
    data.on_cancel(move || {
        a.with(|window| {
            if let Err(e) = show(&a, window) {
                a.fault(e);
            }
        });
    });
    let a = app.clone();
    data.on_save(move || {
        a.with(|window| {
            let data = window.global::<OpeningData>();
            let saved = a.ledger.borrow_mut().set_opening(&input(&a, &data));
            match saved {
                Ok(()) => {
                    // 使い始めより前の年を見ていたら、使い始めの年に移る
                    let start = data.get_year() as u16;
                    if a.year.get() < start { year::turn(&a, start) } else { a.reload(true) }
                }
                Err(e) => data.set_error(e.to_string().into()),
            }
        });
    });
}
