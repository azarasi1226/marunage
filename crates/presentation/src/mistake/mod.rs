//! ミスチェック。確かめることごとに1つのファイルにし、除外済みと、元に戻すのはここに置く。
use super::{App, day, list, yen};
use crate::ui::{AppWindow, Kept, MistakeData};
use application::{Double, EntryNo, Ledger, Mistakes, Month, Recurring, RecurringKey, Recurrings, Result, Rev, Typo};
use slint::{ComponentHandle, SharedString};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

mod double;
pub mod missing;
mod typo;

#[derive(Default)]
pub struct Desk {
    shown: Mistakes,
    /// 決まって来るものと、その抜け漏れ
    pub recurrings: Recurrings,
    last: Option<Deed>,
    /// 直前に押したとき
    at: Option<Instant>,
}

/// 直前にしたこと。元に戻すときに使う
enum Deed {
    /// 表記をそろえた
    Aligned(Typo),
    /// 「このままでいい」。`false` なら、除外済みから戻した
    KeptTypo(Typo, bool),
    /// 消した仕訳の番号
    Removed(EntryNo),
    /// 「二重ではない」。`false` なら、除外済みから戻した
    KeptDouble(Double, bool),
    /// 抜けていた月に入れた仕訳の番号
    Filled(EntryNo),
    /// 「この月はなし」。`false` なら、抜けに戻した
    Skipped(Recurring, Month, bool),
    /// 「この行を出さない」。`false` なら、除外済みから戻した
    Hidden(RecurringKey, bool),
}

/// 知らせる言葉と、元に戻せること
type Told = Result<(String, Option<Deed>)>;

impl Desk {
    /// 押すと行が詰まり、同じ場所に別のボタンが来る。続けて2回押したときの2回目は聞かない
    fn hurried(&self) -> bool {
        self.at.is_some_and(|at| at.elapsed() < Duration::from_millis(600))
    }
}

impl Deed {
    fn undo(&self, ledger: &mut Ledger) -> Result<()> {
        match self {
            Self::Aligned(typo) => ledger.undo_align(typo),
            Self::KeptTypo(typo, keep) => ledger.keep_typo(typo, !keep),
            Self::Removed(no) => ledger.restore(*no),
            Self::KeptDouble(double, keep) => ledger.keep_double(double, !keep),
            Self::Filled(no) => ledger.remove(*no, Rev::FIRST, ""),
            Self::Skipped(item, month, skip) => ledger.skip_month(item, *month, !skip),
            Self::Hidden(key, hide) => ledger.hide_item(key, !hide),
        }
    }
}

pub fn show(app: &App, window: &AppWindow) -> Result<()> {
    let ledger = app.ledger.borrow();
    let mut desk = app.mistake.borrow_mut();
    desk.shown = ledger.mistakes(app.year.get())?;
    desk.recurrings = missing::find(app, &ledger, app.year.get())?;
    typo::show(window, &desk.shown.typos);
    double::show(window, &desk.shown.doubles);
    missing::show(app, window, &desk.recurrings);
    show_kept(window, &desk);
    Ok(())
}

fn show_kept(window: &AppWindow, desk: &Desk) {
    let (typos, doubles, hidden) = (&desk.shown.kept_typos, &desk.shown.kept_doubles, &desk.recurrings.hidden);
    let counts = [typos.len(), doubles.len(), hidden.len()];
    let typos = typos.iter().map(|t| Kept {
        kind: 0,
        name: format!("{} と {}", t.name, t.right).into(),
        reason: SharedString::default(),
    });
    let doubles = doubles.iter().filter_map(|d| {
        let first = &d.entries.first()?.item;
        let names: Vec<_> = d.entries.iter().map(|b| b.item.summary.as_str()).collect();
        let reason = format!("{}　{}円", day(&first.date.to_string()), yen(first.amount));
        Some(Kept { kind: 1, name: names.join(" と ").into(), reason: reason.into() })
    });
    let hidden = hidden.iter().map(|h| Kept { kind: 2, name: (&h.name).into(), reason: (&h.accounts).into() });
    let data = window.global::<MistakeData>();
    data.set_kept(list(typos.chain(doubles).chain(hidden)));
    data.set_kept_counts(list(counts.map(|n| n as i32)));
}

/// 除外済みの `i` 番目を、要確認に戻す。並びは [`show_kept`] と同じ
fn put_back(app: &App, i: usize) -> Option<Told> {
    let desk = app.mistake.borrow();
    if desk.hurried() {
        return None;
    }
    let (typos, doubles) = (&desk.shown.kept_typos, &desk.shown.kept_doubles);
    let mut ledger = app.ledger.borrow_mut();
    let (done, deed) = if let Some(typo) = typos.get(i) {
        (ledger.keep_typo(typo, false), Deed::KeptTypo(typo.clone(), false))
    } else if let Some(double) = doubles.get(i - typos.len()) {
        (ledger.keep_double(double, false), Deed::KeptDouble(double.clone(), false))
    } else {
        let key = &desk.recurrings.hidden.get(i - typos.len() - doubles.len())?.key;
        (ledger.hide_item(key, false), Deed::Hidden(key.clone(), false))
    };
    Some(done.map(|()| ("要確認に戻しました".into(), Some(deed))))
}

/// したことか、できなかった理由を知らせて、帳簿を読み直す
fn tell(app: &App, done: Told) {
    let (text, last) = done.unwrap_or_else(|e| (e.to_string(), None));
    app.with(|window| {
        let data = window.global::<MistakeData>();
        data.set_notice(text.into());
        data.set_can_undo(last.is_some());
    });
    {
        let mut desk = app.mistake.borrow_mut();
        (desk.last, desk.at) = (last, Some(Instant::now()));
    }
    app.refresh();
}

/// 年を切り替えるか締めたら、前の年でしたことは戻せないようにする
pub fn forget(app: &App) {
    app.mistake.borrow_mut().last = None;
    app.with(|window| {
        let data = window.global::<MistakeData>();
        data.set_notice("".into());
        data.set_can_undo(false);
    });
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    typo::wire(app, window);
    double::wire(app, window);
    missing::wire(app, window);
    let data = window.global::<MistakeData>();
    let a = app.clone();
    data.on_unkeep(move |i| {
        let Some(told) = usize::try_from(i).ok().and_then(|i| put_back(&a, i)) else { return };
        tell(&a, told);
    });
    let a = app.clone();
    data.on_undo(move || {
        let Some(last) = a.mistake.borrow_mut().last.take() else { return };
        let undone = last.undo(&mut a.ledger.borrow_mut());
        tell(&a, undone.map(|()| ("元に戻しました".into(), None)));
    });
}
