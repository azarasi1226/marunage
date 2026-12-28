use crate::{DraftSet, Result};

pub trait PendingQueryService {
    /// 承認待ちのものだけを、古い案から順に返す
    fn pending(&self) -> Result<Vec<DraftSet>>;
}

pub fn pending(query: &dyn PendingQueryService) -> Result<Vec<DraftSet>> {
    query.pending()
}
