use crate::{EntryRepository, Error, Result, Typo};
use domain::{Reason, Revision, Summary};

/// 摘要を、多いほうの書き方にそろえる。却下した、その仕訳への下書きの数を返す
pub fn align_typo(entries: &mut dyn EntryRepository, typo: &Typo) -> Result<usize> {
    let mut rejected = 0;
    for b in &typo.entries {
        let entry = entries.find_entry(b.no)?.ok_or(Error::NotFound)?;
        let body = entry.body.with_summary(Summary::new(&typo.fix(&b.item.summary))?);
        rejected += entries.append(Revision::update(b.no, b.rev, body, Reason::read("表記をそろえる")?))?.rejected;
    }
    Ok(rejected)
}
