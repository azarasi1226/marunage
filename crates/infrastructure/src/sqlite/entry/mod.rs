//! 仕訳。
use crate::sqlite::{SqliteLedger, read_id, read_id_or_none, read_text};
use application::{EntryView, LineView};
use domain::{AccountId, AccountRepository, Action, EntryNo, Result, Rev, Side};
use rusqlite::{Connection, Row};
use std::collections::HashMap;

mod entries;
mod history;
mod repository;
pub(super) use repository::{find, write_revision};

// 登録日時は世界時で保存し、このPCの時刻で返す
pub(super) const COLUMNS: &str =
    "entry_no, rev, action, date, summary, partner, strftime('%Y-%m-%d %H:%M', recorded_at, 'localtime')";

pub(super) fn read_side(r: &Row, i: usize) -> rusqlite::Result<Side> {
    Ok(if r.get_ref(i)?.as_str()? == "debit" { Side::Debit } else { Side::Credit })
}

pub(super) fn side_text(side: Side) -> &'static str {
    if side == Side::Debit { "debit" } else { "credit" }
}

pub(super) fn action_text(action: Action) -> &'static str {
    match action {
        Action::Create => "create",
        Action::Update => "update",
        Action::Delete => "delete",
        Action::Restore => "restore",
    }
}

pub(super) fn read_action(r: &Row, i: usize) -> rusqlite::Result<Action> {
    Ok(match r.get_ref(i)?.as_str()? {
        "create" => Action::Create,
        "update" => Action::Update,
        "delete" => Action::Delete,
        _ => Action::Restore,
    })
}

fn lines(db: &Connection, no: EntryNo, rev: Rev) -> rusqlite::Result<Vec<LineView>> {
    let mut st = db.prepare_cached(
        "SELECT side, account_id, account_name, amount FROM entry_lines WHERE entry_no=? AND rev=? ORDER BY line_no",
    )?;
    st.query_map([no.get(), rev.get()], |r| {
        Ok(LineView {
            side: read_side(r, 0)?,
            account_id: read_id_or_none(r, 1, AccountId::new)?,
            account_name: r.get(2)?,
            amount: r.get(3)?,
        })
    })?
    .collect()
}

pub(super) fn views(db: &Connection, sql: &str, args: impl rusqlite::Params) -> rusqlite::Result<Vec<EntryView>> {
    let mut st = db.prepare_cached(sql)?;
    let mut views = st.query_map(args, view)?.collect::<rusqlite::Result<Vec<_>>>()?;
    for v in &mut views {
        v.lines = lines(db, v.no, v.rev)?;
    }
    Ok(views)
}

/// 科目の番号と、今の名前
pub(super) struct Names(HashMap<AccountId, String>);

impl Names {
    pub fn read(ledger: &SqliteLedger) -> Result<Self> {
        Ok(Self(ledger.accounts()?.into_iter().map(|a| (a.id, a.name.to_string())).collect()))
    }

    /// 選んでいなければ空
    pub fn of(&self, id: Option<AccountId>) -> String {
        id.and_then(|id| self.0.get(&id)).cloned().unwrap_or_default()
    }

    /// 版には登録したときの名前が残っているので、今の名前にそろえる
    pub fn renew(&self, view: &mut EntryView) {
        for l in &mut view.lines {
            if let Some(name) = l.account_id.and_then(|id| self.0.get(&id)) {
                l.account_name.clone_from(name);
            }
        }
    }
}

fn view(r: &Row) -> rusqlite::Result<EntryView> {
    Ok(EntryView {
        no: read_id(r, 0, EntryNo::new)?,
        rev: read_id(r, 1, Rev::new)?,
        action: read_action(r, 2)?,
        date: read_text(r, 3)?,
        summary: read_text(r, 4)?,
        partner: read_text(r, 5)?,
        recorded_at: r.get(6)?,
        lines: vec![],
    })
}
