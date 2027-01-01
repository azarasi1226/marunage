//! 画面(Slint)。入力を渡して機能を呼び、返ってきたものを表示するだけ。
//! 決まりや計算をここに書かない。
use application::{
    Account, AccountId, Ai, Date, Error, Ledger, Printer, Result, SourceFiles, Standard, format_yen, is_closed,
};
use slint::{
    ComponentHandle, LogicalPosition, Model, ModelRc, SharedString, Timer, TimerMode, VecModel, Weak,
    platform::{PointerEventButton, WindowEvent},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::Duration,
};
use ui::{AppWindow, Data, Held, Page, Renaming, ReviewData};

mod accounts;
mod ai;
pub mod amount;
mod backup;
mod books;
mod chat;
mod journal;
mod mistake;
mod opening;
mod print;
mod ratio;
pub mod review;
mod source;
pub mod split;
mod theme;
mod toast;
mod year;

/// 画面ファイルから作られる型。モックも同じものを使う
pub mod ui {
    slint::include_modules!();
}

/// どの画面でも使うものと、画面ごとの持ち物
struct App {
    window: Weak<AppWindow>,
    ledger: RefCell<Ledger>,
    ai: Arc<dyn Ai>,
    files: Arc<dyn SourceFiles>,
    today: Date,
    year: Cell<u16>,
    /// 画面では、科目をこの並びの番号で指す
    accounts: RefCell<Vec<Account>>,
    /// 最後に読んだときの、ほかのソフトによる変更の数
    outside: Cell<i64>,

    account: RefCell<accounts::Desk>,
    backup: RefCell<backup::Desk>,
    books: RefCell<books::Desk>,
    chat: RefCell<chat::Desk>,
    journal: RefCell<journal::Desk>,
    mistake: RefCell<mistake::Desk>,
    opening: RefCell<opening::Desk>,
    print: RefCell<print::Desk>,
    ratio: RefCell<ratio::Desk>,
    review: RefCell<review::Desk>,
    source: RefCell<source::Desk>,
    toast: RefCell<toast::Desk>,
}

/// 始められなかった理由を、小さな窓で知らせる
pub fn alert(why: &str) {
    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("まるなげ会計").set_description(why).show();
}

/// 画面を開き、閉じられるまで動かす
pub fn run(
    ledger: Ledger,
    ai: Arc<dyn Ai>,
    files: Arc<dyn SourceFiles>,
    printer: Arc<dyn Printer>,
    today: Date,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let window = AppWindow::new()?;
    // 申告が終わるころまでは、前の年から始める
    let last = today.year() - 1;
    let year = if today.month() <= 3 && ledger.start_year()?.is_some_and(|y| y <= last) { last } else { today.year() };
    let app = Rc::new(App {
        window: window.as_weak(),
        books: RefCell::new(books::Desk::new(ledger.books(year)?)),
        ledger: RefCell::new(ledger),
        ai,
        files,
        today,
        year: Cell::new(year),
        accounts: RefCell::default(),
        outside: Cell::default(),
        account: RefCell::default(),
        backup: RefCell::default(),
        chat: RefCell::default(),
        journal: RefCell::default(),
        mistake: RefCell::default(),
        opening: RefCell::default(),
        print: RefCell::new(print::Desk::new(printer)),
        ratio: RefCell::default(),
        review: RefCell::default(),
        source: RefCell::default(),
        toast: RefCell::default(),
    });
    theme::start(&app, &window)?;
    ai::start(&app, &window)?;
    let wires = [
        accounts::wire,
        ai::wire,
        backup::wire,
        books::wire,
        chat::wire,
        journal::wire,
        mistake::wire,
        opening::wire,
        print::wire,
        ratio::wire,
        review::wire,
        source::wire,
        theme::wire,
        toast::wire,
        year::wire,
    ];
    wires.iter().for_each(|wire| wire(&app, &window));
    amount::wire(&window);
    split::wire(&window);
    let a = app.clone();
    window.global::<Data>().on_keep_typed(move || {
        a.keep_typed();
    });
    let a = app.clone();
    window.global::<Data>().on_held(move || !a.can_leave());
    let weak = window.as_weak();
    window.global::<Renaming>().on_again(move |x, y| {
        let weak = weak.clone();
        // 名前が決まってから押す
        Timer::single_shot(Duration::ZERO, move || {
            let Some(window) = weak.upgrade() else { return };
            let (position, button) = (LogicalPosition::new(x, y), PointerEventButton::Left);
            window.window().dispatch_event(WindowEvent::PointerPressed { position, button });
            window.window().dispatch_event(WindowEvent::PointerReleased { position, button });
        });
    });
    app.load(true)?;
    // 承認待ちがなければ、仕訳から始める
    let waiting = window.global::<ReviewData>().get_waiting() > 0;
    window.set_page(if waiting { Page::Review } else { Page::Journal });
    // AIが案を出したら、開いたままの画面にも出す
    let watcher = Timer::default();
    let a = app.clone();
    watcher.start(TimerMode::Repeated, Duration::from_secs(1), move || {
        let now = a.ledger.borrow().outside_changes();
        if now.is_ok_and(|n| n != a.outside.get()) {
            a.refresh();
        }
    });
    let saving = backup::start(&app);
    window.run()?;
    saving.stop();
    app.keep_typed();
    chat::stop_all(&app);
    source::stop(&app);
    Ok(())
}

impl App {
    /// 画面に触る。閉じる途中なら何もしない
    fn with(&self, f: impl FnOnce(&AppWindow)) {
        if let Some(window) = self.window.upgrade() {
            f(&window);
        }
    }

    /// できなかった理由を、画面の上に出す
    fn fault(&self, why: impl ToString) {
        self.with(|window| window.global::<Data>().set_fault(why.to_string().into()));
    }

    /// 帳簿が変わったら、呼んでいるものを作り直してもらう
    fn watch(&self) {
        self.with(|window| {
            window.global::<Data>().get_version();
        });
    }

    /// 帳簿を読み直して、画面をそろえる。`settings` なら、設定の入力欄も作り直す
    fn load(&self, settings: bool) -> Result<()> {
        {
            let ledger = self.ledger.borrow();
            self.outside.set(ledger.outside_changes()?);
            *self.accounts.borrow_mut() = ledger.all_accounts()?;
            self.books.borrow_mut().now = ledger.books(self.year.get())?;
        }
        let Some(window) = self.window.upgrade() else { return Ok(()) };
        let shows = [
            year::show,
            accounts::show,
            books::show,
            journal::show,
            mistake::show,
            review::show,
            chat::show,
            source::show,
        ];
        let forms = [opening::show, ratio::show, backup::show];
        let result = shows.iter().chain(forms.iter().filter(|_| settings)).try_for_each(|show| show(self, &window));
        let data = window.global::<Data>();
        data.set_version(data.get_version() + 1);
        result
    }

    /// 1つの画面だけを描き直す
    fn redraw(&self, show: fn(&App, &AppWindow) -> Result<()>) {
        self.with(|window| {
            if let Err(e) = show(self, window) {
                self.fault(e);
            }
        });
    }

    /// 別のスレッドから届くものを、くり返し見に行く。止めるのは `timer.stop()`
    fn poll(self: &Rc<Self>, timer: &Timer, every: u64, look: fn(&App)) {
        let app = Rc::downgrade(self);
        timer.start(TimerMode::Repeated, Duration::from_millis(every), move || {
            if let Some(app) = app.upgrade() {
                look(&app);
            }
        });
    }

    /// 今の年でなければ、年も出す
    fn date(&self, date: &str) -> SharedString {
        match date.split_once('-') {
            Some((year, _)) if year != self.year.get().to_string() => format!("{year}/{}", day(date)).into(),
            _ => day(date),
        }
    }

    /// いまの年を締めたか
    fn closed(&self) -> Result<bool> {
        Ok(is_closed(self.ledger.borrow().closed_through()?, self.year.get()))
    }

    /// 1つだけの欄に打った内容が残っていれば保存する。保存できなければ `false`
    fn keep_typed(&self) -> bool {
        review::keep_typed(self);
        ratio::keep_typed(self) && books::keep_typed(self)
    }

    /// ほかへ移れるか。「保存」のある欄が書きかけなら、消さずにそこを見せて、2つのボタンに赤い枠を付ける
    fn can_leave(&self) -> bool {
        if !self.keep_typed() {
            return false;
        }
        let Some(window) = self.window.upgrade() else { return true };
        let (page, tab) = if review::held(self, &window) {
            (Page::Review, 0)
        } else if journal::held(&window) {
            (Page::Journal, 0)
        } else if opening::held(&window) {
            (Page::Settings, 0)
        } else if accounts::held(&window) {
            (Page::Settings, 1)
        } else {
            return true;
        };
        window.set_page(page);
        window.set_tab(tab);
        let held = window.global::<Held>();
        held.set_urge(held.get_urge() + 1);
        false
    }

    /// 閉じてよいか。書きかけの欄があれば1回だけ止め、もう一度閉じたら終わる
    fn can_quit(&self) -> bool {
        let Some(window) = self.window.upgrade() else { return true };
        let held = window.global::<Held>();
        if self.can_leave() || held.get_quitting() {
            return true;
        }
        held.set_quitting(true);
        false
    }

    fn refresh(&self) {
        self.reload(false);
    }

    fn reload(&self, settings: bool) {
        self.fault(self.load(settings).err().map(|e| e.to_string()).unwrap_or_default());
    }

    /// 画面での科目の番号から、帳簿での番号を出す。選んでいなければ `None`
    fn account_id(&self, index: i32) -> Option<AccountId> {
        usize::try_from(index).ok().and_then(|i| self.accounts.borrow().get(i).map(|a| a.id))
    }

    /// 科目を選んでいないとできないことに使う
    fn chosen(&self, index: i32) -> Result<AccountId> {
        self.account_id(index).ok_or(Error::NoAccount)
    }

    /// 画面での科目の番号。決まっていなければ -1
    fn index(&self, id: impl Into<Option<AccountId>>) -> i32 {
        let id = id.into();
        self.accounts.borrow().iter().position(|a| Some(a.id) == id).map_or(-1, |i| i as i32)
    }

    /// はじめからある科目の、画面での番号
    fn index_of(&self, standard: Standard) -> i32 {
        self.accounts.borrow().iter().position(|a| a.is(standard)).map_or(-1, |i| i as i32)
    }
}

/// `5,000` の形にする
fn yen(n: i64) -> SharedString {
    format_yen(n).trim_end_matches('円').into()
}

/// `2027-06-13` を `6/13` にする
fn day(date: &str) -> SharedString {
    let short = |s: &str| s.trim_start_matches('0').to_owned();
    match date.split('-').collect::<Vec<_>>()[..] {
        [_, m, d] => format!("{}/{}", short(m), short(d)).into(),
        _ => date.into(),
    }
}

fn list<T: Clone + 'static>(items: impl IntoIterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from_iter(items))
}

/// 変わったところだけを入れ替える。全部を作り直すと、一覧を送った位置が戻ってしまう
fn sync<T: Clone + PartialEq + 'static>(model: &VecModel<T>, new: Vec<T>) {
    let old: Vec<T> = model.iter().collect();
    let head = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let rest = old.len().min(new.len()) - head;
    let tail = old.iter().rev().zip(new.iter().rev()).take(rest).take_while(|(a, b)| a == b).count();
    let (from, to) = (old.len() - tail, new.len() - tail);
    let same = (from - head).min(to - head);
    for (i, row) in new.iter().enumerate().skip(head).take(same) {
        model.set_row_data(i, row.clone());
    }
    for _ in head + same..from {
        model.remove(head + same);
    }
    for (i, row) in new.iter().enumerate().take(to).skip(head + same) {
        model.insert(i, row.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_makes_the_same_list() {
        let lists: [&[i32]; 7] = [&[], &[1], &[1, 2, 3], &[1, 3], &[2, 1, 3, 4], &[9, 9, 9], &[1, 2, 2, 3]];
        for from in lists {
            for to in lists {
                let model = VecModel::from(from.to_vec());
                sync(&model, to.to_vec());
                assert_eq!(model.iter().collect::<Vec<_>>(), to, "{from:?}");
            }
        }
        assert_eq!((day("2027-06-03").as_str(), yen(-1234).as_str()), ("6/3", "-1,234"));
    }
}
