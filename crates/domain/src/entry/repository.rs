use super::{Entry, Revision};
use crate::Result;

pub trait EntryRepository {
    fn find_entry(&self, no: i64) -> Result<Option<Entry>>;
    /// 見ていた版が最新でなければ [`crate::Error::Conflict`]
    fn append(&mut self, revision: Revision) -> Result<i64>;
}
