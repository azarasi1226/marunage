//! 設定の、AI連携。使うAIを選び、使えるかを確かめる。
use super::{App, chat, list, source};
use crate::ui::{AiChoice, AiData, AiLink, AppWindow};
use application::{AiState, ChosenAi, Result};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::{rc::Rc, sync::mpsc::channel, thread, time::Duration};

/// 画面に並べる順
const AIS: [ChosenAi; 1] = [ChosenAi::Claude];

/// 前に選んだAIで始める
pub fn start(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<AiData>();
    data.set_choices(list(AIS.into_iter().map(choice).chain(coming())));
    let chosen = app.ledger.borrow().saved_ai()?;
    data.set_chosen(AIS.iter().position(|a| *a == chosen).map_or(-1, |i| i as i32));
    Ok(())
}

fn choice(ai: ChosenAi) -> AiChoice {
    match ai {
        ChosenAi::Off => AiChoice::default(),
        ChosenAi::Claude => AiChoice {
            name: "Claude".into(),
            tool: "Claude Code".into(),
            plan_url: "https://code.claude.com/docs/ja/setup".into(),
            ..Default::default()
        },
    }
}

/// まだつなげないAI。選べるAIの後ろに、名前だけ並べる
fn coming() -> [AiChoice; 6] {
    let ai = |name: &str, tool: &str| AiChoice {
        name: name.into(),
        tool: tool.into(),
        keyed: true,
        soon: true,
        ..Default::default()
    };
    [
        ai("ChatGPT", "Codex"),
        ai("Gemini", ""),
        ai("Grok", "Grok Build"),
        ai("DeepSeek", ""),
        AiChoice { custom: true, ..ai("ほかのAI", "") },
        AiChoice { home: true, keyed: false, ..ai("このPCの中のAI", "Ollama") },
    ]
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<AiData>();
    let a = app.clone();
    data.on_chose(move |i| {
        let ai = usize::try_from(i).ok().and_then(|i| AIS.get(i).copied()).unwrap_or(ChosenAi::Off);
        if ai == ChosenAi::Off {
            chat::stop_all(&a);
            source::stop(&a);
            a.redraw(chat::show);
            a.redraw(source::show);
        }
        if let Err(e) = a.ledger.borrow_mut().set_ai(ai) {
            a.fault(e);
        }
    });
    let timer = Rc::new(Timer::default());
    let a = app.clone();
    data.on_check(move |i| check(&a, &timer, i));
    data.invoke_check(0);
}

/// 使えるかを確かめる。WSLの中も見るので、少し時間がかかる
fn check(app: &App, timer: &Rc<Timer>, i: i32) {
    let (to, from) = channel();
    let ai = app.ai.clone();
    thread::spawn(move || to.send(ai.check()));
    app.with(|window| window.global::<AiData>().set_finding(true));
    let (window, pulse) = (app.window.clone(), Rc::downgrade(timer));
    timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
        let (Ok(state), Some(window)) = (from.try_recv(), window.upgrade()) else { return };
        if let Some(timer) = pulse.upgrade() {
            timer.stop();
        }
        checked(&window.global::<AiData>(), i, state);
    });
}

fn checked(data: &AiData, i: i32, state: AiState) {
    let link = if state == AiState::Ready { AiLink::Plan } else { AiLink::None };
    let choices = data.get_choices();
    if let Some(choice) = choices.row_data(i as usize) {
        choices.set_row_data(i as usize, AiChoice { link, ..choice });
    }
    data.set_finding(false);
    data.set_error(
        match state {
            AiState::Ready => "",
            AiState::LoggedOut => "Claude Codeに、まだログインしていません",
            AiState::Missing => "Claude Codeが見つかりません。入れ終わっているか、確かめてください",
        }
        .into(),
    );
    // つなぐ窓で待っていれば、そのまま使い始める
    if state == AiState::Ready && data.get_joining() == i {
        data.set_joining(-1);
        data.invoke_choose(i);
    } else if state != AiState::Ready && data.get_chosen() == i {
        // 選んだことは残しておき、次に開いたときに見つかれば使う
        data.set_chosen(-1);
    }
}
