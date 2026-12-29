use crate::{DraftRepository, Result};
use domain::Title;

/// 依頼の題名を変える
pub fn rename_drafts(drafts: &mut dyn DraftRepository, set: i64, title: &str) -> Result<()> {
    drafts.rename_drafts(set, &Title::new(title)?)
}
