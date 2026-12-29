//! 表記ゆれ。
use super::{App, Deed, Told, list, tell};
use crate::ui::{AppWindow, MistakeData, Typo as Row};
use application::{Ledger, Typo, TypoView};
use slint::ComponentHandle;
use std::rc::Rc;

fn row(view: &TypoView) -> Row {
    let [head, was, now, tail] = view.parts.each_ref().map(Into::into);
    Row { head, was, now, tail, few: view.typo.entries.len() as i32, many: view.typo.often as i32 }
}

pub fn show(window: &AppWindow, typos: &[TypoView]) {
    window.global::<MistakeData>().set_typos(list(typos.iter().map(row)));
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<MistakeData>();
    let on = |f: fn(&mut Ledger, Typo) -> Told| {
        let a = app.clone();
        move |i| {
            let desk = a.mistake.borrow();
            let found = desk.shown.typos.get(i as usize).filter(|_| !desk.hurried()).map(|t| t.typo.clone());
            drop(desk);
            let Some(typo) = found else { return };
            let done = f(&mut a.ledger.borrow_mut(), typo);
            tell(&a, done);
        }
    };
    data.on_align_typo(on(|ledger, typo| {
        ledger.align_typo(&typo)?;
        Ok((format!("{}件を「{}」にそろえました", typo.entries.len(), typo.right), Some(Deed::Aligned(typo))))
    }));
    data.on_keep_typo(on(|ledger, typo| {
        ledger.keep_typo(&typo, true)?;
        Ok((format!("「{}」と「{}」を除外しました", typo.name, typo.right), Some(Deed::KeptTypo(typo, true))))
    }));
}
