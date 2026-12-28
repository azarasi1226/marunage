//! 下書き。
use crate::sqlite::{
    broken,
    entry::{read_action, read_side},
    storage,
};
use domain::{Action, Amount, Date, Draft, DraftBody, DraftLine, Result};
use rusqlite::{Connection, OptionalExtension, Row};

mod pending;
mod repository;

/// 承認待ちでなければ `None`
fn read_draft(db: &Connection, id: i64) -> Result<Option<Draft>> {
    read(db, id).optional().map_err(storage)
}

fn read(db: &Connection, id: i64) -> rusqlite::Result<Draft> {
    let (action, target, date, summary, partner, reason, latest) = db
        .prepare_cached(
            "SELECT action, entry_no, base_rev, date, summary, partner, reason,
                    (SELECT rev FROM current_entries c WHERE c.entry_no = d.entry_no)
               FROM drafts d WHERE id=? AND status='pending'",
        )?
        .query_row([id], |r| {
            let target = r.get::<_, Option<i64>>(1)?.zip(r.get::<_, Option<i64>>(2)?);
            let text = |i| Ok::<_, rusqlite::Error>(r.get::<_, Option<String>>(i)?.unwrap_or_default());
            let latest: Option<i64> = r.get(7)?;
            Ok((read_action(r, 0)?, target, read_date(r, 3)?, text(4)?, text(5)?, r.get(6)?, latest))
        })?;
    let body = if action == Action::Delete {
        None
    } else {
        let lines = db
            .prepare_cached("SELECT side, account_id, amount FROM draft_lines WHERE draft_id=? ORDER BY line_no")?
            .query_map([id], |r| {
                let amount = r.get::<_, Option<i64>>(2)?.map(Amount::new).transpose().map_err(broken)?;
                Ok(DraftLine { side: read_side(r, 0)?, account_id: r.get::<_, Option<i64>>(1)?.unwrap_or(0), amount })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Some(DraftBody { date, summary, partner, lines })
    };
    Ok(Draft { id, action, target, body, reason, outdated: latest != target.map(|t| t.1) })
}

fn read_date(r: &Row, i: usize) -> rusqlite::Result<Option<Date>> {
    r.get::<_, Option<String>>(i)?.map(|s| s.parse().map_err(broken)).transpose()
}
