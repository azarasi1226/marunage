//! 仕訳の一覧と入力。
use super::{App, day, list, split, sync, yen};
use crate::ui::{AppWindow, Entry, JournalData, Leg, SplitData, Version};
use application::{
    Action, AutoEntryView, AutoKind, EntryInput, EntryView, Filter, Found, LineInput, LineView, Result, Side, month_of,
};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::rc::Rc;

#[derive(Default)]
pub struct Desk {
    /// 直前に消した仕訳
    deleted: Option<i64>,
    /// 最後に登録した仕訳の番号
    pub entered: i64,
}

fn legs(app: &App, lines: &[LineView], side: Side) -> ModelRc<Leg> {
    let leg = |l: &LineView| Leg { account: app.index(l.account_id), amount: yen(l.amount) };
    list(lines.iter().filter(|l| l.side == side).map(leg))
}

fn row(app: &App, e: &EntryView) -> Entry {
    Entry {
        no: e.no as i32,
        rev: e.rev as i32,
        date: day(&e.date),
        summary: (&e.summary).into(),
        partner: (&e.partner).into(),
        debits: legs(app, &e.lines, Side::Debit),
        credits: legs(app, &e.lines, Side::Credit),
        accounts: e.accounts_label().into(),
        amount: yen(e.total()),
        ..Default::default()
    }
}

/// 自動の仕訳の種類に付ける印
fn auto_mark(kind: AutoKind) -> i32 {
    match kind {
        AutoKind::Share => 1,
        AutoKind::CarryOver => 2,
        AutoKind::Opening => 3,
        AutoKind::OpeningStock | AutoKind::ClosingStock => 4,
    }
}

/// 自動の仕訳は、番号をマイナスにして区別する
fn auto_row(app: &App, i: usize, e: &AutoEntryView) -> Entry {
    let (summary, auto) = (e.name(), auto_mark(e.kind));
    let note = e.share.map(|(total, ratio)| format!("{}円の{}%", yen(total), ratio.rest()));
    let total = e.lines.iter().filter(|l| l.side == Side::Debit).map(|l| l.amount).sum();
    Entry {
        no: -(i as i32) - 1,
        date: day(&e.date),
        summary: summary.into(),
        partner: note.unwrap_or_default().into(),
        debits: legs(app, &e.lines, Side::Debit),
        credits: legs(app, &e.lines, Side::Credit),
        amount: yen(total),
        auto,
        ..Default::default()
    }
}

/// 年末の自動の仕訳をたたんだ行
fn auto_head(date: &str, count: usize) -> Entry {
    let summary = format!("自動の仕訳 {count}件").into();
    Entry { no: i32::MIN, date: day(date), summary, auto: 5, ..Default::default() }
}

/// 一覧を、日付の新しい順に作る
pub fn show(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<JournalData>();
    let month = u8::try_from(data.get_month()).ok().filter(|m| *m > 0);
    let account_id = Some(app.account_id(data.get_filter())).filter(|id| *id > 0);
    data.set_blank(app.ledger.borrow().start_year()?.is_none());
    let filter = Filter { text: data.get_query().into(), month, account_id };
    let Found { entries, mut months } = app.ledger.borrow().find_entries(app.year.get(), &filter)?;
    let auto = &app.books.borrow().now.auto;
    let hit = |e: &AutoEntryView| {
        filter.text.trim().is_empty()
            && month.is_none_or(|m| month_of(&e.date) == Some(m))
            && account_id.is_none_or(|id| e.lines.iter().any(|l| l.account_id == id))
    };
    let shown = auto.iter().enumerate().filter(|(_, e)| hit(e));
    // 選んでいる月は、仕訳がなくなっても選べるままにする
    months.extend(month);
    data.set_months(list(months.into_iter().map(i32::from)));
    let (last, first): (Vec<_>, Vec<_>) = shown.partition(|(_, e)| e.kind.at_year_end());
    // 年末の分は、2件以上ならまとめてたたむ
    let head = last.first().filter(|_| last.len() > 1).map(|(_, e)| auto_head(&e.date, last.len()));
    let open = head.is_none() || data.get_show_auto();
    let last = last.into_iter().filter(|_| open).map(|(i, e)| auto_row(app, i, e));
    let rows = head.into_iter().chain(last).chain(entries.iter().rev().map(|e| row(app, e)));
    let rows: Vec<_> = rows.chain(first.into_iter().map(|(i, e)| auto_row(app, i, e))).collect();
    let old = data.get_entries();
    // 中の一覧(借方と貸方)は作り直すたびに別物になるので、中身が同じ行は前のものを残す
    let same = |a: &Entry, b: &Entry| {
        let legs = |m: &ModelRc<Leg>| m.iter().collect::<Vec<_>>();
        let plain = |e: &Entry| Entry { debits: ModelRc::default(), credits: ModelRc::default(), ..e.clone() };
        legs(&a.debits) == legs(&b.debits)
            && legs(&a.credits) == legs(&b.credits)
            && format!("{:?}", plain(a)) == format!("{:?}", plain(b))
    };
    let was: Vec<Entry> = old.iter().collect();
    let rows = rows.into_iter().map(|r| was.iter().find(|o| same(o, &r)).cloned().unwrap_or(r)).collect();
    match old.as_any().downcast_ref::<VecModel<Entry>>() {
        Some(model) => sync(model, rows),
        None => data.set_entries(list(rows)),
    }
    Ok(())
}

fn history(app: &App, no: i64) -> Result<Vec<Version>> {
    let version = |e: EntryView| Version {
        title: format!("{}版 {}", e.rev, e.action.label()).into(),
        made: (&e.recorded_at).into(),
        detail: if e.action == Action::Delete {
            "".into()
        } else {
            format!("{} {}  {}  {}円", day(&e.date), e.summary, e.accounts_label(), yen(e.total())).into()
        },
    };
    Ok(app.ledger.borrow().history(no)?.into_iter().map(version).collect())
}

pub fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<JournalData>();
    data.set_entries(ModelRc::new(VecModel::<Entry>::default()));
    let a = app.clone();
    data.on_filtered(move || a.refresh());
    let a = app.clone();
    data.on_switch_auto(move |on| {
        a.with(|window| window.global::<JournalData>().set_show_auto(on));
        a.refresh();
    });
    let a = app.clone();
    data.on_find_entry(move |no| {
        let mut at = -1;
        // 絞り込みを外し、年末の自動の仕訳なら開いてから探す
        let folded =
            a.books.borrow().now.auto.iter().enumerate().any(|(i, e)| -(i as i32) - 1 == no && e.kind.at_year_end());
        a.with(|window| {
            let data = window.global::<JournalData>();
            data.set_query("".into());
            data.set_month(0);
            data.set_filter(-1);
            data.set_show_auto(data.get_show_auto() || folded);
            a.refresh();
            at = data.get_entries().iter().position(|e| e.no == no).map_or(-1, |i| i as i32);
        });
        at
    });
    let a = app.clone();
    data.on_open_entry(move |mut e| {
        a.with(|window| {
            let data = window.global::<JournalData>();
            // 一覧の中身を書き換えないように、写しを直してもらう
            let copy = |legs: &ModelRc<Leg>| list(legs.iter().collect::<Vec<_>>());
            if e.no == 0 {
                if a.year.get() == a.today.year {
                    e.date = format!("{}/{}", a.today.month, a.today.day).into();
                }
                let blank = |account| list([Leg { account, amount: "".into() }]);
                split::put(window, blank(-1), blank(a.index_of("普通預金")));
            } else {
                split::put(window, copy(&e.debits), copy(&e.credits));
            }
            let mut error = String::new();
            if e.no > 0 {
                match history(&a, e.no.into()) {
                    Ok(versions) => e.history = list(versions),
                    Err(problem) => error = problem.to_string(),
                }
            }
            data.set_entry(e);
            data.set_error(error.into());
            data.set_notice("".into());
            data.set_can_undo(false);
            window.global::<SplitData>().set_dirty(false);
            window.global::<SplitData>().set_amount_first(false);
        });
    });
    let a = app.clone();
    data.on_copy_entry(move || {
        a.with(|window| {
            let data = window.global::<JournalData>();
            data.set_entry(Entry { no: 0, rev: 0, history: ModelRc::default(), ..data.get_entry() });
            data.set_error("".into());
            window.global::<SplitData>().set_amount_first(false);
            window.global::<SplitData>().set_dirty(true);
        });
    });
    let a = app.clone();
    data.on_save_entry(move |_| {
        let mut done = false;
        a.with(|window| {
            let data = window.global::<JournalData>();
            let e = data.get_entry();
            let saved = save(&a, window, &e);
            done = saved.is_ok();
            data.set_error(saved.as_ref().err().map(|e| e.to_string()).unwrap_or_default().into());
            if let Ok(what) = saved {
                data.set_notice(format!("「{}」を{what}しました", e.summary.trim()).into());
                data.set_can_undo(false);
                window.global::<SplitData>().set_dirty(false);
                a.refresh();
            }
        });
        done
    });
    let a = app.clone();
    data.on_delete_entry(move |i| {
        a.with(|window| {
            let data = window.global::<JournalData>();
            let Some(e) = data.get_entries().row_data(i as usize) else { return };
            let removed = a.ledger.borrow_mut().remove(e.no.into(), e.rev.into(), "");
            window.global::<SplitData>().set_dirty(false);
            data.set_can_undo(removed.is_ok());
            data.set_notice(match removed {
                Ok(()) => format!("「{}」を削除しました", e.summary).into(),
                Err(e) => e.to_string().into(),
            });
            a.journal.borrow_mut().deleted = Some(e.no.into());
            a.refresh();
        });
    });
    let a = app.clone();
    data.on_undo_delete(move || {
        a.with(|window| {
            let data = window.global::<JournalData>();
            let Some(no) = a.journal.borrow_mut().deleted.take() else { return };
            let restored = a.ledger.borrow_mut().restore(no);
            data.set_notice(restored.err().map_or("元に戻しました".into(), |e| e.to_string()).into());
            data.set_can_undo(false);
            a.refresh();
        });
    });
}

/// 開いている仕訳を閉じ、直前にしたことの知らせも消す
pub fn leave(app: &App) {
    app.with(|window| {
        window.set_selected(-1);
        window.set_adding(false);
        window.global::<SplitData>().set_dirty(false);
        let data = window.global::<JournalData>();
        data.set_can_undo(false);
        data.set_notice("".into());
    });
}

fn save(app: &App, window: &AppWindow, e: &Entry) -> Result<&'static str> {
    let data = window.global::<SplitData>();
    let side = |legs: ModelRc<Leg>, side| {
        let line = |l: Leg| LineInput { side, account_id: app.account_id(l.account), amount: l.amount.into() };
        legs.iter().map(line).collect::<Vec<_>>()
    };
    let mut lines = side(data.get_debits(), Side::Debit);
    lines.extend(side(data.get_credits(), Side::Credit));
    let input =
        EntryInput { date: (&e.date).into(), summary: (&e.summary).into(), partner: (&e.partner).into(), lines };
    let (mut ledger, year) = (app.ledger.borrow_mut(), app.year.get());
    if e.no == 0 {
        app.journal.borrow_mut().entered = ledger.register(year, &input)?;
        Ok("登録")
    } else {
        ledger.revise(e.no.into(), e.rev.into(), year, &input, "")?;
        Ok("変更")
    }
}
