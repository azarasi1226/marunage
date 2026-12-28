use crate::{EntryRepository, Error, Result, Typo};
use domain::Revision;

/// そろえた摘要を、元の書き方に戻す
pub fn undo_align(entries: &mut dyn EntryRepository, typo: &Typo) -> Result<()> {
    for b in &typo.entries {
        let entry = entries.find_entry(b.no)?.ok_or(Error::NotFound)?;
        // そろえた次の版が最新でなければ、ほかで直しているので戻さない
        let body = entry.body.with_summary(&b.item.summary)?;
        entries.append(Revision::update(b.no, b.rev + 1, body, "表記を戻す"))?;
    }
    Ok(())
}
