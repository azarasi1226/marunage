use super::{COLUMNS, views};
use crate::sqlite::{SqliteLedger, storage};
use application::{EntriesQueryService, EntryView};
use domain::{AccountRepository, Result};
use std::collections::HashMap;

impl EntriesQueryService for SqliteLedger {
    fn entries(&self, year: u16) -> Result<Vec<EntryView>> {
        let sql = format!(
            "SELECT {COLUMNS} FROM current_entries WHERE kind='normal' AND date BETWEEN ? AND ? ORDER BY date, entry_no"
        );
        let mut entries = views(&self.db, &sql, [format!("{year}-01-01"), format!("{year}-12-31")]).map_err(storage)?;
        // 版には登録したときの名前が残っている。一覧では今の名前にそろえる
        let names: HashMap<i64, String> = self.accounts()?.into_iter().map(|a| (a.id, a.name.to_string())).collect();
        for l in entries.iter_mut().flat_map(|e| &mut e.lines) {
            if let Some(name) = names.get(&l.account_id) {
                l.account_name.clone_from(name);
            }
        }
        Ok(entries)
    }
}
