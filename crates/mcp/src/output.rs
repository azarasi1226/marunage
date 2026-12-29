//! AIに返す形。
use application::{Books, DraftSet, EntryView, Kind, LineView, MonthState, RecurringView, Side};
use serde::Serialize;

#[derive(Serialize)]
pub struct Account {
    name: String,
    kind: &'static str,
}

fn kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Asset => "資産",
        Kind::Liability => "負債",
        Kind::Equity => "資本",
        Kind::Revenue => "収益",
        Kind::Expense => "費用",
    }
}

pub fn account(a: &application::Account) -> Account {
    Account { name: a.name.to_string(), kind: kind(a.kind) }
}

/// 決まっていないものは出さない
#[derive(Serialize)]
pub struct Leg {
    #[serde(skip_serializing_if = "String::is_empty")]
    account: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    amount: Option<i64>,
}

fn leg(l: &LineView) -> Leg {
    Leg { account: l.account_name.clone(), amount: Some(l.amount).filter(|n| *n > 0) }
}

#[derive(Serialize)]
pub struct Entry {
    no: i64,
    rev: i64,
    date: String,
    summary: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    partner: String,
    debits: Vec<Leg>,
    credits: Vec<Leg>,
}

pub fn entry(e: &EntryView) -> Entry {
    Entry {
        no: e.no.get(),
        rev: e.rev.get(),
        date: e.date.clone(),
        summary: e.summary.clone(),
        partner: e.partner.clone(),
        debits: on(&e.lines, Side::Debit),
        credits: on(&e.lines, Side::Credit),
    }
}

#[derive(Serialize)]
pub struct Found {
    /// 見つかった数。返した数より多いことがある
    pub count: usize,
    pub entries: Vec<Entry>,
}

#[derive(Serialize)]
pub struct Version {
    action: &'static str,
    recorded_at: String,
    #[serde(flatten)]
    entry: Entry,
}

pub fn version(e: &EntryView) -> Version {
    Version { action: e.action.label(), recorded_at: e.recorded_at.clone(), entry: entry(e) }
}

#[derive(Serialize)]
pub struct Balance {
    account: String,
    kind: &'static str,
    /// 年初の残高
    opening: i64,
    amount: i64,
}

#[derive(Serialize)]
pub struct Totals {
    /// 青色申告特別控除を引く前の利益
    profit: i64,
    balances: Vec<Balance>,
}

pub fn books(b: &Books) -> Totals {
    let row = |b: &application::Balance| Balance {
        account: b.account.name.to_string(),
        kind: kind(b.account.kind),
        opening: b.opening,
        amount: b.amount,
    };
    Totals { profit: b.profit, balances: b.balances.iter().map(row).collect() }
}

#[derive(Serialize)]
pub struct Missing {
    summary: String,
    accounts: String,
    /// 最後の1件の金額
    last_amount: i64,
    /// 金額がいつも同じか
    same_amount: bool,
    /// 抜けている月の、いつもの日
    missing: Vec<String>,
}

pub fn missing(r: &RecurringView) -> Missing {
    let months = r.months.iter().filter(|m| m.state == MonthState::Missing);
    Missing {
        summary: r.item.name.clone(),
        accounts: r.accounts.clone(),
        last_amount: r.item.last.amount,
        same_amount: r.item.steady,
        missing: months.map(|m| m.date.to_string()).collect(),
    }
}

#[derive(Serialize)]
pub struct Draft {
    id: i64,
    action: &'static str,
    /// 直すか消す仕訳
    #[serde(skip_serializing_if = "Option::is_none")]
    before: Option<Entry>,
    #[serde(skip_serializing_if = "String::is_empty")]
    date: String,
    summary: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    partner: String,
    debits: Vec<Leg>,
    credits: Vec<Leg>,
    reason: String,
    /// このままでは承認できない理由
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<String>,
}

#[derive(Serialize)]
pub struct Drafts {
    title: String,
    created_by: String,
    created_at: String,
    drafts: Vec<Draft>,
}

pub fn drafts(s: &DraftSet) -> Drafts {
    let draft = |d: &application::DraftView| Draft {
        id: d.draft.id,
        action: if d.before.is_none() { "追加" } else { d.draft.action.label() },
        before: d.before.as_ref().map(entry),
        date: d.date(),
        summary: d.draft.body.as_ref().map(|b| b.summary().to_owned()).unwrap_or_default(),
        partner: d.draft.body.as_ref().map(|b| b.partner().to_owned()).unwrap_or_default(),
        debits: on(&d.lines, Side::Debit),
        credits: on(&d.lines, Side::Credit),
        reason: d.draft.reason.to_string(),
        problem: d.draft.problem().map(|e| e.to_string()),
    };
    Drafts {
        title: s.title.clone(),
        created_by: s.created_by.clone(),
        created_at: s.created_at.clone(),
        drafts: s.drafts.iter().map(draft).collect(),
    }
}

#[derive(Serialize)]
pub struct Proposed {
    pub set: i64,
    pub count: usize,
    pub status: &'static str,
}

/// 借方か貸方の行だけを取り出す
fn on(e: &[LineView], side: Side) -> Vec<Leg> {
    e.iter().filter(|l| l.side == side).map(leg).collect()
}
