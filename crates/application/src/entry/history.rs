use crate::{EntryNo, EntryView, Result};

pub trait HistoryQueryService {
    /// 1つの仕訳のすべての版を、古い版から順に返す
    fn history(&self, no: EntryNo) -> Result<Vec<EntryView>>;
}

pub fn history(query: &dyn HistoryQueryService, no: EntryNo) -> Result<Vec<EntryView>> {
    query.history(no)
}
