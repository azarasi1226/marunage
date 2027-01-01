use crate::{EntryRepository, Error, Result, Typo};
use domain::{Reason, Revision, Summary};

/// そろえた摘要を、元の書き方に戻す。却下した、その仕訳への下書きの数を返す
pub fn undo_align(entries: &mut dyn EntryRepository, typo: &Typo) -> Result<usize> {
    let mut rejected = 0;
    for b in &typo.entries {
        let entry = entries.find_entry(b.no)?.ok_or(Error::NotFound)?;
        // そろえた次の版が最新でなければ、ほかで直しているので戻さない
        let body = entry.body.with_summary(Summary::new(&b.item.summary)?);
        rejected += entries.append(Revision::update(b.no, b.rev.next(), body, Reason::read("表記を戻す")?))?.rejected;
    }
    Ok(rejected)
}
