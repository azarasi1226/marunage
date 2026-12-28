//! ミスチェックの、抜け漏れ。
use super::{App, day, list, yen};
use crate::ui::{Data, Rule};
use application::{Date, Ledger, Month, MonthState, Recurring, RecurringView, Recurrings, Result};
use slint::SharedString;
use std::{cmp::Ordering, rc::Rc};

/// その年の、決まって来るものと抜け
pub fn find(app: &App, ledger: &Ledger, year: u16) -> Result<Recurrings> {
    let t = &app.today;
    ledger.recurrings(year, Date::new(t.year, t.month, t.day)?)
}

fn row(r: &RecurringView) -> Rule {
    let state = |s| match s {
        MonthState::Came => 1,
        MonthState::Waiting => 2,
        MonthState::Missing => 3,
        MonthState::Blank => 4,
        MonthState::Excused => 5,
    };
    Rule {
        name: (&r.item.name).into(),
        accounts: (&r.accounts).into(),
        amount: yen(r.item.last.amount),
        steady: r.item.steady,
        months: list(r.months.iter().map(|m| state(m.state))),
        dates: list(r.months.iter().map(|m| day(&m.date.to_string()))),
    }
}

pub fn show(app: &App, data: &Data) -> Result<()> {
    let all = find(app, &app.ledger.borrow(), app.year.get())?;
    data.set_missing(all.missing as i32);
    let t = &app.today;
    data.set_begun_months(match app.year.get().cmp(&t.year) {
        Ordering::Less => 12,
        Ordering::Equal => t.month.into(),
        Ordering::Greater => 0,
    });
    data.set_rules(list(all.items.iter().map(row)));
    *app.recurrings.borrow_mut() = all.items;
    Ok(())
}

/// 押された行と月
fn at(app: &App, row: i32, month: i32) -> Option<(Recurring, Month)> {
    let all = app.recurrings.borrow();
    let r = all.get(usize::try_from(row).ok()?)?;
    Some((r.item.clone(), r.months.get(usize::try_from(month).ok()?)?.month))
}

pub fn wire(app: &Rc<App>, data: &Data) {
    let a = app.clone();
    data.on_fill_month(move |row, month, date, amount| {
        let Some((item, _)) = at(&a, row, month) else { return SharedString::default() };
        let filled = a.ledger.borrow_mut().fill_month(&item, a.year.get(), &date, &amount);
        if filled.is_ok() {
            a.refresh();
        }
        filled.err().map(|e| e.to_string()).unwrap_or_default().into()
    });
    let decide = |f: fn(&mut Ledger, &Recurring, Month) -> Result<()>| {
        let a = app.clone();
        move |row, month| {
            let Some((item, month)) = at(&a, row, month) else { return };
            let done = f(&mut a.ledger.borrow_mut(), &item, month);
            match done {
                Ok(()) => a.refresh(),
                Err(e) => a.with(|_, data| data.set_fault(e.to_string().into())),
            }
        }
    };
    data.on_skip_month(decide(Ledger::skip_month));
    data.on_stop_rule(decide(Ledger::stop_watching));
    data.on_resume_rule(decide(Ledger::resume_watching));
}
