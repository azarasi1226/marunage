use super::{action_text, read_action, read_side, side_text};
use crate::sqlite::{NOW, SqliteLedger, added_id, broken, closing::closed_through, read_id, read_id_or_none, storage};
use domain::{
    AccountId, Action, Amount, Date, Entry, EntryBody, EntryNo, EntryRepository, Error, Line, Partner, Reason,
    Recorded, Result, Rev, Revision, Summary,
};
use rusqlite::{Connection, OptionalExtension, params};

impl EntryRepository for SqliteLedger {
    fn append(&mut self, new: Revision) -> Result<Recorded> {
        let tx = self.begin()?;
        let done = write_revision(&tx, &new, None)?;
        tx.commit().map_err(storage)?;
        Ok(done)
    }

    fn find_entry(&self, no: EntryNo) -> Result<Option<Entry>> {
        find(&self.db, no)
    }
}

/// 最新の版と、その内容。消してあれば、消す前の内容を返す
pub(in crate::sqlite) fn find(db: &Connection, no: EntryNo) -> Result<Option<Entry>> {
    let read = || {
        let latest = db
            .prepare_cached("SELECT rev, action FROM entry_revisions WHERE entry_no=? ORDER BY rev DESC LIMIT 1")?
            .query_row([no.get()], |r| Ok((read_id(r, 0, Rev::new)?, read_action(r, 1)? == Action::Delete)))
            .optional()?;
        let Some((rev, deleted)) = latest else { return Ok(None) };
        let (filled, date, summary, partner): (i64, String, String, Option<String>) = db
            .prepare_cached(
                "SELECT rev, date, summary, partner FROM entry_revisions
                  WHERE entry_no=? AND date IS NOT NULL ORDER BY rev DESC LIMIT 1",
            )?
            .query_row([no.get()], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        let lines = db
            .prepare_cached(
                "SELECT side, account_id, amount FROM entry_lines WHERE entry_no=? AND rev=? ORDER BY line_no",
            )?
            .query_map([no.get(), filled], |r| {
                let amount = Amount::new(r.get(2)?).map_err(broken)?;
                Ok(Line::new(read_side(r, 0)?, read_id(r, 1, AccountId::new)?, amount))
            })?
            .collect::<rusqlite::Result<_>>()?;
        let date = date.parse().map_err(broken)?;
        let summary = Summary::cut(&summary).ok_or_else(|| broken(Error::EmptySummary))?;
        let body = EntryBody::new(date, summary, partner.as_deref().and_then(Partner::cut), lines).map_err(broken)?;
        Ok(Some(Entry { no, rev, deleted, body }))
    };
    read().map_err(storage)
}

/// 版を1つ足す。下書きから作るときは、その番号も残す。その仕訳への、ほかの承認待ちの下書きは却下する
pub(in crate::sqlite) fn write_revision(tx: &Connection, new: &Revision, draft: Option<i64>) -> Result<Recorded> {
    let kind = if new.opening { "opening" } else { "normal" };
    let (no, rev) = match new.target {
        None => {
            tx.execute("INSERT INTO entries (kind) VALUES (?)", [kind]).map_err(storage)?;
            (added_id(tx, EntryNo::new)?, Rev::FIRST)
        }
        Some((no, base)) => {
            let latest: Option<Rev> = tx
                .query_row(
                    "SELECT MAX(rev) FROM entry_revisions JOIN entries ON no=entry_no WHERE entry_no=? AND kind=?",
                    params![no.get(), kind],
                    |r| read_id_or_none(r, 0, Rev::new),
                )
                .map_err(storage)?;
            match latest {
                None => return Err(Error::NotFound),
                Some(l) if l != base => return Err(Error::Conflict),
                Some(l) => (no, l.next()),
            }
        }
    };
    let old: Option<Date> = tx
        .query_row(
            "SELECT date FROM entry_revisions WHERE entry_no=? AND date IS NOT NULL ORDER BY rev DESC LIMIT 1",
            [no.get()],
            |r| r.get::<_, String>(0)?.parse().map_err(broken),
        )
        .optional()
        .map_err(storage)?;
    new.check_open(old, closed_through(tx)?)?;
    for (i, l) in new.body.iter().flat_map(|b| b.lines()).enumerate() {
        let name: String = tx
            .query_row("SELECT name FROM accounts WHERE id=?", [l.account_id().get()], |r| r.get(0))
            .optional()
            .map_err(storage)?
            .ok_or(Error::UnknownAccount)?;
        tx.execute(
            "INSERT INTO entry_lines (entry_no, rev, line_no, side, account_id, account_name, amount) VALUES (?,?,?,?,?,?,?)",
            params![no.get(), rev.get(), i as i64 + 1, side_text(l.side()), l.account_id().get(), name, l.amount().yen()],
        )
        .map_err(storage)?;
    }
    let body = new.body.as_ref();
    tx.execute(
        "INSERT INTO entry_revisions (entry_no, rev, action, date, summary, partner, reason, draft_id, origin, recorded_by)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8, COALESCE(
           (SELECT 'ai' FROM drafts WHERE id=?8), 'human'), '本人')",
        params![
            no.get(),
            rev.get(),
            action_text(new.action),
            body.map(|b| b.date().to_string()),
            body.map(|b| b.summary()),
            body.and_then(|b| b.partner()),
            new.reason.as_ref().map(Reason::as_str),
            draft
        ],
    )
    .map_err(storage)?;
    let sql = format!(
        "UPDATE drafts SET status='rejected', decided_at={NOW} WHERE entry_no=? AND status='pending' AND id IS NOT ?"
    );
    let rejected = tx.execute(&sql, params![no.get(), draft]).map_err(storage)?;
    Ok(Recorded { no, rejected })
}
