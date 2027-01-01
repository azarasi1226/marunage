//! 二重登録。
use super::{App, Deed, day, list, tell, toast, yen};
use crate::ui::{AppWindow, Double as Row, MistakeData, Twin};
use application::{Booked, DoubleView};
use slint::ComponentHandle;
use std::rc::Rc;

fn row(view: &DoubleView) -> Row {
    let twin = |b: &Booked| Twin {
        date: day(&b.item.date.to_string()),
        name: (&b.item.summary).into(),
        accounts: (&view.accounts).into(),
        amount: yen(b.item.amount),
    };
    Row { entries: list(view.double.entries.iter().map(twin)) }
}

pub fn show(window: &AppWindow, doubles: &[DoubleView]) {
    window.global::<MistakeData>().set_doubles(list(doubles.iter().map(row)));
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<MistakeData>();
    let pick = |a: &App, i: i32| {
        let desk = a.mistake.borrow();
        desk.shown.doubles.get(i as usize).filter(|_| !desk.hurried()).map(|d| d.double.clone())
    };
    let a = app.clone();
    data.on_remove_double(move |i, n| {
        let Some(b) = pick(&a, i).and_then(|d| d.entries.into_iter().nth(n as usize)) else { return };
        let removed = a.ledger.borrow_mut().remove(b.no, b.rev, "二重登録");
        let text = |n| toast::with_rejected(format!("「{}」を消しました", b.item.summary), n);
        tell(&a, removed.map(|n| (text(n), Some(Deed::Removed(b.no)))));
    });
    let a = app.clone();
    data.on_keep_double(move |i| {
        let Some(double) = pick(&a, i) else { return };
        let kept = a.ledger.borrow_mut().keep_double(&double, true);
        let text = format!("{}件を除外しました", double.entries.len());
        tell(&a, kept.map(|()| (text, Some(Deed::KeptDouble(double, true)))));
    });
}
