use crate::{Draft, DraftRepository, Result};

/// 同じ領収書に見えても、全部入れると決める
pub fn keep_copies(drafts: &mut dyn DraftRepository, seen: &Draft) -> Result<()> {
    drafts.keep_copies(seen)
}
