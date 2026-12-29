//! PDFにする前に、紙面を見て、入れる表を選ぶところ。
use super::{App, list, year};
use crate::ui::{AppWindow, PrintData, Sheet as Row, YearData};
use application::{Date, Error, Pages, Printer, Printout, Result, Sheet};
use slint::{ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode};
use std::{
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc,
        mpsc::{Receiver, TryRecvError, channel},
    },
    thread,
    time::Duration,
};

type Made = Result<Box<dyn Pages>>;

/// 開いている紙面。閉じている間は `printout` がない
pub struct Desk {
    printer: Arc<dyn Printer>,
    printout: Option<Arc<Printout>>,
    /// 入れる表。[`Sheet::ALL`] の順
    on: [bool; 4],
    pages: Option<Box<dyn Pages>>,
    /// 作っている紙面。選び直したら、前のものは受け取らない
    from: Option<Receiver<Made>>,
    pulse: Rc<Timer>,
    /// 前に保存したフォルダ
    folder: Option<PathBuf>,
}

impl Desk {
    pub fn new(printer: Arc<dyn Printer>) -> Self {
        let (printout, pages, from, folder) = Default::default();
        Self { printer, printout, on: [true; 4], pages, from, pulse: Rc::default(), folder }
    }

    fn chosen(&self) -> Vec<Sheet> {
        Sheet::ALL.into_iter().zip(self.on).filter(|(_, on)| *on).map(|(s, _)| s).collect()
    }
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<PrintData>();
    let a = app.clone();
    data.on_ask_print(move || {
        if !a.keep_typed() {
            return;
        }
        a.with(|window| match window.global::<YearData>().get_behind() {
            0 => window.global::<PrintData>().invoke_print(),
            behind => match year::remains(&a, window, behind as u16) {
                Ok(()) => window.global::<PrintData>().set_printing(true),
                Err(e) => a.fault(e),
            },
        });
    });
    let a = app.clone();
    data.on_print(move || {
        let made = Date::new(a.today.year, a.today.month, a.today.day);
        let printout = made.and_then(|made| a.ledger.borrow().printout(a.year.get(), made));
        a.with(|window| match printout {
            Ok(printout) => {
                let mut desk = a.print.borrow_mut();
                desk.printout = Some(Arc::new(printout));
                desk.on = [true; 4];
                drop(desk);
                window.global::<PrintData>().set_previewing(true);
                arrange(&a);
            }
            Err(e) => a.fault(e),
        });
    });
    let a = app.clone();
    data.on_toggle(move |i| {
        if let Some(on) = a.print.borrow_mut().on.get_mut(i as usize) {
            *on = !*on;
        }
        arrange(&a);
    });
    let a = app.clone();
    data.on_picture(move |page, height, _| {
        let desk = a.print.borrow();
        let picture = desk.pages.as_ref().and_then(|p| p.picture(page as usize, height as u32));
        let Some(p) = picture else { return Image::default() };
        let pixels = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&p.pixels, p.width, p.height);
        Image::from_rgba8_premultiplied(pixels)
    });
    let a = app.clone();
    data.on_save(move || save(&a));
    let a = app.clone();
    data.on_close(move || {
        let mut desk = a.print.borrow_mut();
        desk.pulse.stop();
        (desk.printout, desk.pages, desk.from) = Default::default();
        drop(desk);
        a.with(|window| window.global::<PrintData>().set_previewing(false));
        show(&a);
    });
}

/// 選んだ表で、紙面を作り直す。仕訳が多いと時間がかかるので、画面を止めない
fn arrange(app: &Rc<App>) {
    let mut desk = app.print.borrow_mut();
    let Some(printout) = desk.printout.clone() else { return };
    let chosen = desk.chosen();
    desk.pulse.stop();
    if chosen.is_empty() {
        (desk.pages, desk.from) = Default::default();
    } else {
        let (to, from) = channel();
        let printer = desk.printer.clone();
        thread::spawn(move || to.send(printer.print(&printout, &chosen)));
        desk.from = Some(from);
        let a = Rc::downgrade(app);
        desk.pulse.start(TimerMode::Repeated, Duration::from_millis(30), move || {
            if let Some(app) = a.upgrade() {
                take(&app);
            }
        });
    }
    drop(desk);
    note(app, Ok(String::new()));
    show(app);
}

/// できた紙面を受け取る
fn take(app: &App) {
    let mut desk = app.print.borrow_mut();
    let made = match desk.from.as_ref().map(|from| from.try_recv()) {
        None | Some(Err(TryRecvError::Empty)) => return,
        Some(Ok(made)) => made,
        Some(Err(TryRecvError::Disconnected)) => Err(Error::Print("途中で止まりました".into())),
    };
    desk.pulse.stop();
    desk.from = None;
    let failed = match made {
        Ok(pages) => {
            desk.pages = Some(pages);
            None
        }
        Err(e) => {
            desk.pages = None;
            Some(e)
        }
    };
    drop(desk);
    if let Some(e) = failed {
        note(app, Err(e));
    }
    show(app);
}

fn show(app: &App) {
    let desk = app.print.borrow();
    let count = desk.pages.as_ref().map_or(0, |p| p.count());
    // 作り直している間は、前の紙面の場所のままにして、押せないようにする
    let starts = desk.pages.as_ref().filter(|_| desk.from.is_none()).map_or(&[][..], |p| p.starts());
    let mut at = 0;
    let rows = Sheet::ALL.iter().zip(desk.on).map(|(sheet, on)| {
        let start = if on { starts.get(at) } else { None };
        at += usize::from(on);
        let end = starts.get(at).copied().unwrap_or(count);
        Row { name: sheet.name().into(), on, start: start.map_or(-1, |n| *n as i32), end: end as i32 }
    });
    let rows: Vec<_> = rows.collect();
    let making = desk.from.is_some();
    drop(desk);
    app.with(|window| {
        let data = window.global::<PrintData>();
        data.set_making(making);
        data.set_sheets(list(rows));
        data.set_pages(count as i32);
        data.set_version(data.get_version() + 1);
    });
}

fn note(app: &App, end: Result<String>) {
    app.with(|window| {
        let data = window.global::<PrintData>();
        data.set_failed(end.is_err());
        data.set_note(end.unwrap_or_else(|e| e.to_string()).into());
    });
}

fn save(app: &App) {
    let Some(window) = app.window.upgrade() else { return };
    let desk = app.print.borrow();
    let Some(printout) = &desk.printout else { return };
    let name = printout.file_name(&desk.chosen());
    let folder = desk.folder.clone();
    drop(desk);
    let mut dialog = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).set_file_name(name);
    if let Some(folder) = folder {
        dialog = dialog.set_directory(folder);
    }
    // 同じ名前のファイルがあれば、この窓が置き換えてよいかを聞く
    let Some(path) = dialog.set_parent(&window.window().window_handle()).save_file() else { return };
    let mut desk = app.print.borrow_mut();
    let Some(pages) = &desk.pages else { return };
    let saved = pages.save(&path);
    desk.folder = path.parent().map(Into::into);
    drop(desk);
    note(app, saved.map(|()| "保存しました".into()));
}
