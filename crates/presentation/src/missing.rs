//! ミスチェックの、抜け漏れ。
use super::{
    App, day, list,
    mistake::{Deed, tell},
    yen,
};
use crate::ui::{Data, Entry, Leg, Rule};
use application::{Date, Ledger, Month, MonthState, Recurring, RecurringView, Recurrings, Result};
use slint::SharedString;
use std::{cell::RefCell, cmp::Ordering, rc::Rc};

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
    *app.recurrings.borrow_mut() = all;
    Ok(())
}

/// 押された行と月
fn at(app: &App, row: i32, month: i32) -> Option<(Recurring, Month)> {
    let all = app.recurrings.borrow();
    let r = all.items.get(usize::try_from(row).ok()?)?;
    Some((r.item.clone(), r.months.get(usize::try_from(month).ok()?)?.month))
}

/// 仕訳の画面の入力欄に、日付、摘要、科目を入れておく。金額は、いつも同じときだけ入れる
fn prepare(app: &App, item: &Recurring, month: Month) -> Result<()> {
    let date = day(&item.date(month)?.to_string());
    let side = |ids: &[i64]| {
        // 科目が分かれていると、いくらずつかは分からない
        let amount = if item.steady && ids.len() == 1 { yen(item.last.amount) } else { SharedString::default() };
        list(ids.iter().map(|id| Leg { account: app.index(*id), amount: amount.clone() }).collect::<Vec<_>>())
    };
    app.with(|_, data| {
        data.invoke_open_entry(Entry::default());
        data.set_entry(Entry {
            date,
            summary: item.summary(month).into(),
            partner: (&item.last.partner).into(),
            ..Default::default()
        });
        data.set_debits(side(&item.last.debits));
        data.set_credits(side(&item.last.credits));
        data.set_amount_first(true);
        data.set_dirty(true);
    });
    Ok(())
}

pub fn wire(app: &Rc<App>, data: &Data) {
    let going = Rc::new(RefCell::new(None));
    let (a, go) = (app.clone(), going.clone());
    data.on_enter_month(move |row, month| {
        let Some((item, month)) = at(&a, row, month) else { return };
        if let Err(e) = prepare(&a, &item, month) {
            a.with(|_, data| data.set_entry_error(e.to_string().into()));
        }
        *go.borrow_mut() = Some((item.name, month));
    });
    let a = app.clone();
    data.on_month_entered(move || {
        let Some((name, month)) = going.borrow_mut().take() else { return };
        a.with(|_, data| data.set_entry_notice("".into()));
        let text = format!("「{name}」の{}月分を帳簿に入れました", month.number());
        tell(&a, Ok((text, Some(Deed::Filled(a.entered.get())))));
    });
    let skip = |skip: bool, words: &'static str| {
        let a = app.clone();
        move |row, month| {
            let Some((item, month)) = at(&a, row, month) else { return };
            let done = a.ledger.borrow_mut().skip_month(&item, month, skip);
            let text = format!("「{}」の{}月{words}", item.name, month.number());
            tell(&a, done.map(|()| (text, Some(Deed::Skipped(item, month, skip)))));
        }
    };
    data.on_skip_month(skip(true, "は、なしにしました"));
    data.on_resume_month(skip(false, "を、抜けに戻しました"));
    let a = app.clone();
    data.on_hide_rule(move |row| {
        let Some((item, _)) = at(&a, row, 0) else { return };
        let done = a.ledger.borrow_mut().hide_item(&item.key, true);
        tell(&a, done.map(|()| (format!("「{}」は、もう出しません", item.name), Some(Deed::Hidden(item.key, true)))));
    });
}
