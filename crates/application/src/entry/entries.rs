use crate::{Assistant, EntryView, Ledger, Result};

pub trait EntriesQueryService {
    /// 日付の古い順に返す。使い始めの残高は含めない。科目の名前は、今の名前で返す
    fn entries(&self, year: u16) -> Result<Vec<EntryView>>;
}

impl Ledger {
    pub fn entries(&self, year: u16) -> Result<Vec<EntryView>> {
        self.store.entries(year)
    }
}

impl Assistant {
    pub fn entries(&self, year: u16) -> Result<Vec<EntryView>> {
        self.store.entries(year)
    }
}
