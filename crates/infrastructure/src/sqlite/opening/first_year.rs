use crate::sqlite::{SqliteLedger, storage};
use application::{FirstYearQueryService, Result};

impl FirstYearQueryService for SqliteLedger {
    fn first_year(&self) -> Result<Option<u16>> {
        let sql = "SELECT CAST(substr(MIN(date), 1, 4) AS INTEGER) FROM current_entries WHERE kind='normal'";
        self.db.query_row(sql, [], |r| r.get(0)).map_err(storage)
    }
}
