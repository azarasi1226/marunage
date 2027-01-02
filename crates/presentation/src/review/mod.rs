//! 承認待ち。
mod cards;
mod editor;
pub mod layout;

use crate::ui::{AppWindow, Blank, Need, Page, Request, ReviewData, SplitData};
use crate::{App, day, list, split, toast, year};
use application::{Action, Draft, DraftSet, DraftView, Error, Ledger, Purse, Result, Side, Spot};
use cards::{Row, first, first_purse, group, groups, key, lacks_account, need, stands_alone};
use layout::{put_groups, reveal};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::{collections::HashMap, rc::Rc};

/// 画面に出ている下書き
#[derive(Default)]
pub struct Desk {
    sets: Vec<DraftSet>,
    /// 開いている依頼の番号
    current: i64,
    /// 選んだか外したかを、押して変えた下書き
    checks: HashMap<i64, bool>,
    /// カードを直している間、よけておく仕訳の入力
    kept: Option<split::Kept>,
    /// カードの欄に打っている途中の、下書きの番号、欄、上から何番目か、文字
    typing: Option<(i32, Blank, i32, SharedString)>,
    /// カードの欄に入れた文字が、使えなかった理由
    wrongs: HashMap<i64, (Blank, String)>,
    /// 片付けている途中の下書きを、はじめに並べた所。全部片付くまで、同じ場所に出す
    stays: HashMap<i64, Stay>,
}

/// 「確認が必要」で、カードを並べた所
#[derive(Clone, Copy, Default)]
struct Stay {
    /// どの小見出しの下か
    purse: Option<Purse>,
    /// 束ねずに、1枚だけで出す
    alone: bool,
}

impl Desk {
    fn set(&self) -> Option<&DraftSet> {
        self.sets.iter().find(|s| s.id == self.current)
    }
    fn drafts(&self) -> &[DraftView] {
        self.set().map_or(&[], |s| &s.drafts)
    }
    /// 削除は、自分で選ぶまで選ばない
    fn checked(&self, d: &DraftView) -> bool {
        need(d).0 == Need::None && self.checks.get(&d.draft.id).copied().unwrap_or(d.draft.action != Action::Delete)
    }
    /// この理由で確認が必要なもの
    fn waiting_for(&self, why: Need) -> Vec<i64> {
        ids(self.drafts().iter().filter(|d| need(d).0 == why))
    }
    /// 片付けている途中なら、はじめに並べた所
    fn stay(&self, d: &DraftView) -> Option<Stay> {
        self.stays.get(&d.draft.id).copied().filter(|_| need(d).0 != Need::None)
    }
    /// これが同じものを束ねる
    fn key(&self, d: &DraftView) -> Row {
        let stay = self.stay(d).unwrap_or_default();
        (key(d), stay.purse, stay.alone.then_some(first(d)))
    }
    /// 同じ束に入るもの
    fn row(&self, id: i64) -> Vec<&DraftView> {
        let Some(me) = self.drafts().iter().find(|d| d.draft.id == id).map(|d| self.key(d)) else { return vec![] };
        self.drafts().iter().filter(|d| self.key(d) == me).collect()
    }
}

/// 今の年に、その依頼の下書きがあるか
pub(crate) fn has(app: &App, set: i64) -> bool {
    app.review.borrow().sets.iter().any(|s| s.id == set)
}

pub(crate) fn show(app: &App, window: &AppWindow) -> Result<()> {
    let sets = app.ledger.borrow().pending_in(app.year.get())?;
    let mut desk = app.review.borrow_mut();
    let at = desk.sets.iter().position(|s| s.id == desk.current).unwrap_or(0);
    desk.sets = sets;
    let waiting = desk.sets.iter().flat_map(|s| &s.drafts).filter(|d| need(d).0 != Need::None);
    let now: Vec<_> = waiting.map(|d| (d.draft.id, first_purse(app, d), stands_alone(d))).collect();
    desk.stays.retain(|id, _| now.iter().any(|n| n.0 == *id));
    desk.wrongs.retain(|id, _| now.iter().any(|n| n.0 == *id));
    for (id, purse, alone) in now {
        // 片付けている途中でカードが動かないように、はじめの答えを残す
        let stay = desk.stays.entry(id).or_insert(Stay { purse, alone });
        stay.alone |= alone;
    }
    let editing = i64::from(window.global::<ReviewData>().get_editing());
    if editing >= 0 && !desk.sets.iter().flat_map(|s| &s.drafts).any(|d| d.draft.id == editing) {
        // 直しているうちに、却下されたか承認された
        drop(desk);
        editor::close(app);
        desk = app.review.borrow_mut();
    }
    if desk.set().is_none() {
        // 片付いた依頼の、隣を開く
        desk.current = desk.sets.get(at.min(desk.sets.len().saturating_sub(1))).map_or(0, |s| s.id);
    }
    render(app, window, &desk);
    Ok(())
}

/// その依頼の下書きがある年に切り替える。日付を直して、ほかの年に移していることがある。書きかけの仕訳があれば、消さずに知らせて `false`
fn turn(app: &App, set: i64) -> bool {
    if has(app, set) {
        return true;
    }
    let sets = app.ledger.borrow().pending().unwrap_or_default();
    let Some(year) = sets.iter().find(|s| s.id == set).map(|s| s.drafts[0].year) else { return true };
    let free = app.can_leave();
    if free {
        year::turn(app, year);
    }
    free
}

fn render(app: &App, window: &AppWindow, desk: &Desk) {
    let data = window.global::<ReviewData>();
    let request = |s: &DraftSet| Request {
        title: (&s.title).into(),
        made: format!("{}  {} {}", s.created_by, day(&s.created_at[..10]), &s.created_at[11..]).into(),
        count: s.drafts.len() as i32,
        asking: s.drafts.iter().filter(|d| need(d).0 != Need::None).count() as i32,
    };
    let requests: Vec<_> = desk.sets.iter().map(request).collect();
    // 数が同じなら作り直さない。名前を直している欄が閉じてしまうため
    let old = data.get_requests();
    if old.row_count() == requests.len() {
        requests.into_iter().enumerate().for_each(|(i, r)| old.set_row_data(i, r));
    } else {
        data.set_requests(list(requests));
    }
    data.set_request(desk.sets.iter().position(|s| s.id == desk.current).unwrap_or(0) as i32);
    data.set_waiting(desk.sets.iter().map(|s| s.drafts.len() as i32).sum());
    let groups = groups(app, desk);
    data.set_all_checked(groups[1].count + groups[2].count > 0 && groups[1].all_checked && groups[2].all_checked);
    data.set_picked(desk.drafts().iter().filter(|d| desk.checked(d)).count() as i32);
    put_groups(window, groups);
}

/// 下書きを変えて、描き直す。`f` はうまくいったときの知らせを返す。できなければ、理由を画面の上に出す
fn act(app: &App, f: impl FnOnce(&mut Ledger, &Desk) -> Result<String>) {
    let done = f(&mut app.ledger.borrow_mut(), &app.review.borrow());
    app.refresh();
    let notice = done.unwrap_or_else(|e| {
        app.fault(e);
        String::new()
    });
    app.with(|window| window.global::<ReviewData>().set_notice(notice.into()));
}

/// 選び直して、描き直す
fn check(app: &App, on: Option<bool>, hit: impl Fn(&Desk, &DraftView) -> bool) {
    let mut desk = app.review.borrow_mut();
    let new: Vec<_> =
        desk.drafts().iter().filter(|d| hit(&desk, d)).map(|d| (d.draft.id, on.unwrap_or(!desk.checked(d)))).collect();
    desk.checks.extend(new);
    app.with(|window| {
        let data = window.global::<ReviewData>();
        data.set_notice("".into());
        render(app, window, &desk);
    });
}

/// 借方か貸方の、上から `nth` 番目
fn spot(credit: bool, nth: i32) -> Spot {
    Spot { side: if credit { Side::Credit } else { Side::Debit }, nth: nth as usize }
}

/// 選んだ科目を入れる。`account` は画面での番号
fn choose(app: &App, id: i32, spot: Spot, account: i32, whole: bool) {
    act(app, |ledger, desk| {
        let mut row = desk.row(id.into());
        row.retain(|d| whole || d.draft.id == i64::from(id));
        let chosen = app.accounts.borrow().get(account as usize).map(|a| (a.id, a.name.to_string()));
        let (account, name) = chosen.ok_or(Error::NoAccount)?;
        ledger.choose_account(&row.iter().map(|d| &d.draft).collect::<Vec<_>>(), spot, account)?;
        Ok(format!("{}件を「{name}」にしました", row.len()))
    });
}

/// カードの欄に打ったものを入れる。入れられなければ、理由をその欄の下に出す
fn fill(app: &App, id: i32, blank: Blank, nth: i32, text: &str) {
    app.review.borrow_mut().typing = None;
    let done = enter(app, id, blank, nth, text);
    {
        let wrongs = &mut app.review.borrow_mut().wrongs;
        match &done {
            Ok(_) => wrongs.remove(&id.into()),
            Err(e) => wrongs.insert(id.into(), (blank, e.to_string())),
        };
    }
    app.refresh();
    // ほかの年の日付を入れると、この画面から消える
    let notice = done.map(|notice| editor::moved(app, id.into()).unwrap_or_else(|| notice.into())).unwrap_or_default();
    app.with(|window| window.global::<ReviewData>().set_notice(notice.into()));
}

fn enter(app: &App, id: i32, blank: Blank, nth: i32, text: &str) -> Result<&'static str> {
    let desk = app.review.borrow();
    let draft = &find(&desk, id)?.draft;
    let mut ledger = app.ledger.borrow_mut();
    match blank {
        Blank::Summary => ledger.fill_summary(draft, text).map(|()| "摘要を入れました"),
        Blank::Amount => ledger.fill_amount(draft, None, text).map(|()| "金額を入れました"),
        Blank::Debit | Blank::Credit => {
            ledger.fill_amount(draft, Some(spot(blank == Blank::Credit, nth)), text).map(|()| "金額を入れました")
        }
        Blank::Date => ledger.fill_date(draft, app.year.get(), text, app.today).map(|()| "日付を入れました"),
    }
}

/// カードの欄に打った文字が残っていれば入れる
pub(crate) fn keep_typed(app: &App) {
    let typed = app.review.borrow_mut().typing.take();
    if let Some((id, blank, nth, text)) = typed {
        fill(app, id, blank, nth, &text);
    }
}

/// 打っている途中の文字を覚える。消したら忘れて、使えなかった理由も消す
fn typing(app: &App, id: i32, blank: Blank, nth: i32, text: SharedString) {
    let mut desk = app.review.borrow_mut();
    let empty = text.trim().is_empty();
    desk.typing = (!empty).then_some((id, blank, nth, text));
    if empty && desk.wrongs.get(&id.into()).is_some_and(|w| w.0 == blank) {
        desk.wrongs.remove(&id.into());
        app.with(|window| render(app, window, &desk));
    }
}

/// 直したままのカードがあるか。開いただけなら閉じる
pub(crate) fn held(app: &App, window: &AppWindow) -> bool {
    if window.global::<ReviewData>().get_editing() < 0 {
        return false;
    }
    let held = window.global::<SplitData>().get_dirty();
    if !held {
        editor::close(app);
        layout::arrange(window, true);
    }
    held
}

fn reject(app: &App, which: impl FnOnce(&Desk) -> Vec<i64>) {
    reject_by(app, |ledger, desk| {
        let ids = which(desk);
        ledger.reject(&ids).map(|()| ids)
    });
}

/// 却下して、件数と「元に戻す」を知らせる。`f` は却下したものの番号を返す
fn reject_by(app: &App, f: impl FnOnce(&mut Ledger, &Desk) -> Result<Vec<i64>>) {
    let set = app.review.borrow().current;
    let mut ids = vec![];
    act(app, |ledger, desk| {
        ids = f(ledger, desk)?;
        Ok(String::new())
    });
    if ids.is_empty() {
        return;
    }
    let text = format!("{}件を却下しました", ids.len());
    let undo = move |app: &App| {
        app.ledger.borrow_mut().undo_reject(&ids)?;
        // タブごと消えていたら、戻したタブを開く
        let mut editing = false;
        app.with(|window| editing = window.global::<ReviewData>().get_editing() >= 0);
        if !editing {
            app.review.borrow_mut().current = set;
        }
        Ok(())
    };
    toast::show(app, &text, Some(Box::new(undo)));
}

fn ids<'a>(drafts: impl IntoIterator<Item = &'a DraftView>) -> Vec<i64> {
    drafts.into_iter().map(|d| d.draft.id).collect()
}

fn find(desk: &Desk, id: i32) -> Result<&DraftView> {
    desk.drafts().iter().find(|d| d.draft.id == i64::from(id)).ok_or(Error::Conflict)
}

/// この下書きのカードを、承認待ちで見せる
pub(crate) fn open_draft(app: &App, id: i64) {
    let mut desk = app.review.borrow_mut();
    let found = desk.sets.iter().find_map(|s| Some((s.id, first(s.drafts.iter().find(|d| d.draft.id == id)?))));
    let Some((set, id)) = found else { return };
    desk.current = set;
    app.with(|window| {
        let data = window.global::<ReviewData>();
        data.set_notice("".into());
        render(app, window, &desk);
        reveal(window, id as i32);
        data.set_focus(id as i32);
        window.set_page(Page::Review);
    });
}

pub(crate) fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<ReviewData>();
    data.set_requests(ModelRc::new(VecModel::<Request>::default()));
    layout::wire(window);
    let a = app.clone();
    data.on_show(move |i| {
        if !a.can_leave() {
            return;
        }
        let mut desk = a.review.borrow_mut();
        desk.current = desk.sets.get(i as usize).map_or(0, |s| s.id);
        a.with(|window| {
            let data = window.global::<ReviewData>();
            data.set_notice("".into());
            render(&a, window, &desk);
        });
    });
    let a = app.clone();
    data.on_rename(move |i, title| {
        act(&a, |ledger, desk| {
            let set = desk.sets.get(i as usize).ok_or(Error::Conflict)?;
            ledger.rename_drafts(set.id, &title).map(|()| String::new())
        });
    });
    let a = app.clone();
    data.on_toggle(move |id| check(&a, None, |_, d| d.draft.id == i64::from(id)));
    let a = app.clone();
    data.on_check_all(move |on| {
        // まとめて選ぶときは、削除を含めない
        check(&a, Some(on), |_, d| [1, 2].contains(&group(d)));
    });
    let a = app.clone();
    data.on_check_bundle(move |id, on| {
        let ids = ids(a.review.borrow().row(id.into()));
        check(&a, Some(on), |_, d| ids.contains(&d.draft.id));
    });
    let a = app.clone();
    data.on_reject(move |id| reject(&a, |_| vec![id.into()]));
    let a = app.clone();
    data.on_reject_bundle(move |id| reject(&a, |desk| ids(desk.row(id.into()))));
    let a = app.clone();
    data.on_reject_twins(move || reject(&a, |desk| desk.waiting_for(Need::Twin)));
    let a = app.clone();
    data.on_reject_part(move |i| {
        // 束の順と同じ分け方で、小見出しの下にあるものを集める
        let which = |desk: &Desk| {
            let of = |d: &DraftView| cards::purse(&a, desk, d);
            let mut purses: Vec<_> = desk.drafts().iter().filter_map(of).collect();
            purses.sort();
            purses.dedup();
            let purse = purses.get(i as usize).copied();
            ids(desk.drafts().iter().filter(|d| lacks_account(d) && purse.is_some() && of(d) == purse))
        };
        reject(&a, which);
    });
    let a = app.clone();
    data.on_reject_set(move || reject(&a, |desk| ids(desk.drafts())));
    let a = app.clone();
    data.on_settle(move |id| {
        act(&a, |ledger, desk| ledger.settle(&[&find(desk, id)?.draft]).map(|()| String::new()));
    });
    let a = app.clone();
    data.on_keep_one(move |id| {
        reject_by(&a, |ledger, desk| {
            let seen = &find(desk, id)?.draft;
            ledger.keep_one(seen).map(|()| seen.copies.clone())
        });
    });
    let a = app.clone();
    data.on_keep_copies(move |id| {
        act(&a, |ledger, desk| ledger.keep_copies(&find(desk, id)?.draft).map(|()| String::new()));
    });
    let a = app.clone();
    data.on_settle_bundle(move |id| {
        act(&a, |ledger, desk| {
            let row = desk.row(id.into());
            ledger.settle(&row.iter().map(|d| &d.draft).collect::<Vec<_>>()).map(|()| String::new())
        });
    });
    let a = app.clone();
    data.on_choose_account(move |id, credit, nth, account| choose(&a, id, spot(credit, nth), account, false));
    let a = app.clone();
    data.on_choose_bundle(move |id, credit, account| choose(&a, id, spot(credit, 0), account, true));
    let a = app.clone();
    data.on_fill(move |id, blank, nth, text| fill(&a, id, blank, nth, &text));
    let a = app.clone();
    data.on_type_blank(move |id, blank, nth, text| typing(&a, id, blank, nth, text));
    let a = app.clone();
    data.on_open_paper(move |id| {
        let paper = find(&a.review.borrow(), id).map(|d| d.paper.clone().unwrap_or_default());
        let end = paper.and_then(|p| a.files.show(p.as_ref()));
        a.fault(end.err().map(|e| e.to_string()).unwrap_or_default());
    });
    let a = app.clone();
    data.on_approve(move || {
        if !a.can_leave() {
            return;
        }
        let (mut approved, mut rejected) = (0, 0);
        act(&a, |ledger, desk| {
            let picked: Vec<&Draft> = desk.drafts().iter().filter(|d| desk.checked(d)).map(|d| &d.draft).collect();
            let done = ledger.approve(&picked)?;
            (approved, rejected) = (done.len(), done.iter().map(|r| r.rejected).sum());
            Ok(String::new())
        });
        if approved > 0 {
            toast::show(&a, &toast::with_rejected(format!("{approved}件を承認しました"), rejected), None);
        }
    });
    let a = app.clone();
    data.on_open_set(move |set| {
        if !a.can_leave() || !turn(&a, set.into()) {
            return;
        }
        a.review.borrow_mut().current = set.into();
        a.with(|window| {
            let data = window.global::<ReviewData>();
            data.set_notice("".into());
            render(&a, window, &a.review.borrow());
            window.set_page(Page::Review);
        });
    });
    editor::wire(app, window);
}
