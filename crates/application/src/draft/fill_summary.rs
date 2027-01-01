use crate::{Draft, DraftRepository, Result};
use domain::{DraftBody, Summary};

/// 決まっていない摘要を入れる
pub fn fill_summary(drafts: &mut dyn DraftRepository, seen: &Draft, summary: &str) -> Result<()> {
    let body = DraftBody { summary: Some(Summary::new(summary)?), ..seen.editable()?.clone() };
    drafts.edit_drafts(&[(seen, body)])
}
