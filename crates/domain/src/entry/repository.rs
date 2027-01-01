use super::{Entry, Recorded, Revision};
use crate::{EntryNo, Result};

pub trait EntryRepository {
    fn find_entry(&self, no: EntryNo) -> Result<Option<Entry>>;
    /// 見ていた版が最新でなければ [`crate::Error::Conflict`]。その仕訳への、承認待ちの下書きは却下する
    fn append(&mut self, revision: Revision) -> Result<Recorded>;
}
