//! 設定のバックアップと、自動の保存。
use super::{App, list};
use crate::ui::{AppWindow, Backup, BackupData, Glance};
use application::Result;
use slint::{CloseRequestResponse, ComponentHandle, SharedString, Timer, TimerMode};
use std::{path::PathBuf, rc::Rc, time::Duration};

/// 開いてから、前回保存できなかった分を拾うまで。最初の画面を待たせない
const FIRST: Duration = Duration::from_secs(3);
/// 使っている間に、変わっていれば保存する間隔
const EVERY: Duration = Duration::from_secs(60 * 60);

#[derive(Default)]
pub struct Desk {
    /// 戻すか確かめているファイル
    chosen: PathBuf,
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
    let row = |b: &application::Backup| Backup { made: made(b), auto: b.auto };
    data.set_backups(list(backups.iter().map(row)));
    data.set_error(error.into());
    Ok(())
}

/// 秒は出さない
fn made(b: &application::Backup) -> SharedString {
    b.made_at.get(..16).unwrap_or(&b.made_at).into()
}

fn glance(g: &application::Glance) -> Glance {
    let none = || SharedString::from("なし");
    let years = |(first, last)| if first == last { format!("{first}年") } else { format!("{first}年〜{last}年") };
    Glance {
        years: g.years.map_or_else(none, |y| years(y).into()),
        count: format!("{}件", g.entries).into(),
        last: g.last.as_ref().map_or_else(none, |(date, summary)| format!("{date} {summary}").into()),
    }
}

/// 変わっていれば、その日の自動のバックアップを取る。取れなければ知らせる
fn save_daily(app: &App) {
    let saved = app.ledger.borrow().auto_backup();
    match saved {
        Ok(true) => app.redraw(show),
        Ok(false) => {}
        Err(e) => app.fault(format!("自動のバックアップができませんでした({e})")),
    }
}

/// 開いたときと、使っている間の自動の保存を始める。返したタイマーを捨てると止まる
pub fn start(app: &Rc<App>) -> Timer {
    let a = Rc::downgrade(app);
    Timer::single_shot(FIRST, move || {
        if let Some(app) = a.upgrade() {
            save_daily(&app);
        }
    });
    let (a, timer) = (Rc::downgrade(app), Timer::default());
    timer.start(TimerMode::Repeated, EVERY, move || {
        if let Some(app) = a.upgrade() {
            save_daily(&app);
        }
    });
    timer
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
    data.on_opened(move || {
        // 画面を組み立て終えてから、一覧を入れ替える
        let a = Rc::downgrade(&a);
        Timer::single_shot(Duration::ZERO, move || {
            if let Some(app) = a.upgrade() {
                app.with(|w| w.global::<BackupData>().set_error("".into()));
                app.redraw(show);
            }
        });
    });
    let a = app.clone();
    data.on_choose_file(move || {
        let folder = a.ledger.borrow().backup_folder().unwrap_or_default();
        let Some(window) = a.window.upgrade() else { return };
        let dialog = rfd::FileDialog::new().set_parent(&window.window().window_handle()).set_directory(folder);
        let Some(file) = dialog.add_filter("まるなげ会計のバックアップ", &["db"]).pick_file() else {
            return;
        };
        let looked = a.ledger.borrow().glance(&file);
        let data = window.global::<BackupData>();
        match looked {
            Ok((now, then)) => {
                data.set_error("".into());
                data.set_now(glance(&now));
                data.set_then(glance(&then));
                data.set_made(a.ledger.borrow().backup_at(&file).as_ref().map(made).unwrap_or_default());
                a.backup.borrow_mut().chosen = file;
                data.set_asking(true);
            }
            Err(e) => data.set_error(e.to_string().into()),
        }
    });
    let a = app.clone();
    data.on_restore(move || {
        let restored = a.ledger.borrow_mut().restore_backup(&a.backup.borrow().chosen);
        if restored.is_ok() {
            super::toast::hide(&a);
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
