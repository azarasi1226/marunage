use super::EntryInput;
use crate::{EntryNo, EntryRepository, Result, Rev};
use domain::{Reason, Revision};

/// 却下した、その仕訳への下書きの数を返す
pub fn revise(
    entries: &mut dyn EntryRepository,
    no: EntryNo,
    base_rev: Rev,
    year: u16,
    input: &EntryInput,
    reason: &str,
) -> Result<usize> {
    entries.append(Revision::update(no, base_rev, input.read(year)?, Reason::read(reason)?)).map(|r| r.rejected)
}
