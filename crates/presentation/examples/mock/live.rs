//! 画面ファイルを直したときに、開いていた画面へ戻す
use presentation::ui::*;
use slint::{ComponentHandle, Timer};
use std::time::Duration;

/// 画面ファイルを直すと画面は作り直され、Rustから最後に入れた値だけが戻る。
/// 開いていた画面などに戻れるよう、いまの値を入れ直しておく(`mise run live` のときだけ)
pub fn keep_screen(window: &AppWindow) -> Option<Timer> {
    option_env!("SLINT_LIVE_PREVIEW")?;
    let weak = window.as_weak();
    let timer = Timer::default();
    window.invoke_is_new();
    let mut size: Option<slint::PhysicalSize> = None;
    let mut maximized = false;
    let mut wait = 0;
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(100), move || {
        let window = weak.unwrap();
        // 作り直されると窓の大きさも変わるので戻す。戻り切るまでは覚え直さない
        if window.invoke_is_new() {
            if let Some(size) = size {
                window.window().set_size(size);
            }
            window.window().set_maximized(maximized);
            wait = 5;
        }
        if wait > 0 {
            wait -= 1;
        } else {
            maximized = window.window().is_maximized();
            if !maximized && !window.window().is_minimized() {
                size = Some(window.window().size());
            }
        }
        window.set_page(window.get_page());
        window.set_tab(window.get_tab());
        window.set_chat(window.get_chat());
        window.set_theme(window.get_theme());
        let data = window.global::<Data>();
        data.set_complete(data.get_complete());
        let ai = window.global::<AiData>();
        ai.set_claude(ai.get_claude());
        ai.set_codex(ai.get_codex());
        let journal = window.global::<JournalData>();
        journal.set_adding(journal.get_adding());
        journal.set_selected(journal.get_selected());
        journal.set_show_auto(journal.get_show_auto());
        let year = window.global::<YearData>();
        year.set_closed(year.get_closed());
        year.set_behind(year.get_behind());
        year.set_late(year.get_late());
        year.set_closable(year.get_closable());
        year.set_year(year.get_year());
    });
    Some(timer)
}
