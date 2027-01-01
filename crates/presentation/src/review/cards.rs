//! 下書きから、カードと束を作る。
use super::Desk;
use super::layout::{bundle, card_side, split};
use crate::ui::{Before, Card, CardSide, Found, Group, Need, Place};
use crate::{App, list, yen};
use application::{Action, DraftBody, DraftView, EntryView, Error, LineView, Purse, Side};

/// 確認が必要な理由と、カードに出す言葉
pub fn need(d: &DraftView) -> (Need, String) {
    let blank = d.lines.iter().filter(|l| l.account_id.is_none()).count();
    match d.draft.problem() {
        None => (Need::None, String::new()),
        Some(Error::Conflict) => (Need::Stale, "仕訳が変わっている".into()),
        Some(Error::Private) => (Need::Edit, "個人のお金だけの動き".into()),
        Some(Error::Twin(_)) => (Need::Twin, "二重かも？".into()),
        Some(Error::NoAccount) => {
            (if blank == 1 && d.lines.len() == 2 { Need::Account } else { Need::Edit }, "科目が不明".into())
        }
        Some(Error::BadAmount) => (if d.lines.len() == 2 { Need::Amount } else { Need::Edit }, "金額が不明".into()),
        Some(Error::BadDate) => (Need::Date, "日付が不明".into()),
        Some(Error::EmptySummary) => (Need::Edit, "摘要がない".into()),
        Some(Error::Unbalanced { .. }) => (Need::Edit, "借方と貸方が合わない".into()),
        Some(Error::SameSides) => (Need::Edit, "借方と貸方が同じ科目".into()),
        Some(e) => (Need::Edit, e.to_string()),
    }
}

/// カードの上で入れる、まだ決まっていない所
#[derive(Default)]
struct Blanks {
    account: bool,
    amount: bool,
    date: bool,
}

fn blanks(d: &DraftView) -> Blanks {
    let on_card = [Need::Account, Need::Amount, Need::Date].contains(&need(d).0);
    let Some(body) = d.draft.body.as_ref().filter(|_| on_card) else { return Blanks::default() };
    Blanks {
        account: body.lines.iter().any(|l| l.account_id.is_none()),
        amount: body.lines.iter().any(|l| l.amount.is_none()),
        date: body.date.is_none(),
    }
}

/// 足りない所が2つ以上あるか。全部をカードの上で入れられるように、束ねずに1枚で出す
pub fn lacks_many(d: &DraftView) -> bool {
    let b = blanks(d);
    [b.account, b.amount, b.date].into_iter().filter(|lacks| *lacks).count() > 1
}

/// 束の名前。領収書は1枚ずつ店が違うので、科目でまとめる
fn heading(d: &DraftView) -> String {
    match d.lines.iter().find(|l| l.side == Side::Debit).filter(|_| d.paper.is_some()) {
        Some(l) if l.account_id.is_none() => "領収書".into(),
        Some(l) => l.account_name.clone(),
        None => d.name().to_string(),
    }
}

/// 科目の名前と金額
fn lines(of: &[LineView], side: Side) -> Vec<(String, i64)> {
    let name =
        |l: &LineView| if l.account_id.is_none() { "科目が不明".to_owned() } else { l.account_name.clone() };
    of.iter().filter(|l| l.side == side).map(|l| (name(l), l.amount)).collect()
}

/// 変更前の仕訳。変更でなければ `None`
fn before(d: &DraftView) -> Option<&EntryView> {
    d.before.as_ref().filter(|_| d.draft.action == Action::Update)
}

/// 下書きの借方か貸方。変更なら、変わる所が分かるようにする
fn side(d: &DraftView, on: Side) -> CardSide {
    let new: Vec<_> = d.lines.iter().filter(|l| l.side == on).collect();
    let old = before(d).map(|b| lines(&b.lines, on));
    card_side(&lines(&d.lines, on), old.as_deref(), new.len() == 1 && new[0].account_id.is_none())
}

pub type Key = (i32, (Need, String), [String; 2], [Vec<String>; 4]);

/// 束を見分けるもの。1枚だけで出すなら、下書きの番号も付ける
pub type Row = (Key, Option<i64>);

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
    let names = |of: &[LineView], on| lines(of, on).into_iter().map(|l| l.0).collect();
    let old = before(d).map_or(&[][..], |b| &b.lines);
    let sides = [(&d.lines[..], Side::Debit), (&d.lines, Side::Credit), (old, Side::Debit), (old, Side::Credit)];
    (group(d), need(d), headings(d), sides.map(|(of, on)| names(of, on)))
}

/// 束の名前の、後と前
fn headings(d: &DraftView) -> [String; 2] {
    [heading(d), before(d).map(|_| d.old_name()).unwrap_or_default()]
}

/// 科目が1つだけ不明なとき、どこのお金が動いたか。ほかにも足りなければ、科目を選んだあとも同じ答えにする
pub fn purse(app: &App, desk: &Desk, d: &DraftView) -> Option<Purse> {
    desk.stay(d).unwrap_or_else(|| unknown_purse(app, d))
}

/// 科目が1つだけ不明なとき、どこのお金が動いたか
pub fn unknown_purse(app: &App, d: &DraftView) -> Option<Purse> {
    let body = d.draft.body.as_ref().filter(|_| need(d).0 == Need::Account)?;
    Purse::of(body, &app.accounts.borrow())
}

fn card(app: &App, desk: &Desk, d: &DraftView) -> Card {
    let Blanks { amount: no_amount, date: no_date, .. } = blanks(d);
    let (need, alert) = need(d);
    // 店の名前しか分からないときは、摘要と取引先が同じになる。2回は出さない
    let new = d.draft.body.as_ref().map(|b| b.partner());
    let partner = new.or(d.before.as_ref().map(|b| b.partner.as_str())).filter(|p| *p != d.name());
    let old = before(d);
    // 「6月分」のような所だけが変わるなら、摘要をそのまま出す
    let whole =
        d.draft.body.as_ref().zip(old).filter(|(new, old)| d.name() == d.old_name() && new.summary() != old.summary);
    let [name, old_name] = match whole {
        Some((new, old)) => [new.summary().to_owned(), old.summary.clone()],
        None => [d.name(), d.old_name()],
    };
    Card {
        id: d.draft.id as i32,
        kind: group(d),
        need,
        alert: alert.into(),
        twin: d.twin.as_ref().map(|t| found(app, t)).unwrap_or_default(),
        paper: d.paper.is_some(),
        no_amount,
        no_date,
        own: purse(app, desk, d).is_some_and(Purse::is_own),
        name: name.into(),
        partner: partner.unwrap_or_default().into(),
        date: app.date(&d.date()),
        amount: amount(d.total()).into(),
        debit: side(d, Side::Debit),
        credit: side(d, Side::Credit),
        paired: old.is_some(),
        old: old.map(|b| was(app, d, b, old_name)).unwrap_or_default(),
        checked: desk.checked(d),
        place: Place::default(),
    }
}

/// 二重かもしれない仕訳。摘要と同じ取引先は出さない
fn found(app: &App, twin: &EntryView) -> Found {
    let partner = Some(&twin.partner).filter(|p| !p.is_empty() && **p != twin.summary);
    let partner = partner.map(|p| format!("({p})")).unwrap_or_default();
    // 年末と年始では、隣の年の仕訳が見つかることがある
    let here = twin.date.starts_with(&format!("{}-", app.year.get()));
    Found {
        no: if here { twin.no.get() as i32 } else { 0 },
        name: format!("{} {}{partner}", app.date(&twin.date), twin.summary).into(),
        amount: amount(twin.total()).into(),
    }
}

/// 変更の、左に出すカード
fn was(app: &App, d: &DraftView, old: &EntryView, name: String) -> Before {
    let side = |on| card_side(&lines(&old.lines, on), Some(&lines(&d.lines, on)), false);
    Before {
        partner: if old.partner == name { "".into() } else { old.partner.as_str().into() },
        name: name.into(),
        date: app.date(&old.date),
        amount: amount(old.total()).into(),
        debit: side(Side::Debit),
        credit: side(Side::Credit),
    }
}

/// 開いている依頼のカードを、種類ごとに束ねる
pub fn groups(app: &App, desk: &Desk) -> Vec<Group> {
    let mut keyed: Vec<(Row, Vec<&DraftView>)> = vec![];
    for d in desk.drafts() {
        let key = desk.key(d);
        match keyed.iter_mut().find(|(k, _)| *k == key) {
            Some((_, row)) => row.push(d),
            None => keyed.push((key, vec![d])),
        }
    }
    let mut rows: Vec<_> = keyed.into_iter().map(|(_, row)| row).collect();
    // 束を先に、1件だけのものを後に置く
    rows.sort_by_key(|r| r.len() == 1);
    let pack = |r: &mut Vec<&DraftView>| {
        r.sort_by_key(|d| d.date());
        let amounts: Vec<_> = r.iter().map(|d| [d.total(), before(d).map_or(0, |b| b.total())]).collect();
        let mut reasons: Vec<&str> = vec![];
        for d in r.iter().filter(|d| d.paper.is_none()) {
            if !reasons.contains(&d.draft.reason.as_str()) {
                reasons.push(d.draft.reason.as_str());
            }
        }
        let simple = r.iter().all(|d| d.draft.body.as_ref().is_some_and(DraftBody::is_simple));
        let [name, old_name] = headings(r[0]);
        bundle(
            [&name, &old_name],
            &reasons.join("、"),
            simple,
            r.iter().map(|d| card(app, desk, d)).collect(),
            &amounts,
        )
    };
    let group = |kind| {
        let bundles: Vec<_> = rows.iter().filter(|r| group(r[0]) == kind).cloned().collect();
        let bundles = bundles.into_iter().map(|mut r| (purse(app, desk, r[0]), pack(&mut r))).collect();
        let (parts, bundles) = split(bundles);
        Group {
            twins: bundles.iter().filter(|b| b.face.need == Need::Twin).map(|b| b.count).sum(),
            count: bundles.iter().map(|b| b.count).sum(),
            all_checked: bundles.iter().all(|b| b.picked == b.count),
            height: 0.0,
            pair: false,
            parts: list(parts),
            bundles: list(bundles),
        }
    };
    (0..4).map(group).collect()
}

fn amount(total: i64) -> String {
    if total == 0 { "金額が不明".into() } else { format!("{}円", yen(total)) }
}
