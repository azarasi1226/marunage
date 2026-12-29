use super::{Entry, Revision};
use crate::{EntryNo, Result};

pub trait EntryRepository {
    fn find_entry(&self, no: EntryNo) -> Result<Option<Entry>>;
    /// 見ていた版が最新でなければ [`crate::Error::Conflict`]
    fn append(&mut self, revision: Revision) -> Result<EntryNo>;
}
