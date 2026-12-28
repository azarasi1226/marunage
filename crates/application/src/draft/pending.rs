use crate::{Assistant, DraftSet, Ledger, Result};

pub trait PendingQueryService {
    /// 承認待ちのものだけを、古い案から順に返す
    fn pending(&self) -> Result<Vec<DraftSet>>;
}

impl Ledger {
    pub fn pending(&self) -> Result<Vec<DraftSet>> {
        self.store.pending()
    }
}

impl Assistant {
    pub fn pending(&self) -> Result<Vec<DraftSet>> {
        self.store.pending()
    }
}
