//! できたことの短い知らせと、「元に戻す」。
use super::App;
use crate::ui::{AppWindow, ToastData};
use application::Result;
use slint::ComponentHandle;
use std::rc::Rc;

/// 直前にしたことを元に戻す
pub type Undo = Box<dyn FnOnce(&App) -> Result<()>>;

#[derive(Default)]
pub struct Desk {
    undo: Option<Undo>,
}

/// 知らせる。`undo` があれば「元に戻す」も出す。前の知らせは消える
pub fn show(app: &App, text: &str, undo: Option<Undo>) {
    app.with(|window| window.global::<ToastData>().invoke_show(text.into(), undo.is_some()));
    app.toast.borrow_mut().undo = undo;
}

/// 仕訳が変わったので却下した下書きがあれば、それも知らせる
pub fn with_rejected(text: String, rejected: usize) -> String {
    if rejected == 0 { text } else { format!("{text}。下書き{rejected}件を却下しました") }
}

/// 年を切り替えたときなど、もう戻せなくなったら消す
pub fn hide(app: &App) {
    app.with(|window| window.global::<ToastData>().invoke_hide());
    app.toast.borrow_mut().undo = None;
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let a = app.clone();
    window.global::<ToastData>().on_undo(move || {
        let Some(undo) = a.toast.borrow_mut().undo.take() else { return };
        let undone = undo(&a);
        a.refresh();
        match undone {
            Ok(()) => show(&a, "元に戻しました", None),
            Err(e) => {
                hide(&a);
                a.fault(e);
            }
        }
    });
}
