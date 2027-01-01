use crate::{EntryNo, EntryRepository, Result, Rev};
use domain::{Reason, Revision};

/// 却下した、その仕訳への下書きの数を返す
pub fn remove(entries: &mut dyn EntryRepository, no: EntryNo, base_rev: Rev, reason: &str) -> Result<usize> {
    entries.append(Revision::delete(no, base_rev, Reason::read(reason)?)).map(|r| r.rejected)
}
