use crate::{Assistant, EntryView, Ledger, Result};

pub trait HistoryQueryService {
    /// 1つの仕訳のすべての版を、古い版から順に返す
    fn history(&self, no: i64) -> Result<Vec<EntryView>>;
}

impl Ledger {
    pub fn history(&self, no: i64) -> Result<Vec<EntryView>> {
        self.store.history(no)
    }
}

impl Assistant {
    pub fn history(&self, no: i64) -> Result<Vec<EntryView>> {
        self.store.history(no)
    }
}
