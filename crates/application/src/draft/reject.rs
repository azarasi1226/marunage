use crate::{DraftRepository, Error, Result};

pub fn reject(drafts: &mut dyn DraftRepository, ids: &[i64]) -> Result<()> {
    if ids.is_empty() {
        return Err(Error::Empty);
    }
    drafts.reject(ids)
}
