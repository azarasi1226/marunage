//! ドキュメントの画像を撮るために、画面を見せたい状態にする。数字でない引数で指定し、書いた順に行う
use super::{journal, settings};
use presentation::ui::*;
use slint::{
    ComponentHandle, LogicalPosition, Timer,
    platform::{PointerEventButton, WindowEvent},
};
use std::time::Duration;

/// 操作と操作の間。開く動きが終わるのを待つ
const PACE: Duration = Duration::from_millis(350);

/// - `real`: 本番にまだないものを出さない
/// - `special`、`twins`、`pile`、`rare`、`papers`: 承認待ちに、特別なものか、登録済みかもしれない仕訳が2件以上あるものか、登録済みかもしれないものの束か、めったに出ないものか、領収書だけを並べる(`main.rs` で作る)
/// - `many`: 承認待ちセッションを、タブが入りきらないほど並べる
/// - `blank`: 仕訳も開始残高も、まだ1件もない
/// - `unlinked`: Claudeをまだつないでいない
/// - `search=言葉`: 仕訳を検索する
/// - `click=x,y`、`type=文字`、`wheel=送る量`: 窓の中を操作する
pub fn play(window: &AppWindow) {
    let mut wait = PACE;
    for step in std::env::args().skip(1).filter(|a| a.parse::<i32>().is_err()) {
        let (name, value) = step.split_once('=').unwrap_or((&step, ""));
        match name {
            "real" => {
                window.global::<Data>().set_complete(false);
                settings::only_claude(window);
            }
            "special" | "twins" | "pile" | "rare" | "papers" | "many" => {}
            "blank" => window.global::<JournalData>().set_blank(true),
            "unlinked" => settings::unlink(window),
            "search" => journal::search(window, value),
            _ => {
                let (weak, name, value) = (window.as_weak(), name.to_owned(), value.to_owned());
                Timer::single_shot(wait, move || act(&weak.unwrap(), &name, &value));
                wait += PACE;
            }
        }
    }
}

fn act(window: &AppWindow, name: &str, value: &str) {
    let send = |event| window.window().dispatch_event(event);
    match name {
        "click" => {
            let (x, y) = value.split_once(',').expect("x,y");
            let position = LogicalPosition::new(x.parse().expect("x"), y.parse().expect("y"));
            let button = PointerEventButton::Left;
            send(WindowEvent::PointerMoved { position });
            send(WindowEvent::PointerPressed { position, button });
            send(WindowEvent::PointerReleased { position, button });
            send(WindowEvent::PointerExited);
        }
        "type" => value.chars().for_each(|c| {
            send(WindowEvent::KeyPressed { text: c.into() });
            send(WindowEvent::KeyReleased { text: c.into() });
        }),
        "wheel" => {
            let (position, delta_y) = (LogicalPosition::new(600.0, 500.0), value.parse().expect("送る量"));
            send(WindowEvent::PointerScrolled { position, delta_x: 0.0, delta_y });
            send(WindowEvent::PointerExited);
        }
        _ => panic!("知らない操作: {name}"),
    }
}
