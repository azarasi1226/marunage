use super::DraftView;
use crate::{Error, Ledger, Result};
use std::collections::HashSet;

impl Ledger {
    /// 画面に出ていた内容のまま仕訳にする。1件でもできなければ、全部を取り消す
    pub fn approve(&mut self, seen: &[&DraftView]) -> Result<Vec<i64>> {
        if seen.is_empty() {
            return Err(Error::Empty);
        }
        let mut targets = HashSet::new();
        for e in seen.iter().filter_map(|d| d.before.as_ref()) {
            if !targets.insert(e.no) {
                return Err(Error::SameEntry(e.no));
            }
        }
        let items = seen.iter().map(|d| Ok((*d, d.revision()?))).collect::<Result<Vec<_>>>()?;
        self.repo.approve(&items)
    }
}
