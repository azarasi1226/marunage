use super::Sorted;
use crate::{DraftRepository, Result};

/// 下書きにする。全部できるか、何も変えないかのどちらか
pub fn save_sorted(drafts: &mut dyn DraftRepository, sorted: &Sorted) -> Result<i64> {
    drafts.add_drafts(&sorted.by, &sorted.set)
}
