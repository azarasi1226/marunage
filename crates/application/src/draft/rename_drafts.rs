use crate::{DraftRepository, Result};
use domain::text::read_title;

/// 依頼の題名を変える
pub fn rename_drafts(drafts: &mut dyn DraftRepository, set: i64, title: &str) -> Result<()> {
    drafts.rename_drafts(set, &read_title(title)?)
}
