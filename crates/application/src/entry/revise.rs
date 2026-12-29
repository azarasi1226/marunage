use super::EntryInput;
use crate::{EntryNo, EntryRepository, Result, Rev};
use domain::{Reason, Revision};

pub fn revise(
    entries: &mut dyn EntryRepository,
    no: EntryNo,
    base_rev: Rev,
    year: u16,
    input: &EntryInput,
    reason: &str,
) -> Result<()> {
    entries.append(Revision::update(no, base_rev, input.read(year)?, Reason::read(reason)?)).map(|_| ())
}
