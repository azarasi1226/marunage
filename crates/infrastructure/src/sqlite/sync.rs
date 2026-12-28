//! ほかの接続による変更。
use super::{SqliteLedger, storage};
use application::OutsideChangesQueryService;
use domain::Result;

impl OutsideChangesQueryService for SqliteLedger {
    fn outside_changes(&self) -> Result<i64> {
        self.db.pragma_query_value(None, "data_version", |r| r.get(0)).map_err(storage)
    }
}
