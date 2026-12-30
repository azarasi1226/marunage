//! 設定の、家事按分。
use super::{App, list};
use crate::ui::{AppWindow, Ratio, RatioData, YearData};
use application::{Result, is_closed};
use slint::{ComponentHandle, Model, SharedString};
use std::rc::Rc;

#[derive(Default)]
pub struct Desk {
    /// 設定の中で選んだ年。左のメニューの年は変えない
    year: u16,
    /// 打っている途中の、画面での科目の番号と割合
    typing: Option<(i32, SharedString)>,
}

pub fn show(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<RatioData>();
    let seen = window.global::<YearData>();
    let years = seen.get_oldest() as u16..=seen.get_newest() as u16;
    let picked = app.ratio.borrow().year;
    let year = if years.contains(&picked) { picked } else { app.year.get() };
    app.ratio.borrow_mut().year = year;
    let ledger = app.ledger.borrow();
    data.set_year(year.into());
    data.set_at(i32::from(*years.end()) - i32::from(year));
    data.set_years(list(years.rev().map(|y| format!("{y}年").into())));
    data.set_closed(is_closed(ledger.closed_through()?, year));
    let ratio = |r: &application::Ratio| Ratio { account: app.index(r.0), percent: r.1.to_string().into() };
    data.set_rows(list(ledger.ratios(year)?.iter().map(ratio)));
    data.set_error("".into());
    Ok(())
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<RatioData>();
    let a = app.clone();
    data.on_start(move |year| turn(&a, year as u16));
    let a = app.clone();
    data.on_pick(move |i| {
        // 打った割合は、打ったときの年に保存する
        if keep_typed(&a) {
            a.with(|window| turn(&a, (window.global::<YearData>().get_newest() - i) as u16));
        }
    });
    let a = app.clone();
    data.on_add(move |account| {
        a.with(|window| {
            let data = window.global::<RatioData>();
            let rows = data.get_rows();
            if account >= 0 && !rows.iter().any(|r| r.account == account) {
                let row = Ratio { account, percent: "".into() };
                data.set_rows(list(rows.iter().chain([row]).collect::<Vec<_>>()));
            }
        });
    });
    let a = app.clone();
    data.on_set(move |account, text| {
        set(&a, account, &text);
    });
    let a = app.clone();
    data.on_type(move |account, text, saved| {
        a.ratio.borrow_mut().typing = (text != saved).then_some((account, text));
    });
}

fn turn(app: &App, year: u16) {
    app.ratio.borrow_mut().year = year;
    app.redraw(show);
}

/// 打った割合が残っていれば保存する。保存できなければ `false`
pub fn keep_typed(app: &App) -> bool {
    let typed = app.ratio.borrow_mut().typing.take();
    typed.is_none_or(|(account, text)| set(app, account, &text))
}

/// 保存できたかを返す
fn set(app: &App, account: i32, text: &str) -> bool {
    app.ratio.borrow_mut().typing = None;
    // 何も入れずに離れたら、足すのをやめる
    let saved = if text.trim().is_empty() {
        Ok(())
    } else {
        let year = app.ratio.borrow().year;
        app.chosen(account).and_then(|id| app.ledger.borrow_mut().set_ratio(year, id, text))
    };
    let done = saved.is_ok();
    match saved {
        Ok(()) => app.reload(true),
        Err(e) => app.with(|window| window.global::<RatioData>().set_error(e.to_string().into())),
    }
    done
}
