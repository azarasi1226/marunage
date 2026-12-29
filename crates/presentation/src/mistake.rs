//! ミスチェックの、表記ゆれと二重登録。
use super::{App, day, list, yen};
use crate::ui::{self, Data, Kept};
use application::{Double, DoubleView, Ledger, Mistakes, Month, Recurring, RecurringKey, Result, Typo, TypoView};
use slint::SharedString;
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct Desk {
    shown: Mistakes,
    last: Option<Deed>,
    /// 直前に押したとき
    at: Option<Instant>,
}

/// 直前にしたこと。元に戻すときに使う
pub enum Deed {
    Aligned(Typo),
    /// 「このままでいい」。`false` なら、除外済みから戻した
    KeptTypo(Typo, bool),
    /// 消した仕訳の番号
    Removed(i64),
    KeptDouble(Double, bool),
    /// 抜けていた月に入れた仕訳の番号
    Filled(i64),
    /// 「この月はなし」。`false` なら、抜けに戻した
    Skipped(Recurring, Month, bool),
    /// 「この行を出さない」。`false` なら、除外済みから戻した
    Hidden(RecurringKey, bool),
}

/// 知らせる言葉と、元に戻せること
pub type Told = Result<(String, Option<Deed>)>;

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
            Self::Filled(no) => ledger.remove(*no, 1, ""),
            Self::Skipped(item, month, skip) => ledger.skip_month(item, *month, !skip),
            Self::Hidden(key, hide) => ledger.hide_item(key, !hide),
        }
    }
}

fn typo(view: &TypoView) -> ui::Typo {
    let [head, was, now, tail] = view.parts.each_ref().map(Into::into);
    ui::Typo { head, was, now, tail, few: view.typo.entries.len() as i32, many: view.typo.often as i32 }
}

fn double(view: &DoubleView) -> ui::Double {
    let twin = |b: &application::Booked| ui::Twin {
        date: day(&b.item.date.to_string()),
        name: (&b.item.summary).into(),
        accounts: (&view.accounts).into(),
        amount: yen(b.item.amount),
    };
    ui::Double { entries: list(view.double.entries.iter().map(twin)) }
}

pub fn show(app: &App, data: &Data) -> Result<()> {
    let found = app.ledger.borrow().mistakes(app.year.get())?;
    data.set_typos(list(found.typos.iter().map(typo)));
    data.set_doubles(list(found.doubles.iter().map(double)));
    let hidden = app.recurrings.borrow();
    let typos = found.kept_typos.iter().map(|t| Kept {
        kind: 0,
        name: format!("{} と {}", t.name, t.right).into(),
        reason: SharedString::default(),
    });
    let doubles = found.kept_doubles.iter().filter_map(|d| {
        let first = &d.entries.first()?.item;
        let names: Vec<_> = d.entries.iter().map(|b| b.item.summary.as_str()).collect();
        let reason = format!("{}　{}円", day(&first.date.to_string()), yen(first.amount));
        Some(Kept { kind: 1, name: names.join(" と ").into(), reason: reason.into() })
    });
    let rows = hidden.hidden.iter().map(|h| Kept { kind: 2, name: (&h.name).into(), reason: (&h.accounts).into() });
    data.set_kept(list(typos.chain(doubles).chain(rows)));
    let counts = [found.kept_typos.len(), found.kept_doubles.len(), hidden.hidden.len()];
    data.set_kept_counts(list(counts.map(|n| n as i32)));
    app.mistakes.borrow_mut().shown = found;
    Ok(())
}

/// 除外済みの `i` 番目を、要確認に戻す。並びは [`show`] と同じ
fn put_back(app: &App, i: usize) -> Option<Told> {
    let desk = app.mistakes.borrow();
    if desk.hurried() {
        return None;
    }
    let (typos, doubles) = (&desk.shown.kept_typos, &desk.shown.kept_doubles);
    let deed = if let Some(typo) = typos.get(i) {
        Deed::KeptTypo(typo.clone(), false)
    } else if let Some(double) = doubles.get(i - typos.len()) {
        Deed::KeptDouble(double.clone(), false)
    } else {
        Deed::Hidden(app.recurrings.borrow().hidden.get(i - typos.len() - doubles.len())?.key.clone(), false)
    };
    let mut ledger = app.ledger.borrow_mut();
    let done = match &deed {
        Deed::KeptTypo(typo, keep) => ledger.keep_typo(typo, *keep),
        Deed::KeptDouble(double, keep) => ledger.keep_double(double, *keep),
        Deed::Hidden(key, hide) => ledger.hide_item(key, *hide),
        _ => return None,
    };
    Some(done.map(|()| ("要確認に戻しました".into(), Some(deed))))
}

/// したことか、できなかった理由を知らせて、帳簿を読み直す
pub fn tell(app: &App, done: Told) {
    let (text, last) = done.unwrap_or_else(|e| (e.to_string(), None));
    app.with(|_, data| {
        data.set_mistake_notice(text.into());
        data.set_mistake_undo(last.is_some());
    });
    {
        let mut desk = app.mistakes.borrow_mut();
        (desk.last, desk.at) = (last, Some(Instant::now()));
    }
    app.refresh();
}

/// 年を切り替えるか締めたら、前の年でしたことは戻せないようにする
pub fn forget(app: &App) {
    app.mistakes.borrow_mut().last = None;
    app.with(|_, data| {
        data.set_mistake_notice("".into());
        data.set_mistake_undo(false);
    });
}

pub fn wire(app: &Rc<App>, data: &Data) {
    let on_typo = |f: fn(&mut Ledger, Typo) -> Told| {
        let a = app.clone();
        move |i| {
            let desk = a.mistakes.borrow();
            let found = desk.shown.typos.get(i as usize).filter(|_| !desk.hurried()).map(|t| t.typo.clone());
            drop(desk);
            let Some(typo) = found else { return };
            let done = f(&mut a.ledger.borrow_mut(), typo);
            tell(&a, done);
        }
    };
    data.on_align_typo(on_typo(|ledger, typo| {
        ledger.align_typo(&typo)?;
        Ok((format!("{}件を「{}」にそろえました", typo.entries.len(), typo.right), Some(Deed::Aligned(typo))))
    }));
    data.on_keep_typo(on_typo(|ledger, typo| {
        ledger.keep_typo(&typo, true)?;
        Ok((format!("「{}」と「{}」を除外しました", typo.name, typo.right), Some(Deed::KeptTypo(typo, true))))
    }));
    let pick = |a: &App, i: i32| {
        let desk = a.mistakes.borrow();
        desk.shown.doubles.get(i as usize).filter(|_| !desk.hurried()).map(|d| d.double.clone())
    };
    let a = app.clone();
    data.on_remove_double(move |i, n| {
        let Some(b) = pick(&a, i).and_then(|d| d.entries.into_iter().nth(n as usize)) else { return };
        let removed = a.ledger.borrow_mut().remove(b.no, b.rev, "二重登録");
        tell(&a, removed.map(|()| (format!("「{}」を消しました", b.item.summary), Some(Deed::Removed(b.no)))));
    });
    let a = app.clone();
    data.on_keep_double(move |i| {
        let Some(double) = pick(&a, i) else { return };
        let kept = a.ledger.borrow_mut().keep_double(&double, true);
        tell(
            &a,
            kept.map(|()| (format!("{}件を除外しました", double.entries.len()), Some(Deed::KeptDouble(double, true)))),
        );
    });
    let a = app.clone();
    data.on_unkeep(move |i| {
        let Some(told) = usize::try_from(i).ok().and_then(|i| put_back(&a, i)) else { return };
        tell(&a, told);
    });
    let a = app.clone();
    data.on_undo_mistake(move || {
        let Some(last) = a.mistakes.borrow_mut().last.take() else { return };
        let undone = last.undo(&mut a.ledger.borrow_mut());
        tell(&a, undone.map(|()| ("元に戻しました".into(), None)));
    });
}
