use crate::sqlite::{SqliteLedger, read_id, storage};
use domain::{Distinct, DistinctRepository, EntryNo, Result};
use rusqlite::TransactionBehavior;

impl DistinctRepository for SqliteLedger {
    fn distinct(&self) -> Result<Distinct> {
        let read = || -> rusqlite::Result<_> {
            let mut names = self.db.prepare_cached("SELECT name, other FROM distinct_names")?;
            let mut entries = self.db.prepare_cached("SELECT entry_no, other_no FROM distinct_entries")?;
            Ok(Distinct {
                names: names.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?,
                entries: entries
                    .query_map([], |r| Ok((read_id(r, 0, EntryNo::new)?, read_id(r, 1, EntryNo::new)?)))?
                    .collect::<rusqlite::Result<_>>()?,
            })
        };
        read().map_err(storage)
    }

    fn set_distinct(&mut self, distinct: &Distinct) -> Result<()> {
        let mut write = || {
            let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute_batch("DELETE FROM distinct_names; DELETE FROM distinct_entries;")?;
            for (a, b) in &distinct.names {
                tx.execute("INSERT INTO distinct_names VALUES (?,?)", [a, b])?;
            }
            for (a, b) in &distinct.entries {
                tx.execute("INSERT INTO distinct_entries VALUES (?,?)", [a.get(), b.get()])?;
            }
            tx.commit()
        };
        write().map_err(storage)
    }
}
