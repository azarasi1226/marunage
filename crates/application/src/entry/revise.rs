use super::EntryInput;
use crate::{EntryRepository, Result};
use domain::{Reason, Revision};

pub fn revise(
    entries: &mut dyn EntryRepository,
    no: i64,
    base_rev: i64,
    year: u16,
    input: &EntryInput,
    reason: &str,
) -> Result<()> {
    entries.append(Revision::update(no, base_rev, input.read(year)?, Reason::read(reason)?)).map(|_| ())
}
