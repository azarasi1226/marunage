use crate::{DraftRepository, Result};

/// 却下したものを、承認待ちに戻す。1件でもできなければ、どれも戻さない
pub fn undo_reject(drafts: &mut dyn DraftRepository, ids: &[i64]) -> Result<()> {
    drafts.undo_reject(ids)
}
