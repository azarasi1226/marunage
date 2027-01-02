use super::{YEAR, read_draft};
use crate::sqlite::{
    NOW, SqliteLedger,
    closing::check_open,
    entry::{action_text, side_text, write_revision},
    read_id, storage,
};
use domain::{
    AccountId, Amount, Draft, DraftBody, DraftRepository, EntryNo, Error, NewDraftSet, Partner, Recorded, Result, Rev,
    Revision, Summary, Title,
};
use rusqlite::{Connection, OptionalExtension, params};

impl DraftRepository for SqliteLedger {
    fn add_drafts(&mut self, created_by: &str, new: &NewDraftSet) -> Result<i64> {
        let tx = self.begin()?;
        tx.execute(
            "INSERT INTO change_sets (title, created_by, year) VALUES (?,?,?)",
            params![new.title(), created_by, new.year()],
        )
        .map_err(storage)?;
        let set = tx.last_insert_rowid();
        for d in new.drafts() {
            let target = d.target();
            if let Some((no, rev)) = target {
                check_target(&tx, no, rev)?;
            }
            tx.execute(
                "INSERT INTO drafts (change_set_id, action, entry_no, base_rev, reason, source_item_id) VALUES (?,?,?,?,?,?)",
                params![set, action_text(d.action()), target.map(|t| t.0.get()), target.map(|t| t.1.get()), d.reason(), d.item()],
            )
            .map_err(storage)?;
            if let Some(body) = d.body() {
                write_body(&tx, tx.last_insert_rowid(), body)?;
            }
        }
        let years: Vec<u16> = tx
            .prepare_cached(&format!(
                "SELECT {YEAR} FROM drafts d JOIN change_sets s ON s.id = d.change_set_id WHERE s.id=?1
                  UNION SELECT CAST(substr(c.date, 1, 4) AS INTEGER) FROM drafts d
                          JOIN current_entries c ON c.entry_no = d.entry_no WHERE d.change_set_id=?1"
            ))
            .and_then(|mut st| st.query_map([set], |r| r.get(0))?.collect())
            .map_err(storage)?;
        years.into_iter().try_for_each(|year| check_open(&tx, year))?;
        // 明細から作ったなら、そのファイルを仕分け済みにする
        let sql = format!(
            "UPDATE sources SET sorted_at={NOW} WHERE id IN
               (SELECT source_id FROM source_items WHERE id IN (SELECT source_item_id FROM drafts WHERE change_set_id=?))"
        );
        tx.execute(&sql, [set]).map_err(storage)?;
        tx.commit().map_err(storage)?;
        Ok(set)
    }

    fn rename_drafts(&mut self, set: i64, title: &Title) -> Result<()> {
        let changed = self
            .db
            .execute("UPDATE change_sets SET title=? WHERE id=?", params![title.as_str(), set])
            .map_err(storage)?;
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
            for no in &seen.twins {
                tx.execute("INSERT INTO distinct_drafts (draft_id, entry_no) VALUES (?,?)", [seen.id, no.get()])
                    .map_err(storage)?;
            }
        }
        tx.commit().map_err(storage)
    }

    fn keep_copies(&mut self, seen: &Draft) -> Result<()> {
        let tx = self.begin()?;
        check_seen(&tx, seen)?;
        for id in seen.copies.iter().chain([&seen.id]) {
            tx.execute("UPDATE drafts SET apart=1 WHERE id=?", [id]).map_err(storage)?;
        }
        tx.commit().map_err(storage)
    }

    fn approve(&mut self, items: &[(&Draft, Revision)]) -> Result<Vec<Recorded>> {
        let tx = self.begin()?;
        let mut done = vec![];
        for (seen, revision) in items {
            check_seen(&tx, seen)?;
            done.push(write_revision(&tx, revision, Some(seen.id))?);
            decide(&tx, seen.id, "approved")?;
        }
        tx.commit().map_err(storage)?;
        Ok(done)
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
            // 同じ明細からの追加は、1件しか残せない
            let sql = "UPDATE drafts SET status='pending', decided_at=NULL
                        WHERE id=?1 AND status='rejected' AND NOT EXISTS (
                          SELECT 1 FROM drafts o WHERE o.source_item_id = drafts.source_item_id
                             AND o.action = 'create' AND drafts.action = 'create' AND o.status <> 'rejected')";
            if tx.execute(sql, [id]).map_err(storage)? != 1 {
                return Err(Error::Conflict);
            }
            let sql = format!("SELECT {YEAR} FROM drafts d JOIN change_sets s ON s.id = d.change_set_id WHERE d.id=?");
            check_open(&tx, tx.query_row(&sql, [id], |r| r.get(0)).map_err(storage)?)?;
            if let Some((no, rev)) = read_draft(&tx, *id)?.and_then(|d| d.target) {
                check_target(&tx, no, rev)?;
            }
        }
        tx.commit().map_err(storage)
    }
}

/// 案の元になる仕訳が今もあり、見ていた版が最新か
fn check_target(db: &Connection, no: EntryNo, rev: Rev) -> Result<()> {
    let latest: Option<Rev> = db
        .query_row("SELECT rev FROM current_entries WHERE entry_no=? AND kind='normal'", [no.get()], |r| {
            read_id(r, 0, Rev::new)
        })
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
        params![
            body.date.map(|d| d.to_string()),
            body.summary.as_ref().map(Summary::as_str),
            body.partner.as_ref().map(Partner::as_str),
            id
        ],
    )
    .map_err(storage)?;
    for (i, l) in body.lines.iter().enumerate() {
        let account = l.account_id.map(AccountId::get);
        if let Some(id) = account {
            db.query_row("SELECT 1 FROM accounts WHERE id=?", [id], |_| Ok(()))
                .optional()
                .map_err(storage)?
                .ok_or(Error::UnknownAccount)?;
        }
        db.execute(
            "INSERT INTO draft_lines (draft_id, line_no, side, account_id, amount) VALUES (?,?,?,?,?)",
            params![id, i as i64 + 1, side_text(l.side), account, l.amount.map(Amount::yen)],
        )
        .map_err(storage)?;
    }
    Ok(())
}
