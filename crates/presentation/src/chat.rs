//! チャット。AIは別のスレッドで動かし、届いたものを少しずつ画面に出す。
use super::{App, day, list, sync};
use crate::ui::{Chat, Data, Message as Row};
use application::{Ai, ChatView, Date, Error, Heard, Message, Prompt, Result};
use slint::{Timer, TimerMode, VecModel};
use std::{
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, channel},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

const NEW: &str = "新しいチャット";

pub struct Talk {
    ai: Arc<dyn Ai>,
    /// 履歴に出している番号
    ids: Vec<i64>,
    /// 開いているチャット。まだ送っていなければ `None`
    open: Option<i64>,
    view: Option<ChatView>,
    rows: Rc<VecModel<Row>>,
    /// 書いている途中の返事
    typing: String,
    failed: Option<Error>,
    run: Option<Run>,
    finding: Option<Receiver<bool>>,
    /// AIからの知らせを見る間だけ動かす
    pulse: Rc<Timer>,
}

/// 動いているAI。開いているチャットで1つだけ動く
struct Run {
    stop: Arc<AtomicBool>,
    from: Receiver<Event>,
    thread: JoinHandle<()>,
}

enum Event {
    Heard(Heard),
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
    pub fn new(ai: Arc<dyn Ai>) -> Self {
        Self {
            ai,
            ids: vec![],
            open: None,
            view: None,
            rows: Rc::default(),
            typing: String::new(),
            failed: None,
            run: None,
            finding: None,
            pulse: Rc::default(),
        }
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

    fn render(&self, data: &Data) {
        let mut rows: Vec<Row> =
            self.view.iter().flat_map(|v| &v.messages).chain(self.writing().as_ref()).map(|m| self.row(m)).collect();
        rows.extend(self.failed.iter().map(|e| Row { kind: 4, text: e.to_string().into(), ..Default::default() }));
        sync(&self.rows, rows);
        data.set_working(self.run.is_some());
    }

    fn writing(&self) -> Option<Message> {
        (!self.typing.is_empty()).then(|| Message::Answered(self.typing.clone()))
    }
}

pub(crate) fn show(app: &App, data: &Data) -> Result<()> {
    let ledger = app.ledger.borrow();
    let mut talk = app.talk.borrow_mut();
    let chats = ledger.chats()?;
    talk.ids = chats.iter().map(|c| c.id).collect();
    // バックアップを戻すと、開いていたチャットがなくなることがある
    talk.open = talk.open.filter(|id| talk.ids.contains(id));
    talk.view = talk.open.map(|id| ledger.open_chat(id)).transpose()?;
    data.set_chats(list(chats.into_iter().map(|c| Chat {
        title: c.title.into(),
        day: day(&c.date),
        waiting: c.waiting as i32,
    })));
    let at = talk.open.and_then(|id| talk.ids.iter().position(|i| *i == id));
    data.set_chat(at.map_or(-1, |i| i as i32));
    data.set_chat_title(talk.view.as_ref().map_or(NEW, |v| &v.title).into());
    talk.render(data);
    Ok(())
}

/// 届いたものを残し、画面に出す
fn hear(app: &App, message: Message) {
    let id = app.talk.borrow().open;
    let drafted = matches!(message, Message::Drafted(_));
    let kept = id.map_or(Ok(()), |id| app.ledger.borrow_mut().hear_ai(id, message));
    if let Err(e) = kept {
        app.talk.borrow_mut().failed = Some(e);
    }
    if drafted {
        app.refresh();
    }
}

/// AIからの知らせを、たまっている分だけ読む
fn pulse(app: &App) {
    let found = app.talk.borrow().finding.as_ref().and_then(|f| f.try_recv().ok());
    if let Some(found) = found {
        app.talk.borrow_mut().finding = None;
        app.with(|_, data| {
            data.set_claude(found);
            data.set_finding(false);
        });
    }
    let events: Vec<Event> = app.talk.borrow().run.iter().flat_map(|r| r.from.try_iter()).collect();
    let changed = !events.is_empty();
    for event in events {
        match event {
            Event::Heard(Heard::More(text)) => app.talk.borrow_mut().typing.push_str(&text),
            Event::Heard(Heard::Message(message)) => {
                if matches!(message, Message::Answered(_)) {
                    app.talk.borrow_mut().typing.clear();
                }
                hear(app, message);
            }
            Event::End(end) => {
                let mut talk = app.talk.borrow_mut();
                talk.failed = end.err();
                talk.run = None;
                drop(talk);
                keep_writing(app);
            }
        }
    }
    if changed {
        update(app);
    }
    let talk = app.talk.borrow();
    if talk.run.is_none() && talk.finding.is_none() {
        talk.pulse.stop();
    }
}

/// 途中で終わっても、そこまでの返事は残す
fn keep_writing(app: &App) {
    let left = app.talk.borrow().writing();
    app.talk.borrow_mut().typing.clear();
    if let Some(left) = left {
        hear(app, left);
    }
}

fn update(app: &App) {
    app.with(|_, data| {
        if let Err(e) = show(app, data) {
            data.set_fault(e.to_string().into());
        }
    });
}

fn listen(app: &Rc<App>) {
    let timer = app.talk.borrow().pulse.clone();
    let a = Rc::downgrade(app);
    timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
        if let Some(app) = a.upgrade() {
            pulse(&app);
        }
    });
}

/// 動いているAIを止め、終わるまで待つ
pub(crate) fn stop(app: &App) {
    let run = app.talk.borrow_mut().run.take();
    if let Some(run) = run {
        run.stop.store(true, Ordering::Relaxed);
        keep_writing(app);
        let _ = run.thread.join();
    }
}

fn open(app: &App, id: Option<i64>) {
    stop(app);
    let mut talk = app.talk.borrow_mut();
    talk.open = id;
    talk.failed = None;
    drop(talk);
    update(app);
    app.with(|_, data| data.set_listing(false));
}

fn send(app: &Rc<App>, text: &str) -> Result<()> {
    stop(app);
    let today = Date::new(app.today.year, app.today.month, app.today.day)?;
    let at = app.talk.borrow().open;
    let (id, prompt) = app.ledger.borrow_mut().ask_ai(at, text, app.year.get(), today)?;
    let mut talk = app.talk.borrow_mut();
    talk.open = Some(id);
    talk.run = Some(Run::start(talk.ai.clone(), prompt));
    drop(talk);
    listen(app);
    Ok(())
}

/// AIを探す。WSLの中も見るので、少し時間がかかる
fn find(app: &Rc<App>) {
    let (to, from) = channel();
    let ai = app.talk.borrow().ai.clone();
    thread::spawn(move || to.send(ai.find()));
    app.talk.borrow_mut().finding = Some(from);
    app.with(|_, data| data.set_finding(true));
    listen(app);
}

pub(crate) fn wire(app: &Rc<App>, data: &Data) {
    data.set_messages(app.talk.borrow().rows.clone().into());
    let a = app.clone();
    data.on_send(move |text| {
        let sent = send(&a, &text);
        a.talk.borrow_mut().failed = sent.err();
        update(&a);
    });
    let a = app.clone();
    data.on_stop(move || {
        stop(&a);
        update(&a);
    });
    let a = app.clone();
    data.on_new_chat(move || open(&a, None));
    let a = app.clone();
    data.on_open_chat(move |i| {
        let id = a.talk.borrow().ids.get(i as usize).copied();
        // 動いているチャットを選び直しただけなら、止めない
        if id == a.talk.borrow().open {
            a.with(|_, data| data.set_listing(false));
        } else {
            open(&a, id);
        }
    });
    let a = app.clone();
    data.on_rename_chat(move |title| {
        let id = a.talk.borrow().open;
        if let Some(id) = id {
            let renamed = a.ledger.borrow_mut().rename_chat(id, &title);
            a.talk.borrow_mut().failed = renamed.err();
        }
        update(&a);
    });
    let a = app.clone();
    data.on_find_ai(move || find(&a));
    find(app);
}
