use crate::sqlite::{SqliteLedger, broken, entry::read_side, storage};
use application::HappenedQueryService;
use domain::{Happened, Result, Side};

impl HappenedQueryService for SqliteLedger {
    fn happened(&self, from: u16, to: u16) -> Result<Vec<Happened>> {
        let read = || {
            let mut st = self.db.prepare_cached(
                "SELECT entry_no, date, summary, partner, side, account_id, amount FROM current_lines
                  WHERE kind='normal' AND date BETWEEN ? AND ? ORDER BY date, entry_no, line_no",
            )?;
            let mut rows = st.query([format!("{from:04}-01-01"), format!("{to:04}-12-31")])?;
            let mut all: Vec<Happened> = vec![];
            let mut last = 0;
            while let Some(r) = rows.next()? {
                let no: i64 = r.get(0)?;
                if no != last {
                    all.push(Happened {
                        date: r.get::<_, String>(1)?.parse().map_err(broken)?,
                        summary: r.get(2)?,
                        partner: r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                        debits: vec![],
                        credits: vec![],
                        amount: 0,
                    });
                    last = no;
                }
                let Some(item) = all.last_mut() else { continue };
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
