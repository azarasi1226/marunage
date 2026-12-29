use crate::{DraftRepository, Error, Result};

/// 却下した下書きを、承認待ちに戻す
pub fn undo_reject(drafts: &mut dyn DraftRepository, ids: &[i64]) -> Result<()> {
    if ids.is_empty() {
        return Err(Error::Empty);
    }
    drafts.undo_reject(ids)
}
