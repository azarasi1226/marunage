use crate::{Result, SourceRepository};

/// まだ仕分けていない明細を、一覧から外す
pub fn remove_source(sources: &mut dyn SourceRepository, id: i64) -> Result<()> {
    sources.delete_source(id)
}
