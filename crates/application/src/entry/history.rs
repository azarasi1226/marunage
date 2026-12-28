use crate::{EntryView, Result};

pub trait HistoryQueryService {
    /// 1つの仕訳のすべての版を、古い版から順に返す
    fn history(&self, no: i64) -> Result<Vec<EntryView>>;
}

pub fn history(query: &dyn HistoryQueryService, no: i64) -> Result<Vec<EntryView>> {
    query.history(no)
}
