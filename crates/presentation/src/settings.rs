//! 設定の、開始残高と家事按分。
use super::{App, Typing, list};
use crate::ui::{Data, Leg, Ratio};
use application::{Accent, Opening, Result, Theme, format_yen, read_yen};
use slint::{Model, ModelRc, VecModel};
use std::rc::Rc;

pub fn show(app: &App, data: &Data) -> Result<()> {
    let ledger = app.ledger.borrow();
    let saved = ledger.saved_opening()?;
    app.opening_rev.set(saved.rev);
    let mut items: Vec<Leg> = saved
        .items
        .iter()
        .map(|(id, amount)| Leg {
            account: app.index(*id),
            amount: read_yen(amount).map(super::yen).unwrap_or_default(),
        })
        .collect();
    if items.is_empty() {
        // よく使うものを並べておく。空のままなら保存しない
        let blank = |name| Leg { account: app.index_of(name), amount: "".into() };
        items = ["現金", "普通預金", "売掛金", "未払金"].map(blank).into_iter().filter(|l| l.account >= 0).collect();
    }
    let start = ledger.start_year()?.unwrap_or(app.year.get());
    data.set_opening_year(if saved.items.is_empty() { start } else { saved.year }.into());
    data.set_openings(ModelRc::new(VecModel::from(items)));
    data.set_opening_dirty(false);
    data.set_opening_error("".into());
    let ratio = |r: &application::Ratio| Ratio { account: app.index(r.0), percent: r.1.to_string().into() };
    data.set_ratios(ModelRc::new(VecModel::from_iter(ledger.ratios(app.year.get())?.iter().map(ratio))));
    data.set_ratio_error("".into());
    drop(ledger);
    capital(app, data);
    Ok(())
}

fn input(app: &App, data: &Data) -> Opening {
    let items = data.get_openings().iter().map(|l| (app.account_id(l.account), l.amount.to_string())).collect();
    Opening { rev: app.opening_rev.get(), year: data.get_opening_year() as u16, items }
}

/// 入力の途中でも、元入金を出しておく
fn capital(app: &App, data: &Data) {
    let sum = app.ledger.borrow().opening_capital(&input(app, data)).ok().flatten();
    data.set_opening_capital(sum.map(format_yen).unwrap_or_default().into());
}

pub fn wire(app: &Rc<App>, data: &Data) {
    let a = app.clone();
    data.on_set_theme(move |dark| {
        let saved = a.ledger.borrow_mut().set_theme(if dark { Theme::Dark } else { Theme::Light });
        if let Err(e) = saved {
            a.with(|_, data| data.set_fault(e.to_string().into()));
        }
    });
    let a = app.clone();
    data.on_set_accent(move |i| {
        let accent = Accent::ALL.get(i as usize).copied().unwrap_or_default();
        let saved = a.ledger.borrow_mut().set_accent(accent);
        if let Err(e) = saved {
            a.with(|_, data| data.set_fault(e.to_string().into()));
        }
    });
    let a = app.clone();
    data.on_type_opening(move |i, text| {
        a.with(|_, data| {
            let rows = data.get_openings();
            if let Some(leg) = rows.row_data(i as usize) {
                rows.set_row_data(i as usize, Leg { amount: text, ..leg });
            }
            data.set_opening_dirty(true);
            data.set_opening_error("".into());
            capital(&a, data);
        });
    });
    let a = app.clone();
    data.on_add_opening(move |account| {
        a.with(|_, data| {
            let rows = data.get_openings();
            if account >= 0 && !rows.iter().any(|l| l.account == account) {
                let mut rows: Vec<Leg> = rows.iter().collect();
                rows.push(Leg { account, amount: "".into() });
                data.set_openings(ModelRc::new(VecModel::from(rows)));
            }
        });
    });
    let a = app.clone();
    data.on_save_opening(move || {
        a.with(|_, data| {
            let saved = a.ledger.borrow_mut().set_opening(&input(&a, data));
            match saved {
                Ok(()) => a.reload(true),
                Err(e) => data.set_opening_error(e.to_string().into()),
            }
        });
    });
    let a = app.clone();
    data.on_add_ratio(move |account| {
        a.with(|_, data| {
            let rows = data.get_ratios();
            if account >= 0 && !rows.iter().any(|r| r.account == account) {
                let row = Ratio { account, percent: "".into() };
                data.set_ratios(list(rows.iter().chain([row]).collect::<Vec<_>>()));
            }
        });
    });
    let a = app.clone();
    data.on_set_ratio(move |account, text| {
        set_ratio(&a, account, &text);
    });
    let a = app.clone();
    data.on_type_ratio(move |account, text, saved| {
        a.typing.replace((text != saved).then_some(Typing::Ratio(account, text)));
    });
    let a = app.clone();
    data.on_keep_typed(move || {
        a.keep_typed();
    });
}

/// 保存できたかを返す
pub fn set_ratio(app: &App, account: i32, text: &str) -> bool {
    app.typing.take();
    // 何も入れずに離れたら、足すのをやめる
    let saved = if text.trim().is_empty() {
        Ok(())
    } else {
        app.ledger.borrow_mut().set_ratio(app.year.get(), app.account_id(account), text)
    };
    let done = saved.is_ok();
    match saved {
        Ok(()) => app.reload(true),
        Err(e) => app.with(|_, data| data.set_ratio_error(e.to_string().into())),
    }
    done
}
