//! 明細の取り込み。AIは別のスレッドで1つずつ動かす。
use super::{App, list, review};
use crate::ui::{Data, File};
use application::{Ai, Error, Result, Sorted, Source, SourceFiles, SourceState, SourceView};
use slint::{ComponentHandle, Timer, TimerMode};
use std::{
    collections::VecDeque,
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, TryRecvError, channel},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

const FINISHED: i32 = 1;
const SAME: i32 = 2;
const READING: i32 = 3;
const FAILED: i32 = 4;

pub struct Intake {
    ai: Arc<dyn Ai>,
    files: Arc<dyn SourceFiles>,
    /// 帳簿には残さない行。読んでいるファイルと、取り込めなかったファイル
    passing: Vec<Passing>,
    queue: VecDeque<Task>,
    run: Option<Run>,
    /// 今の仕分けで、最初にできた下書きのまとまり
    made: Option<i64>,
    error: String,
    pulse: Rc<Timer>,
}

struct Passing {
    path: PathBuf,
    state: i32,
    note: String,
}

enum Task {
    Read(PathBuf),
    Sort(i64),
}

struct Run {
    task: Task,
    stop: Arc<AtomicBool>,
    from: Receiver<Done>,
    thread: JoinHandle<()>,
}

enum Done {
    Read(Result<Source>),
    Sorted(Result<Sorted>),
}

impl Intake {
    pub fn new(ai: Arc<dyn Ai>, files: Arc<dyn SourceFiles>) -> Self {
        Self {
            ai,
            files,
            passing: vec![],
            queue: VecDeque::new(),
            run: None,
            made: None,
            error: String::new(),
            pulse: Rc::default(),
        }
    }

    fn sorting(&self) -> bool {
        self.run.iter().map(|r| &r.task).chain(&self.queue).any(|t| matches!(t, Task::Sort(_)))
    }

    fn start(&mut self, task: Task, job: impl FnOnce(&dyn Ai, &AtomicBool) -> Done + Send + 'static) {
        let (to, from) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let (ai, flag) = (self.ai.clone(), stop.clone());
        let thread = thread::spawn(move || {
            let _ = to.send(job(&*ai, &flag));
        });
        self.run = Some(Run { task, stop, from, thread });
    }

    /// 読み終わった行を片付ける。取り込めなければ、理由を残す
    fn finish(&mut self, path: &PathBuf, end: Result<()>) {
        let at = self.passing.iter().position(|p| p.path == *path && p.state == READING);
        let Some(at) = at else { return };
        match end {
            Ok(()) | Err(Error::Stopped) => {
                self.passing.remove(at);
            }
            Err(Error::SameFile) => self.passing[at].state = SAME,
            Err(e) => {
                self.passing[at].state = FAILED;
                self.passing[at].note = e.to_string();
            }
        }
    }
}

/// 取り込めなかった行は、保存した行と混ざらないように、マイナスの番号で指す
fn passing_id(i: usize) -> i32 {
    -(i as i32) - 1
}

pub fn show(app: &App, data: &Data) -> Result<()> {
    let sources = app.ledger.borrow().sources()?;
    let intake = app.intake.borrow();
    let passing = intake.passing.iter().enumerate().map(|(i, p)| File {
        id: passing_id(i),
        name: p.path.file_name().unwrap_or_default().to_string_lossy().as_ref().into(),
        note: (&p.note).into(),
        state: p.state,
        account: -1,
        ..Default::default()
    });
    let saved = sources.iter().map(|s| File {
        id: s.id as i32,
        name: (&s.name).into(),
        info: format!("{}件  {}〜{}", s.count, review::date(app, &s.from), review::date(app, &s.to)).into(),
        note: if s.unread == 0 {
            "".into()
        } else {
            format!("日付か金額の読めない{}行を除きました", s.unread).into()
        },
        state: match s.state {
            SourceState::Waiting => 0,
            SourceState::Sorted => FINISHED,
            SourceState::Rejected => 5,
        },
        account: app.index(s.account_id),
    });
    data.set_files(list(passing.chain(saved)));
    data.set_can_sort(sources.iter().any(ready));
    data.set_sorting(intake.sorting());
    data.set_file_error((&intake.error).into());
    Ok(())
}

/// 口座が決まっていて、まだ仕分けていない
fn ready(s: &SourceView) -> bool {
    s.state == SourceState::Waiting && s.account_id != 0
}

fn update(app: &App) {
    app.with(|_, data| {
        if let Err(e) = show(app, data) {
            data.set_fault(e.to_string().into());
        }
    });
}

/// 次の1つを始める。始められないものは理由を残して、その次へ進む
fn next(app: &App) {
    while app.intake.borrow().run.is_none() {
        let Some(task) = app.intake.borrow_mut().queue.pop_front() else { break };
        match task {
            Task::Read(path) => {
                let file = app.intake.borrow().files.open(&path);
                let job = file.and_then(|file| app.ledger.borrow_mut().start_reading(file));
                let mut intake = app.intake.borrow_mut();
                match job {
                    Ok(Some(job)) => intake.start(Task::Read(path), |ai, stop| Done::Read(job.run(ai, stop))),
                    end => intake.finish(&path, end.map(|_| ())),
                }
            }
            Task::Sort(id) => {
                let job = app.ledger.borrow().start_sorting(id);
                let mut intake = app.intake.borrow_mut();
                match job {
                    Ok(job) => intake.start(Task::Sort(id), |ai, stop| Done::Sorted(job.run(ai, stop))),
                    Err(e) => intake.error = e.to_string(),
                }
            }
        }
    }
}

fn pulse(app: &App) {
    let done = match app.intake.borrow().run.as_ref().map(|r| r.from.try_recv()) {
        None | Some(Err(TryRecvError::Empty)) => return,
        Some(Ok(done)) => Some(done),
        Some(Err(TryRecvError::Disconnected)) => None,
    };
    let Some(run) = app.intake.borrow_mut().run.take() else { return };
    let broken = || Error::Ai("途中で止まりました。もう一度試してください".into());
    match run.task {
        Task::Read(path) => {
            let read = if let Some(Done::Read(read)) = done { read } else { Err(broken()) };
            let saved = read.and_then(|s| app.ledger.borrow_mut().save_read(&s));
            app.intake.borrow_mut().finish(&path, saved.map(|_| ()));
        }
        Task::Sort(_) => {
            let sorted = if let Some(Done::Sorted(sorted)) = done { sorted } else { Err(broken()) };
            let saved = sorted.and_then(|s| app.ledger.borrow_mut().save_sorted(&s));
            let mut intake = app.intake.borrow_mut();
            match saved {
                Ok(set) => intake.made = intake.made.or(Some(set)),
                Err(Error::Stopped) => {}
                Err(e) => intake.error = e.to_string(),
            }
        }
    }
    next(app);
    app.refresh();
    let mut intake = app.intake.borrow_mut();
    if intake.run.is_some() {
        return;
    }
    intake.pulse.stop();
    let made = intake.made.take();
    drop(intake);
    // 待っていた人には、できた下書きを見せる。ほかの画面を見ていれば、動かさない
    app.with(|window, data| {
        if let Some(set) = made.filter(|_| window.get_page() == 4) {
            data.invoke_open_set(set as i32);
        }
    });
}

fn listen(app: &Rc<App>) {
    next(app);
    update(app);
    let timer = app.intake.borrow().pulse.clone();
    let a = Rc::downgrade(app);
    timer.start(TimerMode::Repeated, Duration::from_millis(100), move || {
        if let Some(app) = a.upgrade() {
            pulse(&app);
        }
    });
}

/// 動いているAIを止め、終わるまで待つ
pub fn stop(app: &App) {
    let mut intake = app.intake.borrow_mut();
    intake.queue.clear();
    intake.passing.retain(|p| p.state != READING);
    let run = intake.run.take();
    drop(intake);
    if let Some(run) = run {
        run.stop.store(true, Ordering::Relaxed);
        let _ = run.thread.join();
    }
}

pub fn wire(app: &Rc<App>, data: &Data) {
    let a = app.clone();
    data.on_pick_files(move || {
        let Some(window) = a.window.upgrade() else { return };
        let dialog = rfd::FileDialog::new().set_parent(&window.window().window_handle());
        let Some(paths) = dialog.add_filter("明細のCSV", &["csv", "txt", "tsv"]).pick_files() else { return };
        let mut intake = a.intake.borrow_mut();
        intake.error.clear();
        // 前の結果を片付ける
        intake.passing.retain(|p| p.state == READING);
        for path in paths {
            intake.passing.push(Passing { path: path.clone(), state: READING, note: String::new() });
            intake.queue.push_back(Task::Read(path));
        }
        drop(intake);
        listen(&a);
    });
    let a = app.clone();
    data.on_sort_files(move || {
        let sources = a.ledger.borrow().sources().unwrap_or_default();
        let mut intake = a.intake.borrow_mut();
        intake.error.clear();
        // 一覧は新しい順なので、入れた順に戻す
        intake.queue.extend(sources.iter().rev().filter(|s| ready(s)).map(|s| Task::Sort(s.id)));
        drop(intake);
        listen(&a);
    });
    let a = app.clone();
    data.on_stop_sorting(move || {
        stop(&a);
        update(&a);
    });
    let a = app.clone();
    data.on_choose_wallet(move |id, account| {
        let chosen = a.ledger.borrow_mut().choose_wallet(id.into(), a.account_id(account));
        a.intake.borrow_mut().error = chosen.err().map(|e| e.to_string()).unwrap_or_default();
        update(&a);
    });
    let a = app.clone();
    data.on_remove_file(move |id| {
        let mut intake = a.intake.borrow_mut();
        if id < 0 {
            let at = intake.passing.iter().enumerate().position(|(i, p)| passing_id(i) == id && p.state != READING);
            at.map(|i| intake.passing.remove(i));
        } else {
            let removed = a.ledger.borrow_mut().remove_source(id.into());
            intake.error = removed.err().map(|e| e.to_string()).unwrap_or_default();
        }
        drop(intake);
        update(&a);
    });
}
