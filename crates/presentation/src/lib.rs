//! 画面(Slint)。入力を渡して機能を呼び、返ってきたものを表示するだけ。
//! 決まりや計算をここに書かない。
use application::{
    Accent, Account, Ai, AutoEntryView, Backup, Ledger, Place, Printer, Recurrings, Result, SourceFiles, Theme,
    format_yen,
};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel, Weak};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};
use ui::{AppWindow, Data};

mod accounts;
mod backup;
mod books;
mod chat;
mod journal;
mod missing;
mod mistake;
mod print;
pub mod review;
mod settings;
mod source;
pub mod split;

/// 画面ファイルから作られる型。モックも同じものを使う
pub mod ui {
    slint::include_modules!();
}

pub struct Today {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

/// まだ保存していない、打った内容
enum Typing {
    /// 画面での科目の番号と、割合
    Ratio(i32, SharedString),
    Stock(SharedString),
}

struct App {
    window: Weak<AppWindow>,
    ledger: RefCell<Ledger>,
    today: Today,
    year: Cell<u16>,
    /// 画面では、科目をこの並びの番号で指す
    accounts: RefCell<Vec<Account>>,
    places: Vec<Place>,
    /// 今の年の自動の仕訳
    auto: RefCell<Vec<AutoEntryView>>,
    /// 直前に消した仕訳
    deleted: Cell<Option<i64>>,
    /// 設定で開いている科目に選べる場所
    choices: RefCell<Vec<Place>>,
    /// 打っている途中の、割合か在庫
    typing: RefCell<Option<Typing>>,
    /// 開始残高の、見ている版
    opening_rev: Cell<i64>,
    /// 一覧に出しているバックアップ
    backups: RefCell<Vec<Backup>>,
    /// ミスチェックに出している、抜け漏れ
    recurrings: RefCell<Recurrings>,
    /// 最後に登録した仕訳の番号
    entered: Cell<i64>,
    mistakes: RefCell<mistake::Desk>,
    review: RefCell<review::Desk>,
    /// 最後に読んだときの、ほかのソフトによる変更の数
    outside: Cell<i64>,
    talk: RefCell<chat::Talk>,
    intake: RefCell<source::Intake>,
    print: RefCell<print::Desk>,
}

/// 画面を開き、閉じられるまで動かす
pub fn run(
    ledger: Ledger,
    ai: Arc<dyn Ai>,
    files: Arc<dyn SourceFiles>,
    printer: Arc<dyn Printer>,
    today: Today,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let window = AppWindow::new()?;
    let data = window.global::<Data>();
    data.set_claude(false);
    review::clear(&data);
    window.set_page(1);
    window.set_chat(false);
    if let Some(theme) = ledger.saved_theme()? {
        window.set_theme(if theme == Theme::Dark { 2 } else { 1 });
    }
    let accent = ledger.saved_accent()?;
    window.set_accent(Accent::ALL.iter().position(|a| *a == accent).unwrap_or(0) as i32);
    // 申告が終わるころまでは、前の年から始める
    let last = today.year - 1;
    let year = if today.month <= 3 && ledger.start_year()?.is_some_and(|y| y <= last) { last } else { today.year };
    let app = Rc::new(App {
        window: window.as_weak(),
        places: ledger.places()?,
        ledger: RefCell::new(ledger),
        today,
        year: Cell::new(year),
        accounts: RefCell::default(),
        auto: RefCell::default(),
        deleted: Cell::default(),
        choices: RefCell::default(),
        typing: RefCell::default(),
        opening_rev: Cell::default(),
        backups: RefCell::default(),
        recurrings: RefCell::default(),
        entered: Cell::default(),
        mistakes: RefCell::default(),
        review: RefCell::default(),
        outside: Cell::default(),
        talk: RefCell::new(chat::Talk::new(ai.clone())),
        intake: RefCell::new(source::Intake::new(ai, files)),
        print: RefCell::new(print::Desk::new(printer)),
    });
    accounts::wire(&app, &data);
    journal::wire(&app, &data);
    missing::wire(&app, &data);
    mistake::wire(&app, &data);
    review::wire(&app, &data);
    books::wire(&app, &data);
    print::wire(&app, &data);
    settings::wire(&app, &data);
    backup::wire(&app, &data);
    split::wire(&window);
    chat::wire(&app, &data);
    source::wire(&app, &data);
    source::take_drops(&app, &window);
    app.load(true)?;
    // 承認待ちがなければ、仕訳から始める
    window.set_page(i32::from(data.get_waiting() == 0));
    data.set_ledger(app.index_of("普通預金"));
    // AIが案を出したら、開いたままの画面にも出す
    let watcher = slint::Timer::default();
    let a = app.clone();
    watcher.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(1), move || {
        let now = a.ledger.borrow().outside_changes();
        if now.is_ok_and(|n| n != a.outside.get()) {
            a.refresh();
        }
    });
    window.run()?;
    app.keep_typed();
    chat::stop(&app);
    source::stop(&app);
    Ok(())
}

impl App {
    /// 画面に触る。閉じる途中なら何もしない
    fn with(&self, f: impl FnOnce(&AppWindow, &Data)) {
        if let Some(window) = self.window.upgrade() {
            f(&window, &window.global::<Data>());
        }
    }

    /// 帳簿を読み直して、画面をそろえる。`settings` なら、設定の入力欄も作り直す
    fn load(&self, settings: bool) -> Result<()> {
        self.outside.set(self.ledger.borrow().outside_changes()?);
        *self.accounts.borrow_mut() = self.ledger.borrow().all_accounts()?;
        let mut result = Ok(());
        self.with(|_, data| {
            result = (|| {
                accounts::show(self, data)?;
                books::show(self, data)?;
                journal::show(self, data)?;
                missing::show(self, data)?;
                mistake::show(self, data)?;
                review::show(self, data)?;
                chat::show(self, data)?;
                source::show(self, data)?;
                if settings {
                    settings::show(self, data)?;
                    backup::show(self, data);
                }
                Ok(())
            })();
            data.set_version(data.get_version() + 1);
        });
        result
    }

    /// 打った内容が残っていれば保存する。保存できなければ `false`
    fn keep_typed(&self) -> bool {
        let typed = self.typing.take();
        match typed {
            Some(Typing::Ratio(account, text)) => settings::set_ratio(self, account, &text),
            Some(Typing::Stock(text)) => books::set_stock(self, &text),
            None => true,
        }
    }

    fn refresh(&self) {
        self.reload(false);
    }

    fn reload(&self, settings: bool) {
        let fault = self.load(settings).err().map(|e| e.to_string()).unwrap_or_default();
        self.with(|_, data| data.set_fault(fault.into()));
    }

    /// 画面での科目の番号から、帳簿での番号を出す。選んでいなければ0
    fn account_id(&self, index: i32) -> i64 {
        usize::try_from(index).ok().and_then(|i| self.accounts.borrow().get(i).map(|a| a.id)).unwrap_or(0)
    }

    fn index(&self, id: i64) -> i32 {
        self.accounts.borrow().iter().position(|a| a.id == id).map_or(-1, |i| i as i32)
    }

    fn index_of(&self, name: &str) -> i32 {
        self.accounts.borrow().iter().position(|a| a.name == name).map_or(-1, |i| i as i32)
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
