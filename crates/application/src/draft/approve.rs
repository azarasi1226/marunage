use crate::{Draft, Ledger, Result};
use domain::approve_all;

impl Ledger {
    /// 画面に出ていた内容のまま仕訳にする。1件でもできなければ、全部を取り消す
    pub fn approve(&mut self, seen: &[&Draft]) -> Result<Vec<i64>> {
        self.store.approve(&approve_all(seen)?)
    }
}
