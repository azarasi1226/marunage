//! 下書きから、カードと束を作る。
use super::Desk;
use super::layout::bundle;
use crate::ui::{Card, CardSide, Group, Need, Place};
use crate::{App, list, yen};
use application::{Action, DraftBody, DraftView, Error, LineView, Side};
use slint::SharedString;

/// 確認が必要な理由と、カードに出す言葉
pub fn need(d: &DraftView) -> (Need, String) {
    let blank = d.lines.iter().filter(|l| l.account_id.is_none()).count();
    match d.draft.problem() {
        None => (Need::None, String::new()),
        Some(Error::Conflict) => (Need::Stale, "仕訳が変わっている".into()),
        Some(Error::Private) => (Need::Private, "私用とみた".into()),
        Some(Error::Twin(_)) => (Need::Twin, "二重かも".into()),
        Some(Error::NoAccount) => {
            (if blank == 1 && d.lines.len() == 2 { Need::Account } else { Need::Edit }, "科目が不明".into())
        }
        Some(Error::BadAmount) => (if d.lines.len() == 2 { Need::Amount } else { Need::Edit }, "金額が不明".into()),
        Some(Error::BadDate) => (Need::Edit, "日付が不明".into()),
        Some(Error::EmptySummary) => (Need::Edit, "摘要がない".into()),
        Some(Error::Unbalanced { .. }) => (Need::Edit, "借方と貸方が合わない".into()),
        Some(Error::SameSides) => (Need::Edit, "借方と貸方が同じ科目".into()),
        Some(e) => (Need::Edit, e.to_string()),
    }
}

/// 束の名前。領収書は1枚ずつ店が違うので、科目でまとめる
fn heading(d: &DraftView) -> String {
    match d.lines.iter().find(|l| l.side == Side::Debit).filter(|_| d.paper.is_some()) {
        Some(l) if l.account_id.is_none() => "領収書".into(),
        Some(l) => l.account_name.clone(),
        None => d.name().to_string(),
    }
}

fn side(new: &[LineView], old: Option<&[LineView]>, side: Side) -> CardSide {
    fn on(lines: &[LineView], side: Side) -> Vec<&LineView> {
        lines.iter().filter(|l| l.side == side).collect()
    }
    let name =
        |l: &&LineView| if l.account_id.is_none() { "科目が不明".to_owned() } else { l.account_name.clone() };
    let names = |lines: &[&LineView]| lines.iter().map(name).collect::<Vec<_>>().join("\n");
    let lines = on(new, side);
    let amounts = lines.iter().map(|l| yen(l.amount).to_string()).collect::<Vec<_>>().join("\n");
    CardSide {
        names: names(&lines).into(),
        amounts: if lines.len() > 1 { amounts.into() } else { "".into() },
        before: old.map(|old| names(&on(old, side))).filter(|b| *b != names(&lines)).unwrap_or_default().into(),
        unknown: lines.len() == 1 && lines[0].account_id.is_none(),
    }
}

/// 下書きの借方か貸方。変更なら、変わる前の科目も入れる
fn sides(d: &DraftView, on: Side) -> CardSide {
    let old = d.before.as_ref().filter(|_| d.draft.action == Action::Update).map(|b| &b.lines[..]);
    side(&d.lines, old, on)
}

type Key = (i32, (Need, String), String, [(SharedString, SharedString); 2]);

/// 並べる場所。確認が必要なものは、種類によらず先頭に出す
pub fn group(d: &DraftView) -> i32 {
    match d.draft.action {
        _ if need(d).0 != Need::None => 0,
        Action::Update => 2,
        Action::Delete => 3,
        _ => 1,
    }
}

/// これが同じものを1つの束にする。科目が1つでも違えば、別の束になる
pub fn key(d: &DraftView) -> Key {
    let names = [Side::Debit, Side::Credit].map(|s| sides(d, s)).map(|s| (s.names, s.before));
    (group(d), need(d), heading(d), names)
}

fn card(app: &App, d: &DraftView, checked: bool) -> Card {
    let (need, alert) = need(d);
    // 店の名前しか分からないときは、摘要と取引先が同じになる。2回は出さない
    let new = d.draft.body.as_ref().map(|b| b.partner());
    let partner = new.or(d.before.as_ref().map(|b| b.partner.as_str())).filter(|p| *p != d.name());
    Card {
        id: d.draft.id as i32,
        kind: group(d),
        need,
        alert: alert.into(),
        twin: d.twin.as_ref().map(|t| format!("{} {}", app.date(&t.date), t.summary)).unwrap_or_default().into(),
        paper: d.paper.is_some(),
        name: d.name().into(),
        partner: partner.unwrap_or_default().into(),
        date: app.date(&d.date()),
        amount: amount(d).into(),
        debit: sides(d, Side::Debit),
        credit: sides(d, Side::Credit),
        checked,
        place: Place::default(),
    }
}

/// 開いている依頼のカードを、種類ごとに束ねる
pub fn groups(app: &App, desk: &Desk) -> Vec<Group> {
    let mut keyed: Vec<(Key, Vec<&DraftView>)> = vec![];
    for d in desk.drafts() {
        let key = key(d);
        match keyed.iter_mut().find(|(k, _)| *k == key) {
            Some((_, row)) => row.push(d),
            None => keyed.push((key, vec![d])),
        }
    }
    let mut rows: Vec<_> = keyed.into_iter().map(|(_, row)| row).collect();
    // 束を先に、1件だけのものを後に置く。私用とみたものは、その後ろ
    rows.sort_by_key(|r| (need(r[0]).0 == Need::Private, r.len() == 1));
    let pack = |r: &mut Vec<&DraftView>| {
        r.sort_by_key(|d| d.date());
        let amounts: Vec<_> = r.iter().map(|d| d.total()).collect();
        let mut reasons: Vec<&str> = vec![];
        for d in r.iter().filter(|d| d.paper.is_none()) {
            if !reasons.contains(&d.draft.reason.as_str()) {
                reasons.push(d.draft.reason.as_str());
            }
        }
        let simple = r.iter().all(|d| d.draft.body.as_ref().is_some_and(DraftBody::is_simple));
        bundle(
            &heading(r[0]),
            &reasons.join("、"),
            simple,
            r.iter().map(|d| card(app, d, desk.checked(d))).collect(),
            &amounts,
        )
    };
    let group = |kind| {
        let bundles: Vec<_> = rows.iter().filter(|r| group(r[0]) == kind).cloned().collect();
        let bundles: Vec<_> = bundles.into_iter().map(|mut r| pack(&mut r)).collect();
        Group {
            twins: bundles.iter().filter(|b| b.face.need == Need::Twin).map(|b| b.count).sum(),
            privates: bundles.iter().filter(|b| b.face.need == Need::Private).map(|b| b.count).sum(),
            count: bundles.iter().map(|b| b.count).sum(),
            all_checked: bundles.iter().all(|b| b.picked == b.count),
            height: 0.0,
            pair: false,
            bundles: list(bundles),
        }
    };
    (0..4).map(group).collect()
}

/// 変更で合計が変わるなら、前の金額も出す
fn amount(d: &DraftView) -> String {
    match d.before.as_ref().filter(|b| d.draft.action == Action::Update && b.total() != d.total()) {
        Some(before) => format!("{}円 → {}円", yen(before.total()), yen(d.total())),
        None if d.total() == 0 => "金額が不明".into(),
        None => format!("{}円", yen(d.total())),
    }
}
