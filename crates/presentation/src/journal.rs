//! 仕訳の一覧と入力。
use super::{App, day, list, split, sync, toast, yen};
use crate::ui::{AppWindow, Auto, Entry, JournalData, Leg, SplitData, Version};
use application::{
    Action, AutoEntryView, AutoKind, EntryInput, EntryNo, EntryView, Filter, Found, LineView, Result, Rev, Side,
    month_of,
};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::rc::Rc;

#[derive(Default)]
pub struct Desk {
    /// 最後に登録した仕訳の番号
    pub entered: Option<EntryNo>,
}

fn legs(app: &App, lines: &[LineView], side: Side) -> ModelRc<Leg> {
    let leg = |l: &LineView| Leg { account: app.index(l.account_id), amount: yen(l.amount) };
    list(lines.iter().filter(|l| l.side == side).map(leg))
}

fn row(app: &App, e: &EntryView) -> Entry {
    Entry {
        no: entry_no(e.no),
        rev: e.rev.get() as i32,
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

/// 画面での仕訳の番号
pub fn entry_no(no: EntryNo) -> i32 {
    no.get() as i32
}

/// 画面の仕訳の、帳簿での番号と版。まだ登録していないか、自動の仕訳なら `None`
fn target(e: &Entry) -> Option<(EntryNo, Rev)> {
    EntryNo::new(e.no.into()).zip(Rev::new(e.rev.into()))
}

/// 自動の仕訳の種類に付ける印
fn auto_mark(kind: AutoKind) -> Auto {
    match kind {
        AutoKind::Share => Auto::Share,
        AutoKind::CarryOver => Auto::CarryOver,
        AutoKind::Opening => Auto::Opening,
        AutoKind::OpeningStock | AutoKind::ClosingStock => Auto::Stock,
    }
}

/// 自動の仕訳の番号。人が入れた仕訳と区別するため、マイナスにする
pub fn auto_no(i: usize) -> i32 {
    -(i as i32) - 1
}

fn auto_row(app: &App, i: usize, e: &AutoEntryView) -> Entry {
    let (summary, auto) = (e.name(), auto_mark(e.kind));
    let note = e.share.map(|(total, ratio)| format!("{}円の{}%", yen(total), ratio.rest()));
    let total = e.lines.iter().filter(|l| l.side == Side::Debit).map(|l| l.amount).sum();
    Entry {
        no: auto_no(i),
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
    Entry { no: i32::MIN, date: day(date), summary, auto: Auto::Folded, ..Default::default() }
}

/// 一覧を、日付の新しい順に作る
pub fn show(app: &App, window: &AppWindow) -> Result<()> {
    let data = window.global::<JournalData>();
    let month = u8::try_from(data.get_month()).ok().filter(|m| *m > 0);
    let account_id = app.account_id(data.get_filter());
    data.set_blank(app.ledger.borrow().start_year()?.is_none());
    let filter = Filter { text: data.get_query().into(), month, account_id };
    let Found { entries, mut months } = app.ledger.borrow().find_entries(app.year.get(), &filter)?;
    let auto = &app.books.borrow().now.auto;
    let hit = |e: &AutoEntryView| {
        filter.text.trim().is_empty()
            && month.is_none_or(|m| month_of(&e.date) == Some(m))
            && account_id.is_none_or(|id| e.lines.iter().any(|l| l.account_id == Some(id)))
    };
    let shown = auto.iter().enumerate().filter(|(_, e)| hit(e));
    // 選んでいる月は、仕訳がなくなっても選べるままにする
    months.extend(month);
    data.set_months(list(months.into_iter().map(i32::from)));
    let (last, first): (Vec<_>, Vec<_>) = shown.partition(|(_, e)| e.kind.at_year_end());
    // 年末の分は、いつも1行にたたんでおく
    let head = last.first().map(|(_, e)| auto_head(&e.date, last.len()));
    let open = data.get_show_auto();
    let last = last.into_iter().filter(|_| open).map(|(i, e)| auto_row(app, i, e));
    let rows = head.into_iter().chain(last).chain(entries.iter().rev().map(|e| row(app, e)));
    let rows: Vec<_> = rows.chain(first.into_iter().map(|(i, e)| auto_row(app, i, e))).collect();
    let old = data.get_entries();
    // 中の一覧(借方と貸方)は作り直すたびに別物になるので、中身が同じ行は前のものを残す
    let same = |a: &Entry, b: &Entry| {
        let legs = |m: &ModelRc<Leg>| m.iter().collect::<Vec<_>>();
        let plain = |e: &Entry| Entry { debits: ModelRc::default(), credits: ModelRc::default(), ..e.clone() };
        legs(&a.debits) == legs(&b.debits) && legs(&a.credits) == legs(&b.credits) && plain(a) == plain(b)
    };
    let was: Vec<Entry> = old.iter().collect();
    let opened = usize::try_from(data.get_selected()).ok().and_then(|i| was.get(i)).map(|e| e.no);
    let rows: Vec<_> = rows.into_iter().map(|r| was.iter().find(|o| same(o, &r)).cloned().unwrap_or(r)).collect();
    // 行が増えたり減ったりしても、開いている仕訳はそのまま開いておく
    let at = opened.and_then(|no| rows.iter().position(|e| e.no == no));
    match old.as_any().downcast_ref::<VecModel<Entry>>() {
        Some(model) => sync(model, rows),
        None => data.set_entries(list(rows)),
    }
    if opened.is_some() {
        data.set_selected(at.map_or(-1, |i| i as i32));
    }
    Ok(())
}

fn history(app: &App, no: EntryNo) -> Result<Vec<Version>> {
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
            a.books.borrow().now.auto.iter().enumerate().any(|(i, e)| auto_no(i) == no && e.kind.at_year_end());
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
                // 日付も科目も推測で埋めず、本人に入れてもらう
                let blank = || list([Leg { account: -1, amount: "".into() }]);
                split::put(window, blank(), blank());
            } else {
                split::put(window, copy(&e.debits), copy(&e.credits));
            }
            let mut error = String::new();
            if let Some((no, _)) = target(&e) {
                match history(&a, no) {
                    Ok(versions) => e.history = list(versions),
                    Err(problem) => error = problem.to_string(),
                }
            }
            data.set_entry(e);
            data.set_error(error.into());
            data.set_marked(false);
        });
    });
    let a = app.clone();
    data.on_copy_entry(move || {
        a.with(|window| {
            let data = window.global::<JournalData>();
            // 同じ日の同じ支払いは少ない。二重に登録しないように、日付は入れてもらう
            let copied = Entry { no: 0, rev: 0, date: "".into(), history: ModelRc::default(), ..data.get_entry() };
            data.set_entry(copied);
            data.set_error("".into());
            data.set_marked(false);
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
            let input = EntryInput {
                date: (&e.date).into(),
                summary: (&e.summary).into(),
                partner: (&e.partner).into(),
                lines: split::lines(&a, window),
            };
            let saved = save(&a, &e, &input);
            done = saved.is_ok();
            data.set_marked(!done);
            // 空の欄は、言葉ではなく赤い枠で、まとめて知らせる
            let problem = saved.as_ref().err().filter(|_| !lacks(&input));
            data.set_error(problem.map(|e| e.to_string()).unwrap_or_default().into());
            if let Ok(text) = saved {
                toast::show(&a, &text, None);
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
            let Some((no, rev)) = target(&e) else { return };
            let removed = a.ledger.borrow_mut().remove(no, rev, "");
            window.global::<SplitData>().set_dirty(false);
            a.refresh();
            match removed {
                Ok(rejected) => {
                    let text = toast::with_rejected(done(&e.date, &e.summary, &e.amount, "削除"), rejected);
                    toast::show(&a, &text, Some(Box::new(move |app| app.ledger.borrow_mut().restore(no))));
                }
                Err(e) => a.fault(e),
            }
        });
    });
}

/// 直したままの仕訳があるか
pub fn held(window: &AppWindow) -> bool {
    let data = window.global::<JournalData>();
    (data.get_adding() || data.get_selected() >= 0) && window.global::<SplitData>().get_dirty()
}

/// 開いている仕訳を閉じる
pub fn leave(app: &App) {
    app.with(|window| {
        window.global::<JournalData>().invoke_close();
        window.global::<SplitData>().set_dirty(false);
    });
}

/// 「6/13「家賃」80,000円を登録しました」のように、したことを知らせる言葉
fn done(date: &str, summary: &str, amount: &str, what: &str) -> String {
    format!("{date}「{summary}」{amount}円を{what}しました")
}

/// 必須の欄に、空のものがあるか
fn lacks(input: &EntryInput) -> bool {
    input.date.is_empty()
        || input.summary.is_empty()
        || input.lines.iter().any(|l| l.account_id.is_none() || l.amount.is_empty())
}

/// 帳簿に入れて、知らせる言葉を返す
fn save(app: &App, e: &Entry, input: &EntryInput) -> Result<String> {
    let (mut ledger, year) = (app.ledger.borrow_mut(), app.year.get());
    let (no, what, rejected) = if let Some((no, rev)) = target(e) {
        let rejected = ledger.revise(no, rev, year, input, "")?;
        (no, "変更", rejected)
    } else {
        let no = ledger.register(year, input)?;
        app.journal.borrow_mut().entered = Some(no);
        (no, "登録", 0)
    };
    // 打った形ではなく、帳簿に入った日付と金額を見せる。もう入っているので、読めなくても失敗にはしない
    let versions = ledger.history(no).unwrap_or_default();
    let text = |v: &EntryView| done(&day(&v.date), &v.summary, &yen(v.total()), what);
    Ok(toast::with_rejected(versions.last().map(text).unwrap_or_default(), rejected))
}
