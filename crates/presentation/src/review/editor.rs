//! カードを、広げたその場で直す。
use super::layout::{arrange, reveal, show_moved};
use super::{act, find};
use crate::ui::{AppWindow, DraftForm, Leg, Page, ReviewData, SplitData};
use crate::{App, list, split, yen};
use application::{EntryInput, LineInput, LineView, Result, Side};
use slint::ComponentHandle;
use std::rc::Rc;

pub fn wire(app: &Rc<App>, window: &AppWindow) {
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
                date: a.date(&d.date()),
                summary: body.summary().into(),
                partner: body.partner().into(),
                reason: d.draft.reason.as_str().into(),
            });
            data.set_form_error("".into());
            data.set_editing(id);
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
        close(&a);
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
                date: a.date(&me.date()).into(),
                summary: body.summary().into(),
                partner: body.partner().into(),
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
pub fn close(app: &App) {
    let kept = app.review.borrow_mut().kept.take();
    app.with(|window| {
        window.global::<ReviewData>().set_editing(-1);
        if let Some(kept) = kept {
            split::give_back(window, kept);
        }
    });
}

/// 日付を直して、ほかの年の分になったことの知らせ
fn moved(app: &App, id: i64) -> Option<String> {
    if app.review.borrow().sets.iter().flat_map(|s| &s.drafts).any(|d| d.draft.id == id) {
        return None;
    }
    let sets = app.ledger.borrow().pending().ok()?;
    let year = sets.iter().flat_map(|s| &s.drafts).find(|d| d.draft.id == id)?.year;
    Some(format!("{year}年の承認待ちに移しました"))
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
        close(app);
        app.refresh();
        show_moved(window, id);
        data.set_notice(moved(app, id.into()).unwrap_or_else(|| "1件を直しました".into()).into());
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
                window.set_page(Page::Review);
                data.set_focus(id);
            }
        } else {
            close(app);
            arrange(window, true);
        }
    });
    done
}

fn save(app: &App, window: &AppWindow) -> Result<()> {
    let desk = app.review.borrow();
    let form = window.global::<ReviewData>().get_form();
    let d = find(&desk, window.global::<ReviewData>().get_editing())?;
    let input = EntryInput {
        date: form.date.into(),
        summary: form.summary.into(),
        partner: form.partner.into(),
        lines: split::lines(app, window),
    };
    app.ledger.borrow_mut().edit_draft(&d.draft, app.year.get(), &input, &[])
}
