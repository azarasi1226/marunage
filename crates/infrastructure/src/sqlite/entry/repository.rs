use super::{action_text, read_action, read_side, side_text};
use crate::sqlite::{SqliteLedger, broken, closing::check_open, storage};
use domain::{Action, Amount, Entry, EntryBody, EntryRepository, Error, Line, Result, Revision};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

impl EntryRepository for SqliteLedger {
    fn append(&mut self, new: Revision) -> Result<i64> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        let no = write_revision(&tx, &new, None)?;
        tx.commit().map_err(storage)?;
        Ok(no)
    }

    fn find_entry(&self, no: i64) -> Result<Option<Entry>> {
        find(&self.db, no)
    }
}

/// 最新の版と、その内容。消してあれば、消す前の内容を返す
pub(in crate::sqlite) fn find(db: &Connection, no: i64) -> Result<Option<Entry>> {
    let read = || {
        let latest = db
            .prepare_cached("SELECT rev, action FROM entry_revisions WHERE entry_no=? ORDER BY rev DESC LIMIT 1")?
            .query_row([no], |r| Ok((r.get(0)?, read_action(r, 1)? == Action::Delete)))
            .optional()?;
        let Some((rev, deleted)) = latest else { return Ok(None) };
        let (filled, date, summary, partner): (i64, String, String, Option<String>) = db
            .prepare_cached(
                "SELECT rev, date, summary, partner FROM entry_revisions
                  WHERE entry_no=? AND date IS NOT NULL ORDER BY rev DESC LIMIT 1",
            )?
            .query_row([no], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        let lines = db
            .prepare_cached(
                "SELECT side, account_id, amount FROM entry_lines WHERE entry_no=? AND rev=? ORDER BY line_no",
            )?
            .query_map([no, filled], |r| {
                let amount = Amount::new(r.get(2)?).map_err(broken)?;
                Line::new(read_side(r, 0)?, r.get(1)?, amount).map_err(broken)
            })?
            .collect::<rusqlite::Result<_>>()?;
        let date = date.parse().map_err(broken)?;
        let body = EntryBody::new(date, &summary, partner.as_deref().unwrap_or(""), lines).map_err(broken)?;
        Ok(Some(Entry { no, rev, deleted, body }))
    };
    read().map_err(storage)
}

/// 版を1つ足す。下書きから作るときは、その番号も残す
pub(in crate::sqlite) fn write_revision(tx: &Connection, new: &Revision, draft: Option<i64>) -> Result<i64> {
    let kind = if new.opening { "opening" } else { "normal" };
    let (no, rev) = match new.target {
        None => {
            tx.execute("INSERT INTO entries (kind) VALUES (?)", [kind]).map_err(storage)?;
            (tx.last_insert_rowid(), 1)
        }
        Some((no, base)) => {
            let latest: Option<i64> = tx
                .query_row(
                    "SELECT MAX(rev) FROM entry_revisions JOIN entries ON no=entry_no WHERE entry_no=? AND kind=?",
                    params![no, kind],
                    |r| r.get(0),
                )
                .map_err(storage)?;
            match latest {
                None => return Err(Error::NotFound),
                Some(l) if l != base => return Err(Error::Conflict),
                Some(l) => (no, l + 1),
            }
        }
    };
    // 締めた年には足せず、締めた年から動かすことも、消すこともできない
    let old: Option<u16> = tx
        .query_row(
            "SELECT CAST(substr(date, 1, 4) AS INTEGER) FROM entry_revisions
              WHERE entry_no=? AND date IS NOT NULL ORDER BY rev DESC LIMIT 1",
            [no],
            |r| r.get(0),
        )
        .optional()
        .map_err(storage)?;
    for year in new.body.as_ref().map(|b| b.date().year()).into_iter().chain(old) {
        check_open(tx, year)?;
    }
    for (i, l) in new.body.iter().flat_map(|b| b.lines()).enumerate() {
        let name: String = tx
            .query_row("SELECT name FROM accounts WHERE id=?", [l.account_id()], |r| r.get(0))
            .optional()
            .map_err(storage)?
            .ok_or(Error::UnknownAccount)?;
        tx.execute(
            "INSERT INTO entry_lines (entry_no, rev, line_no, side, account_id, account_name, amount) VALUES (?,?,?,?,?,?,?)",
            params![no, rev, i as i64 + 1, side_text(l.side()), l.account_id(), name, l.amount().yen()],
        )
        .map_err(storage)?;
    }
    let body = new.body.as_ref();
    tx.execute(
        "INSERT INTO entry_revisions (entry_no, rev, action, date, summary, partner, reason, draft_id, origin, recorded_by)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8, COALESCE(
           (SELECT iif(recurring_rule_id IS NULL, 'ai', 'rule') FROM drafts WHERE id=?8), 'human'), '本人')",
        params![
            no,
            rev,
            action_text(new.action),
            body.map(|b| b.date().to_string()),
            body.map(|b| b.summary()),
            body.and_then(|b| b.partner()),
            new.reason,
            draft
        ],
    )
    .map_err(storage)?;
    Ok(no)
}
