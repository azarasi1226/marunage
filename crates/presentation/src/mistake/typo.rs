//! 表記ゆれ。
use super::{App, Deed, Told, list, tell, toast};
use crate::ui::{AppWindow, MistakeData, Typo as Row};
use application::{Ledger, Typo};
use slint::ComponentHandle;
use std::rc::Rc;

fn row(typo: &Typo) -> Row {
    let [head, was, now, tail] = typo.parts().each_ref().map(Into::into);
    Row { head, was, now, tail, few: typo.entries.len() as i32, many: typo.often as i32 }
}

pub fn show(window: &AppWindow, typos: &[Typo]) {
    window.global::<MistakeData>().set_typos(list(typos.iter().map(row)));
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<MistakeData>();
    let on = |f: fn(&mut Ledger, Typo) -> Told| {
        let a = app.clone();
        move |i| {
            let desk = a.mistake.borrow();
            let found = desk.shown.typos.get(i as usize).filter(|_| !desk.hurried()).cloned();
            drop(desk);
            let Some(typo) = found else { return };
            let done = f(&mut a.ledger.borrow_mut(), typo);
            tell(&a, done);
        }
    };
    data.on_align_typo(on(|ledger, typo| {
        let rejected = ledger.align_typo(&typo)?;
        let text = format!("{}件を「{}」にそろえました", typo.entries.len(), typo.right);
        Ok((toast::with_rejected(text, rejected), Some(Deed::Aligned(typo))))
    }));
    data.on_keep_typo(on(|ledger, typo| {
        ledger.keep_typo(&typo, true)?;
        Ok((format!("「{}」と「{}」を除外しました", typo.name, typo.right), Some(Deed::KeptTypo(typo, true))))
    }));
}
