//! 仕訳。
use application::{EntryView, LineView};
use domain::{Action, Side};
use rusqlite::{Connection, Row};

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

fn lines(db: &Connection, no: i64, rev: i64) -> rusqlite::Result<Vec<LineView>> {
    let mut st = db.prepare_cached(
        "SELECT side, account_id, account_name, amount FROM entry_lines WHERE entry_no=? AND rev=? ORDER BY line_no",
    )?;
    st.query_map([no, rev], |r| {
        Ok(LineView { side: read_side(r, 0)?, account_id: r.get(1)?, account_name: r.get(2)?, amount: r.get(3)? })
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

fn view(r: &Row) -> rusqlite::Result<EntryView> {
    let text = |i| Ok::<_, rusqlite::Error>(r.get::<_, Option<String>>(i)?.unwrap_or_default());
    Ok(EntryView {
        no: r.get(0)?,
        rev: r.get(1)?,
        action: read_action(r, 2)?,
        date: text(3)?,
        summary: text(4)?,
        partner: text(5)?,
        recorded_at: r.get(6)?,
        lines: vec![],
    })
}
