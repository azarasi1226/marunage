//! チャット。年ごとに分かれる。AIは別のスレッドで動かし、届いたものを少しずつ画面に出す。
use super::{App, day, list, sync};
use crate::ui::{AppWindow, Chat, ChatData, Message as Row};
use application::{Ai, ChatView, Error, Heard, Message, Prompt, Result};
use slint::{ComponentHandle, Timer, VecModel};
use std::{
    collections::BTreeMap,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, channel},
    },
    thread::{self, JoinHandle},
};

#[derive(Default)]
pub struct Desk {
    /// 履歴に出している番号
    ids: Vec<i64>,
    view: Option<ChatView>,
    rows: Rc<VecModel<Row>>,
    /// 画面に出している年
    year: u16,
    talks: BTreeMap<u16, Talk>,
    /// AIからの知らせを見る間だけ動かす
    pulse: Rc<Timer>,
}

/// その年で開いているチャット。ほかの年に切り替えても、AIは動き続ける
#[derive(Default)]
struct Talk {
    /// まだ送っていなければ `None`
    open: Option<i64>,
    /// 頼みたいことの、書きかけ
    asking: String,
    /// AIが書いている途中の返事
    typing: String,
    failed: Option<Error>,
    run: Option<Run>,
}

/// 動いているAI。1つの年で1つだけ動く
struct Run {
    stop: Arc<AtomicBool>,
    from: Receiver<Event>,
    thread: JoinHandle<()>,
}

/// AIを動かしているスレッドから届くもの
enum Event {
    /// AIから届いたもの
    Heard(Heard),
    /// AIが終わった。失敗なら、その理由
    End(Result<()>),
}

impl Run {
    fn start(ai: Arc<dyn Ai>, prompt: Prompt) -> Self {
        let (to, from) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = thread::spawn(move || {
            let end = ai.ask(&prompt, &flag, &mut |heard| {
                let _ = to.send(Event::Heard(heard));
            });
            let _ = to.send(Event::End(end));
        });
        Self { stop, from, thread }
    }
}

impl Talk {
    fn writing(&self) -> Option<Message> {
        (!self.typing.is_empty()).then(|| Message::Answered(self.typing.clone()))
    }
}

impl Desk {
    fn talk(&mut self, year: u16) -> &mut Talk {
        self.talks.entry(year).or_default()
    }

    fn row(&self, message: &Message) -> Row {
        let row = |kind, text: &str, detail: &str| Row {
            kind,
            text: text.into(),
            detail: detail.into(),
            ..Default::default()
        };
        match message {
            Message::Asked(text) => row(0, text, ""),
            Message::Answered(text) => row(1, text, ""),
            Message::Did { what, detail } => row(2, what, detail),
            Message::Drafted(set) => {
                let now = self.view.iter().flat_map(|v| &v.drafted).find(|d| d.set == *set);
                let (title, waiting) = now.map_or(("", 0), |d| (&d.title[..], d.waiting as i32));
                Row { set: *set as i32, waiting, ..row(3, title, "") }
            }
        }
    }

    fn render(&self, window: &AppWindow) {
        let Some(talk) = self.talks.get(&self.year) else { return };
        let data = window.global::<ChatData>();
        let mut rows: Vec<Row> =
            self.view.iter().flat_map(|v| &v.messages).chain(talk.writing().as_ref()).map(|m| self.row(m)).collect();
        rows.extend(talk.failed.iter().map(|e| Row { kind: 4, text: e.to_string().into(), ..Default::default() }));
        sync(&self.rows, rows);
        data.set_working(talk.run.is_some());
    }
}

pub fn show(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<ChatData>();
    let ledger = app.ledger.borrow();
    let mut desk = app.chat.borrow_mut();
    let year = app.year.get();
    if desk.year != year {
        let left = desk.year;
        desk.talk(left).asking = data.get_asking().into();
        data.set_asking(desk.talk(year).asking.as_str().into());
        desk.year = year;
    }
    let chats = ledger.chats(year)?;
    desk.ids = chats.iter().map(|c| c.id).collect();
    // バックアップを戻すと、開いていたチャットがなくなることがある
    let open = desk.talk(year).open.filter(|id| chats.iter().any(|c| c.id == *id));
    desk.talk(year).open = open;
    desk.view = open.map(|id| ledger.open_chat(id)).transpose()?;
    data.set_chats(list(chats.into_iter().map(|c| Chat {
        id: c.id as i32,
        title: c.title.into(),
        day: day(&c.date),
        waiting: c.waiting as i32,
    })));
    let at = open.and_then(|id| desk.ids.iter().position(|i| *i == id));
    data.set_chat(at.map_or(-1, |i| i as i32));
    data.set_title(desk.view.as_ref().map_or("", |v| &v.title).into());
    desk.render(window);
    Ok(())
}

/// 履歴から消す。開いているチャットなら、新しいチャットに替える
fn remove(app: &App, id: i64) {
    let year = app.year.get();
    let opened = app.chat.borrow_mut().talk(year).open == Some(id);
    if opened {
        stop(app, year);
    }
    let failed = app.ledger.borrow_mut().remove_chat(id).err();
    let kept = failed.is_some();
    if opened || kept {
        app.chat.borrow_mut().talk(year).failed = failed;
    }
    app.redraw(show);
    // 並べるものがなくなったか、消せなかった理由があれば、履歴を閉じて見せる
    if kept || app.chat.borrow().ids.is_empty() {
        app.with(|window| window.global::<ChatData>().set_listing(false));
    }
}

/// 届いたものを残し、画面に出す
fn hear(app: &App, year: u16, message: Message) {
    let id = app.chat.borrow_mut().talk(year).open;
    let drafted = matches!(message, Message::Drafted(_));
    let kept = id.map_or(Ok(()), |id| app.ledger.borrow_mut().hear_ai(id, message));
    if let Err(e) = kept {
        app.chat.borrow_mut().talk(year).failed = Some(e);
    }
    if drafted {
        app.refresh();
    }
}

/// AIからの知らせを、たまっている分だけ読む
fn pulse(app: &App) {
    let events: Vec<(u16, Event)> = {
        let desk = app.chat.borrow();
        let new = |(year, talk): (&u16, &Talk)| -> Vec<_> {
            talk.run.iter().flat_map(|r| r.from.try_iter()).map(|event| (*year, event)).collect()
        };
        desk.talks.iter().flat_map(new).collect()
    };
    let changed = !events.is_empty();
    for (year, event) in events {
        match event {
            Event::Heard(Heard::More(text)) => app.chat.borrow_mut().talk(year).typing.push_str(&text),
            Event::Heard(Heard::Message(message)) => {
                if matches!(message, Message::Answered(_)) {
                    app.chat.borrow_mut().talk(year).typing.clear();
                }
                hear(app, year, message);
            }
            Event::End(end) => {
                let mut desk = app.chat.borrow_mut();
                let talk = desk.talk(year);
                talk.failed = end.err();
                talk.run = None;
                drop(desk);
                keep_writing(app, year);
            }
        }
    }
    if changed {
        app.redraw(show);
    }
    let desk = app.chat.borrow();
    if desk.talks.values().all(|t| t.run.is_none()) {
        desk.pulse.stop();
    }
}

/// 途中で終わっても、そこまでの返事は残す
fn keep_writing(app: &App, year: u16) {
    let mut desk = app.chat.borrow_mut();
    let talk = desk.talk(year);
    let left = talk.writing();
    talk.typing.clear();
    drop(desk);
    if let Some(left) = left {
        hear(app, year, left);
    }
}

/// どの年のAIも止める
pub fn stop_all(app: &App) {
    let years: Vec<u16> = app.chat.borrow().talks.keys().copied().collect();
    years.into_iter().for_each(|year| stop(app, year));
}

/// 動いているAIを止め、終わるまで待つ
fn stop(app: &App, year: u16) {
    let run = app.chat.borrow_mut().talk(year).run.take();
    if let Some(run) = run {
        run.stop.store(true, Ordering::Relaxed);
        keep_writing(app, year);
        let _ = run.thread.join();
    }
}

fn open(app: &App, id: Option<i64>) {
    let year = app.year.get();
    stop(app, year);
    let mut desk = app.chat.borrow_mut();
    let talk = desk.talk(year);
    talk.open = id;
    talk.failed = None;
    drop(desk);
    app.redraw(show);
    app.with(|window| window.global::<ChatData>().set_listing(false));
}

fn send(app: &Rc<App>, text: &str) -> Result<()> {
    let year = app.year.get();
    stop(app, year);
    let at = app.chat.borrow_mut().talk(year).open;
    let (id, prompt) = app.ledger.borrow_mut().ask_ai(at, text, year, app.today)?;
    let mut desk = app.chat.borrow_mut();
    let talk = desk.talk(year);
    talk.open = Some(id);
    talk.run = Some(Run::start(app.ai.clone(), prompt));
    drop(desk);
    app.poll(&app.chat.borrow().pulse, 50, pulse);
    Ok(())
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<ChatData>();
    data.set_messages(app.chat.borrow().rows.clone().into());
    let a = app.clone();
    data.on_send(move |text| {
        let sent = send(&a, &text);
        a.chat.borrow_mut().talk(a.year.get()).failed = sent.err();
        a.redraw(show);
    });
    let a = app.clone();
    data.on_stop(move || {
        stop(&a, a.year.get());
        a.redraw(show);
    });
    let a = app.clone();
    data.on_start_new(move || open(&a, None));
    let a = app.clone();
    data.on_open(move |i| {
        let id = a.chat.borrow().ids.get(i as usize).copied();
        // 動いているチャットを選び直しただけなら、止めない
        let now = a.chat.borrow_mut().talk(a.year.get()).open;
        if id == now {
            a.with(|window| window.global::<ChatData>().set_listing(false));
        } else {
            open(&a, id);
        }
    });
    let a = app.clone();
    data.on_remove(move |id| remove(&a, id.into()));
    let a = app.clone();
    data.on_rename(move |title| {
        let id = a.chat.borrow_mut().talk(a.year.get()).open;
        if let Some(id) = id {
            let renamed = a.ledger.borrow_mut().rename_chat(id, &title);
            a.chat.borrow_mut().talk(a.year.get()).failed = renamed.err();
        }
        a.redraw(show);
    });
}
