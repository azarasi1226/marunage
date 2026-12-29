use crate::{Error, Result, SourceRepository};
use domain::Source;

pub fn save_read(sources: &mut dyn SourceRepository, source: &Source) -> Result<i64> {
    // 同時に読んでいるあいだに、同じファイルが先に入っていることがある
    if source.id == 0 && sources.same_source(&source.digest)?.is_some() {
        return Err(Error::SameFile);
    }
    sources.save_source(source)
}
