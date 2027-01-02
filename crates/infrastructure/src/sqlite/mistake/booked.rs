use crate::sqlite::{SqliteLedger, broken, days, entry::read_side, read_id, read_text, storage};
use application::BookedQueryService;
use domain::{AccountId, Booked, EntryNo, Happened, Result, Rev, Side};
use rusqlite::Connection;
use std::collections::HashMap;

/// 承認する前に、別の支払いだと決めた仕訳。承認してできた仕訳の番号で引く
fn apart(db: &Connection) -> rusqlite::Result<HashMap<EntryNo, Vec<EntryNo>>> {
    let mut all = HashMap::<_, Vec<_>>::new();
    let sql = "SELECT r.entry_no, t.entry_no FROM distinct_drafts t JOIN entry_revisions r ON r.draft_id = t.draft_id";
    let mut st = db.prepare_cached(sql)?;
    let mut rows = st.query([])?;
    while let Some(r) = rows.next()? {
        all.entry(read_id(r, 0, EntryNo::new)?).or_default().push(read_id(r, 1, EntryNo::new)?);
    }
    Ok(all)
}

impl BookedQueryService for SqliteLedger {
    fn booked(&self, from: u16, to: u16) -> Result<Vec<Booked>> {
        let read = || {
            let mut st = self.db.prepare_cached(
                "SELECT l.entry_no, l.rev, d.change_set_id, l.date, l.summary, l.partner,
                        l.side, l.account_id, l.amount
                   FROM current_lines l
                   JOIN entry_revisions r ON r.entry_no = l.entry_no AND r.rev = 1
                   LEFT JOIN drafts d ON d.id = r.draft_id
                  WHERE l.kind='normal' AND l.date BETWEEN ? AND ? ORDER BY l.date, l.entry_no, l.line_no",
            )?;
            let mut apart = apart(&self.db)?;
            let mut rows = st.query(days(from, to))?;
            let mut all: Vec<Booked> = vec![];
            while let Some(r) = rows.next()? {
                let no = read_id(r, 0, EntryNo::new)?;
                if all.last().is_none_or(|b| b.no != no) {
                    let item = Happened {
                        date: r.get::<_, String>(3)?.parse().map_err(broken)?,
                        summary: r.get(4)?,
                        partner: read_text(r, 5)?,
                        debits: vec![],
                        credits: vec![],
                        amount: 0,
                    };
                    all.push(Booked {
                        no,
                        rev: read_id(r, 1, Rev::new)?,
                        item,
                        set: r.get(2)?,
                        apart: apart.remove(&no).unwrap_or_default(),
                    });
                }
                let Some(Booked { item, .. }) = all.last_mut() else { continue };
                if read_side(r, 6)? == Side::Debit {
                    item.debits.push(read_id(r, 7, AccountId::new)?);
                    item.amount += r.get::<_, i64>(8)?;
                } else {
                    item.credits.push(read_id(r, 7, AccountId::new)?);
                }
            }
            Ok(all)
        };
        read().map_err(storage)
    }
}
