//! 承認待ち。
pub mod layout;

use super::{App, day, list, split, yen};
use crate::ui::{AppWindow, Card, CardSide, DraftForm, Group, Leg, Place, Request, ReviewData, SplitData};
use application::{Action, Draft, DraftSet, DraftView, EntryInput, Error, LineInput, LineView, Result, Side};
use layout::{arrange, bundle, put_groups, reveal, show_moved};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::{
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

/// 事業のお金ではないものを、科目の代わりに選ぶときの名前
const PRIVATE: &str = "事業と関係ない";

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
    /// 直前に却下した下書きと、その依頼。元に戻すときに使う
    rejected: Option<(i64, Vec<i64>)>,
    /// 依頼を丸ごと却下した時
    at: Option<Instant>,
}

/// 確認が必要な理由。0=なし 1=科目を選ぶ 2=二重か確かめる 3=金額を入れる 4=直す 5=却下するだけ 6=私用
fn need(d: &DraftView) -> (i32, String) {
    let blank = d.lines.iter().filter(|l| l.account_id == 0).count();
    match d.draft.problem() {
        None => (0, String::new()),
        Some(Error::Conflict) => (5, "仕訳が変わっている".into()),
        Some(Error::Private) => (6, "私用とみた".into()),
        Some(Error::Twin(_)) => (2, "二重かも".into()),
        Some(Error::NoAccount) => (if blank == 1 && d.lines.len() == 2 { 1 } else { 4 }, "科目が不明".into()),
        Some(Error::BadAmount) => (if d.lines.len() == 2 { 3 } else { 4 }, "金額が不明".into()),
        Some(Error::BadDate) => (4, "日付が不明".into()),
        Some(Error::EmptySummary) => (4, "摘要がない".into()),
        Some(Error::Unbalanced { .. }) => (4, "借方と貸方が合わない".into()),
        Some(Error::SameSides) => (4, "借方と貸方が同じ科目".into()),
        Some(e) => (4, e.to_string()),
    }
}

/// 小見出し。領収書は1枚ずつ店が違うので、科目でまとめる
fn heading(d: &DraftView) -> String {
    match d.lines.iter().find(|l| l.side == Side::Debit).filter(|_| d.paper.is_some()) {
        Some(l) if l.account_id == 0 => "領収書".into(),
        Some(l) => l.account_name.clone(),
        None => d.name().to_string(),
    }
}

fn side(new: &[LineView], old: Option<&[LineView]>, side: Side) -> CardSide {
    fn on(lines: &[LineView], side: Side) -> Vec<&LineView> {
        lines.iter().filter(|l| l.side == side).collect()
    }
    let name = |l: &&LineView| if l.account_id == 0 { "科目が不明".to_owned() } else { l.account_name.clone() };
    let names = |lines: &[&LineView]| lines.iter().map(name).collect::<Vec<_>>().join("\n");
    let lines = on(new, side);
    let amounts = lines.iter().map(|l| yen(l.amount).to_string()).collect::<Vec<_>>().join("\n");
    CardSide {
        names: names(&lines).into(),
        amounts: if lines.len() > 1 { amounts.into() } else { "".into() },
        before: old.map(|old| names(&on(old, side))).filter(|b| *b != names(&lines)).unwrap_or_default().into(),
        unknown: lines.len() == 1 && lines[0].account_id == 0,
    }
}

/// 下書きの借方か貸方。変更なら、変わる前の科目も入れる
fn sides(d: &DraftView, on: Side) -> CardSide {
    let old = d.before.as_ref().filter(|_| d.draft.action == Action::Update).map(|b| &b.lines[..]);
    side(&d.lines, old, on)
}

type Key = (i32, (i32, String), String, [(SharedString, SharedString); 2]);

impl Desk {
    fn set(&self) -> Option<&DraftSet> {
        self.sets.iter().find(|s| s.id == self.current)
    }
    fn drafts(&self) -> &[DraftView] {
        self.set().map_or(&[], |s| &s.drafts)
    }
    /// 削除は、自分で選ぶまで選ばない
    fn checked(&self, d: &DraftView) -> bool {
        need(d).0 == 0 && self.checks.get(&d.draft.id).copied().unwrap_or(d.draft.action != Action::Delete)
    }
    /// 並べる場所。確認が必要なものは、種類によらず先頭に出す
    fn group(d: &DraftView) -> i32 {
        match d.draft.action {
            _ if need(d).0 > 0 => 0,
            Action::Update => 2,
            Action::Delete => 3,
            _ => 1,
        }
    }
    /// これが同じものを1つの束にする。科目が1つでも違えば、別の束になる
    fn key(d: &DraftView) -> Key {
        let names = [Side::Debit, Side::Credit].map(|s| sides(d, s)).map(|s| (s.names, s.before));
        (Self::group(d), need(d), heading(d), names)
    }
    /// 同じ束に入るもの
    fn row(&self, id: i64) -> Vec<&DraftView> {
        let Some(me) = self.drafts().iter().find(|d| d.draft.id == id).map(Self::key) else { return vec![] };
        self.drafts().iter().filter(|d| Self::key(d) == me).collect()
    }

    fn card(&self, app: &App, d: &DraftView) -> Card {
        let (need, alert) = need(d);
        // 店の名前しか分からないときは、摘要と取引先が同じになる。2回は出さない
        let new = d.draft.body.as_ref().map(|b| b.partner.as_str());
        let partner = new.or(d.before.as_ref().map(|b| b.partner.as_str())).filter(|p| *p != d.name());
        Card {
            id: d.draft.id as i32,
            kind: Self::group(d),
            need,
            alert: alert.into(),
            twin: d.twin.as_ref().map(|t| format!("{} {}", date(app, &t.date), t.summary)).unwrap_or_default().into(),
            paper: d.paper.is_some(),
            name: d.name().into(),
            partner: partner.unwrap_or_default().into(),
            date: date(app, &d.date()),
            amount: amount(d).into(),
            debit: sides(d, Side::Debit),
            credit: sides(d, Side::Credit),
            checked: self.checked(d),
            place: Place::default(),
        }
    }

    fn groups(&self, app: &App) -> Vec<Group> {
        let mut keyed: Vec<(Key, Vec<&DraftView>)> = vec![];
        for d in self.drafts() {
            let key = Self::key(d);
            match keyed.iter_mut().find(|(k, _)| *k == key) {
                Some((_, row)) => row.push(d),
                None => keyed.push((key, vec![d])),
            }
        }
        let mut rows: Vec<_> = keyed.into_iter().map(|(_, row)| row).collect();
        // 束を先に、1件だけのものを後に置く。却下するだけのものは、その後ろ
        rows.sort_by_key(|r| (need(r[0]).0 == 6, r.len() == 1));
        let pack = |r: &mut Vec<&DraftView>| {
            r.sort_by_key(|d| d.date());
            let amounts: Vec<_> = r.iter().map(|d| d.total()).collect();
            let mut reasons: Vec<&str> = vec![];
            for d in r.iter().filter(|d| d.paper.is_none()) {
                if !reasons.contains(&d.draft.reason.as_str()) {
                    reasons.push(&d.draft.reason);
                }
            }
            let simple = r.iter().all(|d| d.draft.body.as_ref().is_some_and(application::DraftBody::is_simple));
            bundle(&heading(r[0]), &reasons.join("、"), simple, r.iter().map(|d| self.card(app, d)).collect(), &amounts)
        };
        let group = |kind| {
            let bundles: Vec<_> = rows.iter().filter(|r| Self::group(r[0]) == kind).cloned().collect();
            let bundles: Vec<_> = bundles.into_iter().map(|mut r| pack(&mut r)).collect();
            Group {
                twins: bundles.iter().filter(|b| b.face.need == 2).map(|b| b.count).sum(),
                privates: bundles.iter().filter(|b| b.face.need == 6).map(|b| b.count).sum(),
                count: bundles.iter().map(|b| b.count).sum(),
                all_checked: bundles.iter().all(|b| b.picked == b.count),
                height: 0.0,
                pair: false,
                bundles: list(bundles),
            }
        };
        (0..4).map(group).collect()
    }
}

/// 変更で合計が変わるなら、前の金額も出す
fn amount(d: &DraftView) -> String {
    match d.before.as_ref().filter(|b| d.draft.action == Action::Update && b.total() != d.total()) {
        Some(before) => format!("{}円 → {}円", yen(before.total()), yen(d.total())),
        None if d.total() == 0 => "金額が不明".into(),
        None => format!("{}円", yen(d.total())),
    }
}

/// 今の年でなければ、年も出す
pub(crate) fn date(app: &App, date: &str) -> SharedString {
    match date.split_once('-') {
        Some((year, _)) if year != app.year.get().to_string() => format!("{year}/{}", day(date)).into(),
        _ => day(date),
    }
}

/// 締める年に残っている、承認待ちの数。日付が決まっていないものも数える
pub(crate) fn left(app: &App, year: u16) -> usize {
    let desk = app.review.borrow();
    let hit = |d: &&DraftView| d.date().is_empty() || d.date().starts_with(&format!("{year}-"));
    desk.sets.iter().flat_map(|s| &s.drafts).filter(hit).count()
}

pub(crate) fn show(app: &App, window: &AppWindow) -> Result<()> {
    let sets = app.ledger.borrow().pending()?;
    let mut desk = app.review.borrow_mut();
    let at = desk.sets.iter().position(|s| s.id == desk.current).unwrap_or(0);
    desk.sets = sets;
    let editing = i64::from(window.global::<ReviewData>().get_editing());
    if editing >= 0 && !desk.sets.iter().flat_map(|s| &s.drafts).any(|d| d.draft.id == editing) {
        // 直しているうちに、却下されたか承認された
        drop(desk);
        close_editor(app);
        desk = app.review.borrow_mut();
    }
    if desk.set().is_none() {
        // 片付いた依頼の、隣を開く
        desk.current = desk.sets.get(at.min(desk.sets.len().saturating_sub(1))).map_or(0, |s| s.id);
    }
    render(app, window, &desk);
    Ok(())
}

fn render(app: &App, window: &AppWindow, desk: &Desk) {
    let data = window.global::<ReviewData>();
    let request = |s: &DraftSet| Request {
        title: (&s.title).into(),
        made: format!("{}  {} {}", s.created_by, day(&s.created_at[..10]), &s.created_at[11..]).into(),
        count: s.drafts.len() as i32,
        asking: s.drafts.iter().filter(|d| need(d).0 > 0).count() as i32,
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
    let groups = desk.groups(app);
    data.set_all_checked(groups[1].count + groups[2].count > 0 && groups[1].all_checked && groups[2].all_checked);
    data.set_picked(desk.drafts().iter().filter(|d| desk.checked(d)).count() as i32);
    put_groups(window, groups);
}

/// 下書きを変えて、描き直す。`f` はうまくいったときの知らせを返す
fn act(app: &App, f: impl FnOnce(&mut application::Ledger, &Desk) -> Result<String>) {
    let done = f(&mut app.ledger.borrow_mut(), &app.review.borrow());
    app.refresh();
    app.with(|window| tell(window, &done.unwrap_or_else(|e| e.to_string())));
}

/// 知らせる。前に却下したものは、もう元に戻せない
fn tell(window: &AppWindow, text: &str) {
    let data = window.global::<ReviewData>();
    data.set_notice(text.into());
    data.set_can_undo(false);
}

fn reject(app: &App, pick: impl Fn(&Desk) -> Vec<i64>) {
    let (set, ids) = {
        let desk = app.review.borrow();
        (desk.current, pick(&desk))
    };
    let mut done = false;
    act(app, |ledger, _| {
        ledger.reject(&ids)?;
        done = true;
        Ok(format!("{}件を却下しました", ids.len()))
    });
    if done {
        app.review.borrow_mut().rejected = Some((set, ids));
        app.with(|window| window.global::<ReviewData>().set_can_undo(true));
    }
}

/// 選び直して、描き直す
fn check(app: &App, on: Option<bool>, hit: impl Fn(&Desk, &DraftView) -> bool) {
    let mut desk = app.review.borrow_mut();
    let new: Vec<_> =
        desk.drafts().iter().filter(|d| hit(&desk, d)).map(|d| (d.draft.id, on.unwrap_or(!desk.checked(d)))).collect();
    desk.checks.extend(new);
    app.with(|window| {
        tell(window, "");
        render(app, window, &desk);
    });
}

/// 選んだ科目を入れる
fn choose(app: &App, id: i32, name: &str, whole: bool) {
    act(app, |ledger, desk| {
        let mut row = desk.row(id.into());
        row.retain(|d| whole || d.draft.id == i64::from(id));
        let account = if name == PRIVATE { None } else { Some(app.account_id(app.index_of(name))) };
        ledger.choose_account(&row.iter().map(|d| &d.draft).collect::<Vec<_>>(), account)?;
        Ok(format!("{}件を「{name}」にしました", row.len()))
    });
}

fn find(desk: &Desk, id: i32) -> Result<&DraftView> {
    desk.drafts().iter().find(|d| d.draft.id == i64::from(id)).ok_or(Error::Conflict)
}

pub(crate) fn wire(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<ReviewData>();
    data.set_requests(ModelRc::new(VecModel::<Request>::default()));
    layout::wire(window);
    let a = app.clone();
    data.on_show(move |i| {
        if !keep_typed(&a) {
            return;
        }
        let mut desk = a.review.borrow_mut();
        desk.current = desk.sets.get(i as usize).map_or(0, |s| s.id);
        a.with(|window| {
            tell(window, "");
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
        check(&a, Some(on), |_, d| [1, 2].contains(&Desk::group(d)));
    });
    let a = app.clone();
    data.on_check_bundle(move |id, on| {
        let ids: Vec<_> = a.review.borrow().row(id.into()).iter().map(|d| d.draft.id).collect();
        check(&a, Some(on), |_, d| ids.contains(&d.draft.id));
    });
    let a = app.clone();
    data.on_reject(move |id| reject(&a, |_| vec![id.into()]));
    let a = app.clone();
    data.on_reject_bundle(move |id| reject(&a, |desk| desk.row(id.into()).iter().map(|d| d.draft.id).collect()));
    let reject_all = |a: &App, why: i32| {
        reject(a, |desk| desk.drafts().iter().filter(|d| need(d).0 == why).map(|d| d.draft.id).collect());
    };
    let a = app.clone();
    data.on_reject_twins(move || reject_all(&a, 2));
    let a = app.clone();
    data.on_reject_privates(move || reject_all(&a, 6));
    let a = app.clone();
    data.on_reject_set(move || {
        // 閉じると、同じ場所に隣のタブの✕が来る。続けて2回押したときの2回目は聞かない
        if a.review.borrow().at.is_some_and(|at| at.elapsed() < Duration::from_millis(600)) {
            return;
        }
        reject(&a, |desk| desk.drafts().iter().map(|d| d.draft.id).collect());
        a.review.borrow_mut().at = Some(Instant::now());
    });
    let a = app.clone();
    data.on_undo(move || {
        let Some((set, ids)) = a.review.borrow_mut().rejected.take() else { return };
        act(&a, |ledger, _| ledger.undo_reject(&ids).map(|()| "元に戻しました".into()));
        // 戻した依頼を開く
        let mut desk = a.review.borrow_mut();
        if desk.sets.iter().any(|s| s.id == set) {
            desk.current = set;
        }
        a.with(|window| render(&a, window, &desk));
    });
    let a = app.clone();
    data.on_settle(move |id| {
        act(&a, |ledger, desk| ledger.settle(&[&find(desk, id)?.draft]).map(|()| String::new()));
    });
    let a = app.clone();
    data.on_settle_bundle(move |id| {
        act(&a, |ledger, desk| {
            let row = desk.row(id.into());
            ledger.settle(&row.iter().map(|d| &d.draft).collect::<Vec<_>>()).map(|()| String::new())
        });
    });
    let a = app.clone();
    data.on_choose_account(move |id, name| choose(&a, id, &name, false));
    let a = app.clone();
    data.on_choose_bundle(move |id, name| choose(&a, id, &name, true));
    let a = app.clone();
    data.on_fill(move |id, amount| {
        act(&a, |ledger, desk| ledger.fill_amount(&find(desk, id)?.draft, &amount).map(|()| "金額を入れました".into()));
    });
    let a = app.clone();
    data.on_open_paper(move |id| {
        let paper = find(&a.review.borrow(), id).map(|d| d.paper.clone().unwrap_or_default());
        let end = paper.and_then(|p| a.files.show(p.as_ref()));
        a.with(|window| {
            tell(window, &end.err().map(|e| e.to_string()).unwrap_or_default());
        });
    });
    let a = app.clone();
    data.on_approve(move || {
        if !keep_typed(&a) {
            return;
        }
        act(&a, |ledger, desk| {
            let picked: Vec<&Draft> = desk.drafts().iter().filter(|d| desk.checked(d)).map(|d| &d.draft).collect();
            ledger.approve(&picked).map(|done| format!("{}件を帳簿に入れました", done.len()))
        });
    });
    let a = app.clone();
    data.on_open_draft(move |row, month| {
        let id =
            a.mistake.borrow().recurrings.items.get(row as usize).and_then(|r| r.months.get(month as usize)?.draft);
        let mut desk = a.review.borrow_mut();
        let has = |s: &&DraftSet| s.drafts.iter().any(|d| Some(d.draft.id) == id);
        let Some(set) = desk.sets.iter().find(has).map(|s| s.id) else { return };
        desk.current = set;
        a.with(|window| {
            let data = window.global::<ReviewData>();
            tell(window, "");
            render(&a, window, &desk);
            reveal(window, id.unwrap_or(-1) as i32);
            data.set_focus(id.unwrap_or(-1) as i32);
            window.set_page(0);
        });
    });
    let a = app.clone();
    data.on_open_set(move |set| {
        a.review.borrow_mut().current = set.into();
        a.with(|window| {
            tell(window, "");
            render(&a, window, &a.review.borrow());
            window.set_page(0);
        });
    });
    wire_editor(app, window);
}

/// 1件か、束の科目を直す
fn wire_editor(app: &Rc<App>, window: &AppWindow) {
    let data = window.global::<ReviewData>();
    let a = app.clone();
    data.on_edit(move |id| {
        if !keep_typed(&a) {
            return;
        }
        let mut kept = None;
        let desk = a.review.borrow();
        let Ok(d) = find(&desk, id) else { return };
        let Some(body) = &d.draft.body else { return };
        let legs = |side| {
            let leg = |l: &LineView| {
                let amount = if l.amount == 0 { "".into() } else { yen(l.amount) };
                Leg { account: a.index(l.account_id), amount }
            };
            list(d.lines.iter().filter(|l| l.side == side).map(leg))
        };
        a.with(|window| {
            let data = window.global::<ReviewData>();
            kept = Some(split::keep(window));
            split::put(window, legs(Side::Debit), legs(Side::Credit));
            data.set_form(DraftForm {
                date: date(&a, &d.date()),
                summary: (&body.summary).into(),
                partner: (&body.partner).into(),
                reason: (&d.draft.reason).into(),
            });
            data.set_form_error("".into());
            data.set_editing(id);
            window.global::<SplitData>().set_dirty(false);
            window.global::<SplitData>().set_amount_first(false);
            arrange(window, true);
        });
        drop(desk);
        a.review.borrow_mut().kept = kept;
    });
    let a = app.clone();
    data.on_save(move || {
        store(&a);
    });
    let a = app.clone();
    data.on_close_editor(move || {
        close_editor(&a);
        a.with(|window| arrange(window, true));
    });
    let a = app.clone();
    data.on_open_bundle(move |key| {
        if keep_typed(&a) {
            a.with(|window| {
                window.global::<ReviewData>().set_open(key);
                arrange(window, true);
            });
        }
    });
    let a = app.clone();
    data.on_switch_side(move |id, credit, account| {
        act(&a, |ledger, desk| {
            let row = desk.row(id.into());
            let me = find(desk, id)?;
            let on = if credit { Side::Credit } else { Side::Debit };
            let line = |l: &LineView| LineInput {
                side: l.side,
                account_id: if l.side == on { a.account_id(account) } else { l.account_id },
                amount: l.amount.to_string(),
            };
            let body = me.draft.editable()?;
            let input = EntryInput {
                date: date(&a, &me.date()).into(),
                summary: body.summary.clone(),
                partner: body.partner.clone(),
                lines: me.lines.iter().map(line).collect(),
            };
            let others: Vec<_> = row.iter().filter(|d| d.draft.id != me.draft.id).map(|d| &d.draft).collect();
            ledger.edit_draft(&me.draft, a.year.get(), &input, &others)?;
            Ok(format!("{}件の科目を変えました", row.len()))
        });
        // 科目が変わっても、束は開いたままにする
        a.with(|window| reveal(window, id));
    });
}

/// 直していたカードを閉じ、よけておいた仕訳の入力を戻す
fn close_editor(app: &App) {
    let kept = app.review.borrow_mut().kept.take();
    app.with(|window| {
        window.global::<ReviewData>().set_editing(-1);
        if let Some(kept) = kept {
            split::give_back(window, kept);
        }
    });
}

/// 直した内容を保存して閉じる。保存できなければ、理由を出して `false`
fn store(app: &App) -> bool {
    let mut done = false;
    app.with(|window| {
        let data = window.global::<ReviewData>();
        let saved = save(app, window);
        done = saved.is_ok();
        if let Err(e) = saved {
            data.set_form_error(e.to_string().into());
            return;
        }
        let id = data.get_editing();
        close_editor(app);
        app.refresh();
        show_moved(window, id);
        tell(window, "1件を直しました");
    });
    done
}

/// 直しかけのカードがあれば保存して閉じる。保存できなければ、そのカードを見せたまま `false`
pub(crate) fn keep_typed(app: &App) -> bool {
    let mut done = true;
    app.with(|window| {
        let data = window.global::<ReviewData>();
        let id = data.get_editing();
        if id < 0 {
            return;
        }
        if window.global::<SplitData>().get_dirty() {
            done = store(app);
            if !done {
                window.set_page(0);
                data.set_focus(id);
            }
        } else {
            close_editor(app);
            arrange(window, true);
        }
    });
    done
}

fn save(app: &App, window: &AppWindow) -> Result<()> {
    let desk = app.review.borrow();
    let form = window.global::<ReviewData>().get_form();
    let d = find(&desk, window.global::<ReviewData>().get_editing())?;
    let line =
        |side| move |l: Leg| LineInput { side, account_id: app.account_id(l.account), amount: l.amount.to_string() };
    let split = window.global::<SplitData>();
    let lines = (split.get_debits().iter().map(line(Side::Debit)))
        .chain(split.get_credits().iter().map(line(Side::Credit)))
        .collect();
    let input =
        EntryInput { date: form.date.into(), summary: form.summary.into(), partner: form.partner.into(), lines };
    app.ledger.borrow_mut().edit_draft(&d.draft, app.year.get(), &input, &[])
}
