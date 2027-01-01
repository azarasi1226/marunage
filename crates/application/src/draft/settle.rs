use crate::{Draft, DraftRepository, Error, Result};

/// 似た仕訳があっても、別の支払いだと決める
pub fn settle(drafts: &mut dyn DraftRepository, seen: &[&Draft]) -> Result<()> {
    if seen.is_empty() {
        return Err(Error::Empty);
    }
    drafts.settle(seen)
}
