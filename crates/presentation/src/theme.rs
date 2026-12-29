//! 設定の、配色。
use super::App;
use crate::ui::{AppWindow, ThemeData};
use application::{Accent, Result, Theme};
use slint::ComponentHandle;
use std::rc::Rc;

/// 前に選んだ配色で始める
pub fn start(app: &App, window: &AppWindow) -> Result<()> {
    let ledger = app.ledger.borrow();
    if let Some(theme) = ledger.saved_theme()? {
        window.set_theme(if theme == Theme::Dark { 2 } else { 1 });
    }
    let accent = ledger.saved_accent()?;
    window.set_accent(Accent::ALL.iter().position(|a| *a == accent).unwrap_or(0) as i32);
    Ok(())
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<ThemeData>();
    let a = app.clone();
    data.on_set_theme(move |dark| {
        let saved = a.ledger.borrow_mut().set_theme(if dark { Theme::Dark } else { Theme::Light });
        if let Err(e) = saved {
            a.fault(e);
        }
    });
    let a = app.clone();
    data.on_set_accent(move |i| {
        let accent = Accent::ALL.get(i as usize).copied().unwrap_or_default();
        let saved = a.ledger.borrow_mut().set_accent(accent);
        if let Err(e) = saved {
            a.fault(e);
        }
    });
}
