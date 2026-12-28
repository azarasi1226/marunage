use crate::sqlite::{SqliteLedger, broken, entry::read_side, storage};
use application::BookedQueryService;
use domain::{Booked, Happened, Result, Side};

impl BookedQueryService for SqliteLedger {
    fn booked(&self, from: u16, to: u16) -> Result<Vec<Booked>> {
        let read = || {
            let mut st = self.db.prepare_cached(
                "SELECT l.entry_no, l.date, l.summary, l.partner, l.side, l.account_id, l.amount,
                        l.rev, d.change_set_id, ifnull(d.settled, 0)
                   FROM current_lines l
                   JOIN entry_revisions r ON r.entry_no = l.entry_no AND r.rev = 1
                   LEFT JOIN drafts d ON d.id = r.draft_id
                  WHERE l.kind='normal' AND l.date BETWEEN ? AND ? ORDER BY l.date, l.entry_no, l.line_no",
            )?;
            let mut rows = st.query([format!("{from:04}-01-01"), format!("{to:04}-12-31")])?;
            let mut all: Vec<Booked> = vec![];
            while let Some(r) = rows.next()? {
                let no: i64 = r.get(0)?;
                if all.last().is_none_or(|b| b.no != no) {
                    let item = Happened {
                        date: r.get::<_, String>(1)?.parse().map_err(broken)?,
                        summary: r.get(2)?,
                        partner: r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                        debits: vec![],
                        credits: vec![],
                        amount: 0,
                    };
                    all.push(Booked { no, rev: r.get(7)?, item, set: r.get(8)?, settled: r.get(9)? });
                }
                let Some(Booked { item, .. }) = all.last_mut() else { continue };
                if read_side(r, 4)? == Side::Debit {
                    item.debits.push(r.get(5)?);
                    item.amount += r.get::<_, i64>(6)?;
                } else {
                    item.credits.push(r.get(5)?);
                }
            }
            Ok(all)
        };
        read().map_err(storage)
    }
}
