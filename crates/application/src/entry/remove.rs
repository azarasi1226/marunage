use crate::{EntryRepository, Result};
use domain::Revision;

pub fn remove(entries: &mut dyn EntryRepository, no: i64, base_rev: i64, reason: &str) -> Result<()> {
    entries.append(Revision::delete(no, base_rev, reason)).map(|_| ())
}
