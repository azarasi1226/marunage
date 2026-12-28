//! 下書きの保存と承認。
use super::{
    SqliteLedger,
    entry::{COLUMNS, action_text, read_action, read_side, side_text, views, write_revision},
    storage,
};
use application::{
    Action, DraftBody, DraftLine, DraftRepository, DraftSet, DraftView, Error, NewDraft, NewRevision, Result,
};
use domain::{Amount, Date};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";

impl SqliteLedger {
    fn begin(&mut self) -> Result<Transaction<'_>> {
        self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)
    }
}

impl DraftRepository for SqliteLedger {
    fn add_drafts(&mut self, title: &str, created_by: &str, drafts: &[NewDraft]) -> Result<i64> {
        let tx = self.begin()?;
        tx.execute("INSERT INTO change_sets (title, created_by) VALUES (?,?)", [title, created_by]).map_err(storage)?;
        let set = tx.last_insert_rowid();
        for d in drafts {
            if let Some((no, rev)) = d.target {
                check_target(&tx, no, rev)?;
            }
            tx.execute(
                "INSERT INTO drafts (change_set_id, action, entry_no, base_rev, reason) VALUES (?,?,?,?,?)",
                params![set, action_text(d.action), d.target.map(|t| t.0), d.target.map(|t| t.1), d.reason],
            )
            .map_err(storage)?;
            if let Some(body) = &d.body {
                write_body(&tx, tx.last_insert_rowid(), body)?;
            }
        }
        tx.commit().map_err(storage)?;
        Ok(set)
    }

    fn pending(&self) -> Result<Vec<DraftSet>> {
        // 途中でほかから変更されても、1つの時点の内容を返す
        let tx = self.db.unchecked_transaction().map_err(storage)?;
        let mut sets = tx
            .prepare_cached(
                "SELECT id, title, created_by, created_at FROM change_sets
                  WHERE id IN (SELECT change_set_id FROM drafts WHERE status='pending') ORDER BY id",
            )
            .and_then(|mut st| {
                st.query_map([], |r| {
                    let (id, title, created_by, created_at) = (r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?);
                    Ok(DraftSet { id, title, created_by, created_at, drafts: vec![] })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()
            })
            .map_err(storage)?;
        for set in &mut sets {
            let ids = tx
                .prepare_cached("SELECT id FROM drafts WHERE change_set_id=? AND status='pending' ORDER BY id")
                .and_then(|mut st| st.query_map([set.id], |r| r.get(0))?.collect::<rusqlite::Result<Vec<i64>>>())
                .map_err(storage)?;
            for id in ids {
                set.drafts.extend(read_draft(&tx, id)?);
            }
        }
        Ok(sets)
    }

    fn edit_draft(&mut self, seen: &DraftView, body: &DraftBody) -> Result<()> {
        let tx = self.begin()?;
        check_seen(&tx, seen)?;
        if seen.after.is_none() {
            return Err(Error::Storage("削除の案は直せません".into()));
        }
        tx.execute("DELETE FROM draft_lines WHERE draft_id=?", [seen.id]).map_err(storage)?;
        write_body(&tx, seen.id, body)?;
        tx.commit().map_err(storage)
    }

    fn approve(&mut self, items: &[(&DraftView, NewRevision)]) -> Result<Vec<i64>> {
        let tx = self.begin()?;
        let mut numbers = vec![];
        for (seen, revision) in items {
            check_seen(&tx, seen)?;
            numbers.push(write_revision(&tx, revision, Some(seen.id))?);
            decide(&tx, seen.id, "approved")?;
        }
        tx.commit().map_err(storage)?;
        Ok(numbers)
    }

    fn reject(&mut self, ids: &[i64]) -> Result<()> {
        let tx = self.begin()?;
        for id in ids {
            decide(&tx, *id, "rejected")?;
        }
        tx.commit().map_err(storage)
    }
}

/// 案の元になる仕訳が今もあり、見ていた版が最新か
fn check_target(db: &Connection, no: i64, rev: i64) -> Result<()> {
    let latest: Option<i64> = db
        .query_row("SELECT rev FROM current_entries WHERE entry_no=? AND kind='normal'", [no], |r| r.get(0))
        .optional()
        .map_err(storage)?;
    match latest {
        None => Err(Error::NotFound),
        Some(l) if l != rev => Err(Error::Conflict),
        Some(_) => Ok(()),
    }
}

/// 画面に出ていた内容のままか
fn check_seen(db: &Connection, seen: &DraftView) -> Result<()> {
    if read_draft(db, seen.id)?.as_ref() == Some(seen) { Ok(()) } else { Err(Error::Conflict) }
}

fn decide(db: &Connection, id: i64, status: &str) -> Result<()> {
    let sql = format!("UPDATE drafts SET status=?, decided_at={NOW} WHERE id=? AND status='pending'");
    let changed = db.execute(&sql, params![status, id]).map_err(storage)?;
    if changed == 1 { Ok(()) } else { Err(Error::Conflict) }
}

fn write_body(db: &Connection, id: i64, body: &DraftBody) -> Result<()> {
    db.execute(
        "UPDATE drafts SET date=?, summary=?, partner=? WHERE id=?",
        params![body.date.map(|d| d.to_string()), body.summary, body.partner, id],
    )
    .map_err(storage)?;
    for (i, l) in body.lines.iter().enumerate() {
        let known = db
            .query_row("SELECT 1 FROM accounts WHERE id=? AND is_active=1", [l.account_id], |_| Ok(()))
            .optional()
            .map_err(storage)?;
        if known.is_none() {
            return Err(Error::UnknownAccount);
        }
        db.execute(
            "INSERT INTO draft_lines (draft_id, line_no, side, account_id, amount) VALUES (?,?,?,?,?)",
            params![id, i as i64 + 1, side_text(l.side), l.account_id, l.amount.map(Amount::yen)],
        )
        .map_err(storage)?;
    }
    Ok(())
}

/// 承認待ちでなければ `None`
fn read_draft(db: &Connection, id: i64) -> Result<Option<DraftView>> {
    read(db, id).optional().map_err(storage)
}

fn read(db: &Connection, id: i64) -> rusqlite::Result<DraftView> {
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
    let before = match target {
        Some((no, rev)) => {
            let sql = format!("SELECT {COLUMNS} FROM entry_revisions WHERE entry_no=? AND rev=?");
            views(db, &sql, [no, rev])?.pop()
        }
        None => None,
    };
    let after = if action == Action::Delete {
        None
    } else {
        let lines = db
            .prepare_cached("SELECT side, account_id, amount FROM draft_lines WHERE draft_id=? ORDER BY line_no")?
            .query_map([id], |r| {
                let amount = r.get::<_, Option<i64>>(2)?.map(Amount::new).transpose().map_err(broken)?;
                Ok(DraftLine { side: read_side(r, 0)?, account_id: r.get(1)?, amount })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Some(DraftBody { date, summary, partner, lines })
    };
    Ok(DraftView { id, action, before, after, reason, outdated: latest != target.map(|t| t.1) })
}

fn read_date(r: &Row, i: usize) -> rusqlite::Result<Option<Date>> {
    r.get::<_, Option<String>>(i)?.map(|s| s.parse().map_err(broken)).transpose()
}

fn broken(e: domain::DomainError) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Null, Box::new(e))
}
