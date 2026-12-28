use crate::{Draft, DraftRepository, Result};
use domain::approve_all;

/// 画面に出ていた内容のまま仕訳にする。1件でもできなければ、全部を取り消す
pub fn approve(drafts: &mut dyn DraftRepository, seen: &[&Draft]) -> Result<Vec<i64>> {
    drafts.approve(&approve_all(seen)?)
}
