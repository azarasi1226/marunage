//! 明細と領収書の取り込み。AIは別のスレッドで動かす。読むのは同時に、仕分けは1つずつ。
use super::{App, list, review, yen};
use crate::ui::{AiData, AppWindow, File, ReviewData, SourceData, YearData};
use application::{Ai, Date, Error, Result, Sorted, Source, SourceKind, SourceView};
use slint::winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent};
use slint::{ComponentHandle, Timer, TimerMode};
use std::{
    cell::RefCell,
    collections::VecDeque,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, TryRecvError, channel},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

const SAME: i32 = 1;
const READING: i32 = 2;
const FAILED: i32 = 3;
const OTHER: i32 = 4;
const WAITING: i32 = 5;

/// 同時に読むファイルの数。1つごとにAIのプログラムが動くので、増やすとメモリーを使う
const AT_ONCE: usize = 5;

/// 選べるファイル。HEICは読めないが、選べないと理由が分からないので並べる
const PAPERS: [&str; 7] = ["jpg", "jpeg", "png", "webp", "pdf", "heic", "heif"];
const TABLES: [&str; 8] = ["csv", "xlsx", "xls", "xlsm", "xlsb", "ods", "txt", "tsv"];

#[derive(Default)]
pub struct Desk {
    /// 帳簿には残さない行。読んでいるファイルと、取り込めなかったファイル
    passing: Vec<Passing>,
    queue: VecDeque<Task>,
    runs: Vec<Run>,
    /// 今の仕分けで、最初にできた下書きのまとまり
    made: Option<i64>,
    error: String,
    pulse: Rc<Timer>,
}

struct Passing {
    path: PathBuf,
    /// 取り込む年
    year: u16,
    receipt: bool,
    state: i32,
    note: String,
}

impl Passing {
    /// 読み終わっていない
    fn busy(&self) -> bool {
        matches!(self.state, WAITING | READING)
    }
}

enum Task {
    /// ファイルと、取り込む年
    Read(PathBuf, u16),
    Sort(Vec<i64>),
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

impl Desk {
    fn sorting(&self) -> bool {
        self.runs.iter().map(|r| &r.task).chain(&self.queue).any(|t| matches!(t, Task::Sort(_)))
    }

    /// 今始められる、次の1つ。仕分けは、前に頼まれたものが全部終わってから1つだけで動かす
    fn next(&mut self) -> Option<Task> {
        let alone = self.runs.iter().any(|r| matches!(r.task, Task::Sort(_)));
        let free = match self.queue.front()? {
            Task::Read(..) => !alone && self.runs.len() < AT_ONCE,
            Task::Sort(_) => self.runs.is_empty(),
        };
        if free { self.queue.pop_front() } else { None }
    }

    fn start(&mut self, ai: Arc<dyn Ai>, task: Task, job: impl FnOnce(&dyn Ai, &AtomicBool) -> Done + Send + 'static) {
        let (to, from) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = thread::spawn(move || {
            let _ = to.send(job(&*ai, &flag));
        });
        if let Task::Read(path, year) = &task {
            let waiting = |p: &&mut Passing| p.path == *path && p.year == *year && p.state == WAITING;
            if let Some(p) = self.passing.iter_mut().find(waiting) {
                p.state = READING;
            }
        }
        self.runs.push(Run { task, stop, from, thread });
    }

    /// 読み終わった行を片付ける。取り込めなければ、理由を残す
    fn finish(&mut self, path: &PathBuf, year: u16, end: Result<()>) {
        let at = self.passing.iter().position(|p| p.path == *path && p.year == year && p.busy());
        let Some(at) = at else { return };
        match end {
            Ok(()) | Err(Error::Stopped) => {
                self.passing.remove(at);
            }
            Err(Error::SameFile) => self.passing[at].state = SAME,
            Err(e) => {
                let other = matches!(e, Error::OtherYear(_) | Error::WaitingIn(_) | Error::Closed(_));
                self.passing[at].state = if other { OTHER } else { FAILED };
                self.passing[at].note = e.to_string();
            }
        }
    }
}

/// 取り込めなかった行は、保存した行と混ざらないように、マイナスの番号で指す
fn passing_id(i: usize) -> i32 {
    -(i as i32) - 1
}

pub fn show(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<SourceData>();
    let sources = app.ledger.borrow().sources(app.year.get())?;
    let desk = app.source.borrow();
    let of_year = desk.passing.iter().enumerate().filter(|(_, p)| p.year == app.year.get());
    let passing = of_year.map(|(i, p)| File {
        id: passing_id(i),
        name: p.path.file_name().unwrap_or_default().to_string_lossy().as_ref().into(),
        note: if p.state == OTHER { "".into() } else { (&p.note).into() },
        warn: if p.state == OTHER { (&p.note).into() } else { "".into() },
        state: p.state,
        receipt: p.receipt,
        account: -1,
        ..Default::default()
    });
    let saved = sources.iter().map(|s| File {
        id: s.id as i32,
        name: (&s.name).into(),
        size: size(s).into(),
        days: days(app, s).into(),
        note: match s.kind {
            SourceKind::Receipt => (&s.text).into(),
            _ => left_out(s).into(),
        },
        warn: others(s).into(),
        state: 0,
        receipt: s.kind == SourceKind::Receipt,
        account: app.index(s.account_id),
    });
    let (papers, files): (Vec<_>, Vec<_>) = passing.chain(saved).partition(|f| f.receipt);
    data.set_papers(list(papers));
    data.set_files(list(files));
    data.set_can_sort(sources.iter().any(ready));
    data.set_sorting(desk.sorting());
    data.set_error((&desk.error).into());
    Ok(())
}

/// 除いた行と、合わない金額の知らせ
fn left_out(s: &SourceView) -> String {
    let say = |n: usize, why: &str| (n > 0).then(|| format!("{why}{n}行を除きました"));
    let all = [say(s.old, "使い始める前の"), say(s.unread, "日付か金額の読めない")];
    let doubt = s.doubt.then(|| "残高か合計と合わないので、読み違いがあるかもしれません".into());
    all.into_iter().flatten().chain(doubt).collect::<Vec<_>>().join("。")
}

/// ほかの年の分は取り込まないことの知らせ
fn others(s: &SourceView) -> String {
    let unit = if s.kind == SourceKind::Receipt { "枚" } else { "件" };
    let say = |closed: bool| {
        let rows: Vec<_> = s.others.iter().filter(|o| o.closed == closed).collect();
        let all = rows.iter().map(|o| format!("{}年の{}{unit}", o.year, o.count)).collect::<Vec<_>>().join("と");
        match &rows[..] {
            [] => None,
            _ if closed => Some(format!("{all}は、締めているので取り込めません")),
            [one] => Some(format!("{all}は、{}年に切り替えて取り込んでください", one.year)),
            _ => Some(format!("{all}は、その年に切り替えて取り込んでください")),
        }
    };
    [say(true), say(false)].into_iter().flatten().collect::<Vec<_>>().join("。")
}

/// 明細は件数、領収書は金額
fn size(s: &SourceView) -> String {
    match s.kind {
        SourceKind::Csv | SourceKind::Bill => format!("{}件", s.count),
        SourceKind::Receipt if s.total == 0 => "不明".into(),
        SourceKind::Receipt => format!("{}円", yen(s.total)),
    }
}

fn days(app: &App, s: &SourceView) -> String {
    let day = |d: &str| review::date(app, d);
    match s.kind {
        SourceKind::Receipt if s.count > 1 => format!("{}枚", s.count),
        _ if s.from.is_empty() => "不明".into(),
        _ if s.from == s.to => day(&s.from).into(),
        // 年をまたぐときは、両方に年を付ける
        _ if s.from[..4] != s.to[..4] => {
            let full = |d: &str| format!("{}/{}", &d[..4], super::day(d));
            format!("{}〜{}", full(&s.from), full(&s.to))
        }
        _ => format!("{}〜{}", day(&s.from), day(&s.to)),
    }
}

/// 口座が決まっている
fn ready(s: &SourceView) -> bool {
    s.account_id != 0
}

fn update(app: &App) {
    app.with(|window| {
        if let Err(e) = show(app, window) {
            app.fault(e);
        }
    });
}

/// 次の1つを始める。始められないものは理由を残して、その次へ進む
fn next(app: &App) {
    let Ok(today) = Date::new(app.today.year, app.today.month, app.today.day) else { return };
    loop {
        let Some(task) = app.source.borrow_mut().next() else { break };
        match task {
            Task::Read(path, year) => {
                let file = app.files.open(&path);
                let job = file.and_then(|file| app.ledger.borrow_mut().start_reading(file, year, today));
                let mut desk = app.source.borrow_mut();
                match job {
                    Ok(Some(job)) => {
                        desk.start(app.ai.clone(), Task::Read(path, year), |ai, stop| Done::Read(job.run(ai, stop)))
                    }
                    end => desk.finish(&path, year, end.map(|_| ())),
                }
            }
            Task::Sort(ids) => {
                let job = app.ledger.borrow().start_sorting(&ids, today);
                let mut desk = app.source.borrow_mut();
                match job {
                    Ok(job) => desk.start(app.ai.clone(), Task::Sort(ids), |ai, stop| Done::Sorted(job.run(ai, stop))),
                    Err(e) => desk.error = e.to_string(),
                }
            }
        }
    }
}

fn pulse(app: &App) {
    let mut ended = vec![];
    app.source.borrow_mut().runs.retain_mut(|run| {
        let done = match run.from.try_recv() {
            Err(TryRecvError::Empty) => return true,
            Ok(done) => Some(done),
            Err(TryRecvError::Disconnected) => None,
        };
        let none = Task::Sort(vec![]);
        ended.push((std::mem::replace(&mut run.task, none), done));
        false
    });
    if ended.is_empty() {
        return;
    }
    for (task, done) in ended {
        end(app, task, done);
    }
    next(app);
    app.refresh();
    let mut desk = app.source.borrow_mut();
    if !desk.runs.is_empty() {
        return;
    }
    desk.pulse.stop();
    let made = desk.made.take();
    drop(desk);
    // 待っていた人には、できた下書きを見せる。ほかの画面を見ていれば、動かさない
    app.with(|window| {
        if let Some(set) = made.filter(|set| window.get_page() == 4 && review::has(app, *set)) {
            window.global::<ReviewData>().invoke_open_set(set as i32);
        }
    });
}

/// 終わった1つを帳簿に残す
fn end(app: &App, task: Task, done: Option<Done>) {
    let broken = || Error::Ai("途中で止まりました。もう一度試してください".into());
    match task {
        Task::Read(path, year) => {
            let read = if let Some(Done::Read(read)) = done { read } else { Err(broken()) };
            let saved = read.and_then(|s| app.ledger.borrow_mut().save_read(&s));
            app.source.borrow_mut().finish(&path, year, saved.map(|_| ()));
        }
        Task::Sort(_) => {
            let sorted = if let Some(Done::Sorted(sorted)) = done { sorted } else { Err(broken()) };
            let saved = sorted.and_then(|s| app.ledger.borrow_mut().save_sorted(&s));
            let mut desk = app.source.borrow_mut();
            match saved {
                Ok(set) => desk.made = desk.made.or(Some(set)),
                Err(Error::Stopped) => {}
                Err(e) => desk.error = e.to_string(),
            }
        }
    }
}

fn listen(app: &Rc<App>) {
    next(app);
    update(app);
    let timer = app.source.borrow().pulse.clone();
    let a = Rc::downgrade(app);
    timer.start(TimerMode::Repeated, Duration::from_millis(100), move || {
        if let Some(app) = a.upgrade() {
            pulse(&app);
        }
    });
}

/// 動いているAIを止め、終わるまで待つ
pub fn stop(app: &App) {
    let mut desk = app.source.borrow_mut();
    desk.queue.clear();
    desk.passing.retain(|p| !p.busy());
    let runs = std::mem::take(&mut desk.runs);
    drop(desk);
    runs.iter().for_each(|run| run.stop.store(true, Ordering::Relaxed));
    for run in runs {
        let _ = run.thread.join();
    }
}

/// 写真かPDFか。中身を読む前に、どちらの一覧に出すかを決める
fn is_paper(path: &Path) -> bool {
    let kind = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    PAPERS.contains(&kind.as_str())
}

/// `table` なら、写真やPDFでも明細の一覧に出しておく。どちらなのかは、読むと決まる
fn add(app: &Rc<App>, paths: Vec<PathBuf>, table: bool) {
    let year = app.year.get();
    let mut desk = app.source.borrow_mut();
    desk.error.clear();
    // 読めなかったものは、入れ直すか、自分で外すまで残す
    desk.passing.retain(|p| p.state != SAME && (p.busy() || !paths.contains(&p.path)));
    for path in paths {
        let receipt = !table && is_paper(&path);
        desk.passing.push(Passing { path: path.clone(), year, receipt, state: WAITING, note: String::new() });
        desk.queue.push_back(Task::Read(path, year));
    }
    drop(desk);
    listen(app);
}

/// 窓に落としたファイルを受け取る。落とした場所ではなく、種類で分ける
fn take_drops(app: &Rc<App>, window: &AppWindow) {
    let a = Rc::downgrade(app);
    let dropped: Rc<RefCell<Vec<PathBuf>>> = Rc::default();
    window.window().on_winit_window_event(move |_, event| {
        let Some(app) = a.upgrade() else { return EventResult::Propagate };
        let Some(window) = app.window.upgrade() else { return EventResult::Propagate };
        let data = window.global::<SourceData>();
        let open = window.global::<AiData>().get_connected()
            && !data.get_sorting()
            && !window.global::<YearData>().get_closed();
        match event {
            WindowEvent::HoveredFile(path) if open => {
                window.set_page(4);
                // 写真とPDFは、領収書のことも明細のこともある
                data.set_dropping(data.get_dropping() | if is_paper(path) { 3 } else { 2 });
            }
            WindowEvent::HoveredFileCancelled => data.set_dropping(0),
            WindowEvent::DroppedFile(path) => {
                data.set_dropping(0);
                if open {
                    // 1つずつ届くので、そろってからまとめて入れる
                    if dropped.borrow().is_empty() {
                        let dropped = dropped.clone();
                        Timer::single_shot(Duration::ZERO, move || add(&app, dropped.take(), false));
                    }
                    dropped.borrow_mut().push(path.clone());
                }
            }
            _ => {}
        }
        EventResult::Propagate
    });
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    take_drops(app, window);
    let data = window.global::<SourceData>();
    let a = app.clone();
    data.on_pick_files(move |receipt| {
        let Some(window) = a.window.upgrade() else { return };
        let dialog = rfd::FileDialog::new().set_parent(&window.window().window_handle());
        let dialog = if receipt {
            dialog.add_filter("写真とPDF", &PAPERS)
        } else {
            dialog.add_filter("明細", &[&TABLES[..], &PAPERS].concat())
        };
        if let Some(paths) = dialog.pick_files() {
            add(&a, paths, !receipt);
        }
    });
    let a = app.clone();
    data.on_sort_files(move || {
        let sources = a.ledger.borrow().sources(a.year.get()).unwrap_or_default();
        let mut desk = a.source.borrow_mut();
        desk.error.clear();
        desk.passing.retain(|p| p.state != SAME);
        // 一覧は新しい順なので、入れた順に戻す
        let (papers, books): (Vec<_>, Vec<_>) =
            sources.iter().rev().filter(|s| ready(s)).partition(|s| s.kind == SourceKind::Receipt);
        desk.queue.extend(books.iter().map(|s| Task::Sort(vec![s.id])));
        if !papers.is_empty() {
            desk.queue.push_back(Task::Sort(papers.iter().map(|s| s.id).collect()));
        }
        drop(desk);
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
        a.source.borrow_mut().error = chosen.err().map(|e| e.to_string()).unwrap_or_default();
        update(&a);
    });
    let a = app.clone();
    data.on_remove_file(move |id| {
        let mut desk = a.source.borrow_mut();
        if id < 0 {
            let at = desk.passing.iter().enumerate().position(|(i, p)| passing_id(i) == id && !p.busy());
            at.map(|i| desk.passing.remove(i));
        } else {
            let removed = a.ledger.borrow_mut().remove_source(id.into());
            desk.error = removed.err().map(|e| e.to_string()).unwrap_or_default();
        }
        drop(desk);
        update(&a);
    });
}
