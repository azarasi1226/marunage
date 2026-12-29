//! このPCで使えるAIを探す。
use super::App;
use crate::ui::{AiData, AppWindow};
use slint::{ComponentHandle, Timer, TimerMode};
use std::{rc::Rc, sync::mpsc::channel, thread, time::Duration};

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<AiData>();
    let timer = Rc::new(Timer::default());
    let a = app.clone();
    data.on_find(move || find(&a, &timer));
    data.invoke_find();
}

/// WSLの中も見るので、少し時間がかかる
fn find(app: &App, timer: &Rc<Timer>) {
    let (to, from) = channel();
    let ai = app.ai.clone();
    thread::spawn(move || to.send(ai.find()));
    app.with(|window| window.global::<AiData>().set_finding(true));
    let (window, pulse) = (app.window.clone(), Rc::downgrade(timer));
    timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
        let (Ok(found), Some(window)) = (from.try_recv(), window.upgrade()) else { return };
        let data = window.global::<AiData>();
        data.set_claude(found);
        data.set_finding(false);
        if let Some(timer) = pulse.upgrade() {
            timer.stop();
        }
    });
}
