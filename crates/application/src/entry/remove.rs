use crate::{EntryNo, EntryRepository, Result, Rev};
use domain::{Reason, Revision};

pub fn remove(entries: &mut dyn EntryRepository, no: EntryNo, base_rev: Rev, reason: &str) -> Result<()> {
    entries.append(Revision::delete(no, base_rev, Reason::read(reason)?)).map(|_| ())
}
