use crate::{Draft, DraftRepository, Result};

/// 同じ領収書と思われるものは、`seen` だけを残し、ほかを却下する
pub fn keep_one(drafts: &mut dyn DraftRepository, seen: &Draft) -> Result<()> {
    super::reject(drafts, &seen.copies)
}
