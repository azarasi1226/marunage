use crate::{Draft, DraftRepository, Error, Result};

/// 画面に出ていた、登録済みかもしれない仕訳とは、別の支払いだと決める。あとから似た仕訳が見つかれば、また聞く
pub fn settle(drafts: &mut dyn DraftRepository, seen: &[&Draft]) -> Result<()> {
    if seen.is_empty() {
        return Err(Error::Empty);
    }
    drafts.settle(seen)
}
