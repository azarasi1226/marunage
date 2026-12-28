//! 設定のバックアップと、ソフトを閉じるときの自動の保存。
use super::{App, list};
use crate::ui::{Backup, Data};
use application::Result;
use slint::{CloseRequestResponse, ComponentHandle};
use std::rc::Rc;

pub fn show(app: &App, data: &Data) {
    let ledger = app.ledger.borrow();
    data.set_backup_folder(ledger.backup_folder().unwrap_or_default().display().to_string().into());
    // 保存先のUSBメモリーを抜いていても、ほかの画面は使えるようにする
    let (backups, error) = match ledger.backups() {
        Ok(backups) => (backups, String::new()),
        Err(e) => (vec![], e.to_string()),
    };
    let row = |b: &application::Backup| Backup { made: b.made_at.get(..16).unwrap_or(&b.made_at).into(), auto: b.auto };
    data.set_backups(list(backups.iter().map(row)));
    data.set_backup_error(error.into());
    *app.backups.borrow_mut() = backups;
}

fn finish(app: &App, result: Result<()>) {
    app.with(|_, data| {
        show(app, data);
        if let Err(e) = result {
            data.set_backup_error(e.to_string().into());
        }
    });
}

pub fn wire(app: &Rc<App>, data: &Data) {
    let a = app.clone();
    data.on_save_backup(move || {
        let saved = a.ledger.borrow().save_backup();
        finish(&a, saved);
    });
    let a = app.clone();
    data.on_choose_backup_folder(move || {
        let now = a.ledger.borrow().backup_folder().unwrap_or_default();
        let Some(window) = a.window.upgrade() else { return };
        // 選び終わるまで、後ろの窓を押せないようにする
        let dialog = rfd::FileDialog::new().set_parent(&window.window().window_handle()).set_directory(now);
        if let Some(folder) = dialog.pick_folder() {
            let set = a.ledger.borrow_mut().set_backup_folder(&folder);
            finish(&a, set);
        }
    });
    let a = app.clone();
    data.on_restore_backup(move |i| {
        let Some(backup) = a.backups.borrow().get(i as usize).cloned() else { return };
        let restored = a.ledger.borrow_mut().restore_backup(&backup);
        if restored.is_ok() {
            a.with(|window, data| {
                window.set_selected(-1);
                window.set_adding(false);
                data.set_dirty(false);
                data.set_can_undo(false);
                data.set_entry_notice("".into());
            });
            a.reload(true);
        }
        finish(&a, restored);
    });
    let Some(window) = app.window.upgrade() else { return };
    let a = app.clone();
    let mut warned = false;
    window.window().on_close_requested(move || {
        match a.ledger.borrow().auto_backup() {
            // 保存できなくても、2回目には閉じられるようにする
            Err(e) if !warned => {
                warned = true;
                let text = format!("自動のバックアップができませんでした({e})。もう一度閉じると、このまま終わります");
                a.with(|_, data| data.set_fault(text.into()));
                CloseRequestResponse::KeepWindowShown
            }
            _ => CloseRequestResponse::HideWindow,
        }
    });
}
