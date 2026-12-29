use super::read_draft;
use crate::sqlite::{
    SqliteLedger,
    entry::{action_text, side_text, write_revision},
    storage,
};
use domain::{Amount, Draft, DraftBody, DraftRepository, Error, NewDraftSet, Result, Revision};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";

impl SqliteLedger {
    fn begin(&mut self) -> Result<Transaction<'_>> {
        self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)
    }
}

impl DraftRepository for SqliteLedger {
    fn add_drafts(&mut self, created_by: &str, new: &NewDraftSet) -> Result<i64> {
        let tx = self.begin()?;
        tx.execute("INSERT INTO change_sets (title, created_by) VALUES (?,?)", [new.title(), created_by])
            .map_err(storage)?;
        let set = tx.last_insert_rowid();
        for d in new.drafts() {
            if let Some((no, rev)) = d.target() {
                check_target(&tx, no, rev)?;
            }
            tx.execute(
                "INSERT INTO drafts (change_set_id, action, entry_no, base_rev, reason, source_item_id) VALUES (?,?,?,?,?,?)",
                params![set, action_text(d.action()), d.target().map(|t| t.0), d.target().map(|t| t.1), d.reason(), d.item()],
            )
            .map_err(storage)?;
            if let Some(body) = d.body() {
                write_body(&tx, tx.last_insert_rowid(), body)?;
            }
        }
        // 明細から作ったなら、そのファイルを仕分け済みにする
        let sql = format!(
            "UPDATE sources SET sorted_at={NOW} WHERE id IN
               (SELECT source_id FROM source_items WHERE id IN (SELECT source_item_id FROM drafts WHERE change_set_id=?))"
        );
        tx.execute(&sql, [set]).map_err(storage)?;
        tx.commit().map_err(storage)?;
        Ok(set)
    }

    fn rename_drafts(&mut self, set: i64, title: &str) -> Result<()> {
        let changed =
            self.db.execute("UPDATE change_sets SET title=? WHERE id=?", params![title, set]).map_err(storage)?;
        if changed == 1 { Ok(()) } else { Err(Error::Conflict) }
    }

    fn edit_drafts(&mut self, items: &[(&Draft, DraftBody)]) -> Result<()> {
        let tx = self.begin()?;
        for (seen, body) in items {
            check_seen(&tx, seen)?;
            tx.execute("DELETE FROM draft_lines WHERE draft_id=?", [seen.id]).map_err(storage)?;
            write_body(&tx, seen.id, body)?;
        }
        tx.commit().map_err(storage)
    }

    fn settle(&mut self, items: &[&Draft]) -> Result<()> {
        let tx = self.begin()?;
        for seen in items {
            check_seen(&tx, seen)?;
            tx.execute("UPDATE drafts SET settled=1 WHERE id=?", [seen.id]).map_err(storage)?;
        }
        tx.commit().map_err(storage)
    }

    fn approve(&mut self, items: &[(&Draft, Revision)]) -> Result<Vec<i64>> {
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

    fn undo_reject(&mut self, ids: &[i64]) -> Result<()> {
        let tx = self.begin()?;
        for id in ids {
            // もとの明細が、仕分け待ちに戻っているか、別の下書きになっていれば戻さない
            let sql = "
                UPDATE drafts AS d SET status='pending', decided_at=NULL
                 WHERE id=? AND status='rejected'
                   AND NOT EXISTS (SELECT 1 FROM source_items i JOIN sources s ON s.id = i.source_id
                                    WHERE i.id = d.source_item_id AND s.sorted_at IS NULL)
                   AND NOT EXISTS (SELECT 1 FROM drafts o
                                    WHERE o.source_item_id = d.source_item_id AND o.status <> 'rejected')";
            if tx.execute(sql, [id]).map_err(storage)? != 1 {
                return Err(Error::Conflict);
            }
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
fn check_seen(db: &Connection, seen: &Draft) -> Result<()> {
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
        let account = Some(l.account_id).filter(|id| *id != 0);
        let known = db
            .query_row("SELECT 1 FROM accounts WHERE id=? AND is_active=1", [l.account_id], |_| Ok(()))
            .optional()
            .map_err(storage)?;
        if account.is_some() && known.is_none() {
            return Err(Error::UnknownAccount);
        }
        db.execute(
            "INSERT INTO draft_lines (draft_id, line_no, side, account_id, amount) VALUES (?,?,?,?,?)",
            params![id, i as i64 + 1, side_text(l.side), account, l.amount.map(Amount::yen)],
        )
        .map_err(storage)?;
    }
    Ok(())
}
