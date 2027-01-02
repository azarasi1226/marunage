//! 下書きから、カードと束を作る。
use super::Desk;
use super::layout::{Asking, bundle, card_side, count, split};
use crate::ui::{Before, Blank, Card, CardLine, CardSide, Found, Group, Need, Place};
use crate::{App, list, yen};
use application::{Action, DraftBody, DraftView, EntryView, Error, LineView, Purse, Side};

/// 確認が必要な理由と、カードに出す言葉
pub fn need(d: &DraftView) -> (Need, String) {
    match d.draft.problem() {
        None => (Need::None, String::new()),
        Some(Error::Private) => (Need::Alien, "事業と関係ないお金".into()),
        Some(Error::Twin(_)) => (Need::Twin, "登録済みかも？".into()),
        Some(Error::SameReceipt(n)) => (Need::Copies, format!("同じ領収書と思われるものが{n}枚あります")),
        Some(Error::NoAccount) => (Need::Account, "科目が不明".into()),
        Some(Error::BadAmount) => (Need::Amount, "金額が不明".into()),
        Some(Error::BadDate) => (Need::Date, "日付が不明".into()),
        Some(Error::EmptySummary) => (Need::Summary, "摘要がない".into()),
        Some(Error::Unbalanced { .. }) => (Need::Fix, "借方と貸方が合わない".into()),
        Some(Error::SameSides) => (Need::Fix, "借方と貸方が同じ科目".into()),
        Some(e) => (Need::Fix, e.to_string()),
    }
}

/// カードの上で入れる、まだ決まっていない所
#[derive(Default)]
struct Blanks {
    account: bool,
    amount: bool,
    date: bool,
    summary: bool,
}

fn blanks(d: &DraftView) -> Blanks {
    let on_card = [Need::Account, Need::Amount, Need::Date, Need::Summary].contains(&need(d).0);
    let Some(body) = d.draft.body.as_ref().filter(|_| on_card) else { return Blanks::default() };
    Blanks {
        account: lacks_account(d),
        amount: body.lines.iter().any(|l| l.amount.is_none()),
        date: body.date.is_none(),
        summary: body.summary.is_none(),
    }
}

/// 科目が空いているか
pub fn lacks_account(d: &DraftView) -> bool {
    d.draft.body.as_ref().is_some_and(|b| b.lines.iter().any(|l| l.account_id.is_none()))
}

/// 束ねずに1枚で出すか。束の表には、科目のほかに入れる欄がない
pub fn stands_alone(d: &DraftView) -> bool {
    let b = blanks(d);
    let lacks = [b.account, b.amount, b.date, b.summary].into_iter().filter(|lacks| *lacks).count();
    [Need::Fix, Need::Copies].contains(&need(d).0) || b.summary || lacks > 1 || lacks > 0 && !is_simple(d)
}

/// 借方と貸方に、科目が1つずつか
fn is_simple(d: &DraftView) -> bool {
    d.draft.body.as_ref().is_some_and(DraftBody::is_simple)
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
fn side(app: &App, d: &DraftView, on: Side) -> CardSide {
    let new: Vec<_> = d.lines.iter().filter(|l| l.side == on).collect();
    let old = before(d).map(|b| lines(&b.lines, on));
    let Blanks { account, amount, .. } = blanks(d);
    let mut side = card_side(&lines(&d.lines, on), old.as_deref(), false);
    side.accounts = list(new.iter().filter_map(|l| l.account_id).map(|id| app.index(id)));
    if is_simple(d) {
        side.unknown = account && new[0].account_id.is_none();
    } else if (account || amount) && new.iter().any(|l| l.account_id.is_none() || l.amount == 0) {
        side.lines = list(new.iter().enumerate().map(|(nth, l)| CardLine {
            nth: nth as i32,
            name: l.account_name.as_str().into(),
            amount: if new.len() > 1 { yen(l.amount) } else { "".into() },
            no_account: l.account_id.is_none(),
            no_amount: l.amount == 0,
        }));
    }
    // 合わないときは、科目が1つでも金額を出す
    if let (Some(Error::Unbalanced { .. }), [one]) = (d.draft.problem(), &new[..]) {
        let amounts = if side.same.is_empty() { &mut side.changed_amounts } else { &mut side.same_amounts };
        *amounts = yen(one.amount);
    }
    side
}

pub type Key = (i32, (Need, String), [String; 2], [Vec<String>; 4]);

/// 束を見分けるもの。片付けている途中なら、どこのお金が動いたかも見る。1枚だけで出すなら、下書きの番号も付ける
pub type Row = (Key, Option<Purse>, Option<i64>);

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

/// 確認が必要なとき、どこのお金が動いたか。全部片付くまで、はじめと同じ答えにする。同じ領収書と思われるものは、1枚めに合わせる
pub fn purse(app: &App, desk: &Desk, d: &DraftView) -> Option<Purse> {
    let first = first(d);
    let d = desk.drafts().iter().find(|o| o.draft.id == first).unwrap_or(d);
    desk.stay(d).map_or_else(|| first_purse(app, d), |s| s.purse)
}

/// 並べ始めたとき、どこのお金が動いたか。確認が要らなければ `None`
pub fn first_purse(app: &App, d: &DraftView) -> Option<Purse> {
    let body = d.draft.body.as_ref().filter(|_| need(d).0 != Need::None)?;
    Some(Purse::of(body, &app.accounts.borrow()))
}

/// カードに出す下書きの番号。同じ領収書と思われるものは、1枚めのカードにまとめる
pub fn first(d: &DraftView) -> i64 {
    let copies = d.draft.copies.iter().filter(|_| need(d).0 == Need::Copies);
    copies.copied().fold(d.draft.id, i64::min)
}

/// `copies` は、このカードで聞くもの。同じ領収書と思われるものでなければ、`d` だけ
fn card(app: &App, desk: &Desk, d: &DraftView, copies: &[&DraftView]) -> Card {
    let Blanks { amount, date: no_date, summary: no_summary, .. } = blanks(d);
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
    let (wrong_at, wrong) = desk.wrongs.get(&d.draft.id).cloned().unwrap_or((Blank::Date, String::new()));
    Card {
        id: d.draft.id as i32,
        kind: group(d),
        need,
        alert: alert.into(),
        twin: d.twin.as_ref().map(|t| found(app, t)).unwrap_or_default(),
        papers: list(copies.iter().filter(|o| o.paper.is_some()).map(|o| o.draft.id as i32)),
        copies: if need == Need::Copies { copies.len() as i32 } else { 0 },
        // 科目が3つ以上なら、金額は行ごとに入れる
        no_amount: amount && is_simple(d),
        no_date,
        no_summary,
        no_account: lacks_account(d),
        wrong: wrong.into(),
        wrong_at,
        reason: if d.draft.action == Action::Delete { d.draft.reason.as_str().into() } else { "".into() },
        gap: match d.draft.problem() {
            Some(Error::Unbalanced { debit, credit }) => format!("差 {}円", yen((debit - credit).abs())).into(),
            _ => "".into(),
        },
        own: purse(app, desk, d) == Some(Purse::Own),
        name: name.into(),
        partner: partner.unwrap_or_default().into(),
        date: app.date(&d.date()),
        amount: total(d.total()).into(),
        debit: side(app, d, Side::Debit),
        credit: side(app, d, Side::Credit),
        paired: old.is_some(),
        old: old.map(|b| was(app, d, b, old_name)).unwrap_or_default(),
        checked: desk.checked(d),
        place: Place::default(),
    }
}

/// 登録済みかもしれない仕訳。摘要と同じ取引先は出さない
fn found(app: &App, twin: &EntryView) -> Found {
    let partner = Some(&twin.partner).filter(|p| !p.is_empty() && **p != twin.summary);
    let partner = partner.map(|p| format!("({p})")).unwrap_or_default();
    // 年末と年始では、隣の年の仕訳が見つかることがある
    let here = twin.date.starts_with(&format!("{}-", app.year.get()));
    Found {
        no: if here { twin.no.get() as i32 } else { 0 },
        name: format!("{} {}{partner}", app.date(&twin.date), twin.summary).into(),
        amount: total(twin.total()).into(),
    }
}

/// 変更の、左に出すカード
fn was(app: &App, d: &DraftView, old: &EntryView, name: String) -> Before {
    let side = |on| card_side(&lines(&old.lines, on), Some(&lines(&d.lines, on)), false);
    Before {
        partner: if old.partner == name { "".into() } else { old.partner.as_str().into() },
        name: name.into(),
        date: app.date(&old.date),
        amount: total(old.total()).into(),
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
    let one_card = |r: &[&DraftView]| need(r[0]).0 == Need::Copies;
    // 束を先に、1枚だけのものを後に置く
    rows.sort_by_key(|r| r.len() == 1 || one_card(r));
    let pack = |r: &mut Vec<&DraftView>| {
        r.sort_by_key(|d| d.date());
        let cards = if one_card(r) {
            vec![card(app, desk, r[0], r)]
        } else {
            r.iter().map(|d| card(app, desk, d, &[*d])).collect()
        };
        let amounts: Vec<_> = r.iter().map(|d| [d.total(), before(d).map_or(0, |b| b.total())]).collect();
        let mut reasons: Vec<&str> = vec![];
        // 領収書は出すほどの理由がなく、削除はカードに出す
        for d in r.iter().filter(|d| d.paper.is_none() && d.draft.action != Action::Delete) {
            if !reasons.contains(&d.draft.reason.as_str()) {
                reasons.push(d.draft.reason.as_str());
            }
        }
        let simple = r.iter().all(|d| is_simple(d));
        let [name, old_name] = headings(r[0]);
        bundle([&name, &old_name], &reasons.join("、"), simple, cards, &amounts)
    };
    let group = |kind| {
        let (mut asking, mut parts, mut bundles) = (vec![], vec![], vec![]);
        for mut r in rows.iter().filter(|r| group(r[0]) == kind).cloned() {
            let unknown = r.iter().filter(|d| lacks_account(d)).count() as i32;
            match purse(app, desk, r[0]) {
                Some(purse) => asking.push(Asking { purse, unknown, bundle: pack(&mut r) }),
                None => bundles.push(pack(&mut r)),
            }
        }
        if !asking.is_empty() {
            (parts, bundles) = split(asking);
        }
        Group {
            twins: bundles.iter().filter(|b| b.face.need == Need::Twin).map(|b| b.count).sum(),
            count: bundles.iter().map(count).sum(),
            all_checked: bundles.iter().all(|b| b.picked == b.count),
            height: 0.0,
            pair: false,
            parts: list(parts),
            bundles: list(bundles),
        }
    };
    (0..4).map(group).collect()
}

fn total(total: i64) -> String {
    if total == 0 { "金額が不明".into() } else { format!("{}円", yen(total)) }
}
