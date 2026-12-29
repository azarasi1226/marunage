//! 設定のバックアップと、ソフトを閉じるときの自動の保存。
use super::{App, list};
use crate::ui::{AppWindow, Backup, BackupData};
use application::Result;
use slint::{CloseRequestResponse, ComponentHandle};
use std::rc::Rc;

#[derive(Default)]
pub struct Desk {
    /// 一覧に出しているもの
    shown: Vec<application::Backup>,
}

pub fn show(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<BackupData>();
    let ledger = app.ledger.borrow();
    data.set_folder(ledger.backup_folder().unwrap_or_default().display().to_string().into());
    // 保存先のUSBメモリーを抜いていても、ほかの画面は使えるようにする
    let (backups, error) = match ledger.backups() {
        Ok(backups) => (backups, String::new()),
        Err(e) => (vec![], e.to_string()),
    };
    let row = |b: &application::Backup| Backup { made: b.made_at.get(..16).unwrap_or(&b.made_at).into(), auto: b.auto };
    data.set_backups(list(backups.iter().map(row)));
    data.set_error(error.into());
    app.backup.borrow_mut().shown = backups;
    Ok(())
}

fn finish(app: &App, result: Result<()>) {
    app.with(|window| {
        if let Err(e) = show(app, window).and(result) {
            window.global::<BackupData>().set_error(e.to_string().into());
        }
    });
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<BackupData>();
    let a = app.clone();
    data.on_save(move || {
        let saved = a.ledger.borrow().save_backup();
        finish(&a, saved);
    });
    let a = app.clone();
    data.on_choose_folder(move || {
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
    data.on_restore(move |i| {
        let Some(backup) = a.backup.borrow().shown.get(i as usize).cloned() else { return };
        let restored = a.ledger.borrow_mut().restore_backup(&backup);
        if restored.is_ok() {
            super::journal::leave(&a);
            a.reload(true);
        }
        finish(&a, restored);
    });
    let a = app.clone();
    let mut warned = false;
    window.window().on_close_requested(move || {
        if !a.can_quit() {
            return CloseRequestResponse::KeepWindowShown;
        }
        match a.ledger.borrow().auto_backup() {
            // 保存できなくても、2回目には閉じられるようにする
            Err(e) if !warned => {
                warned = true;
                let text = format!("自動のバックアップができませんでした({e})。もう一度閉じると、このまま終わります");
                a.fault(text);
                CloseRequestResponse::KeepWindowShown
            }
            _ => CloseRequestResponse::HideWindow,
        }
    });
}
