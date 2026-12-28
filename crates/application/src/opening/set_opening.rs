use super::Opening;
use crate::{Error, Ledger, Result};
use domain::OpeningBalance;

impl Ledger {
    /// 使い始めの残高を決める。元入金は差額から計算する。空欄と0円の科目は除く
    pub fn set_opening(&mut self, input: &Opening) -> Result<()> {
        let balance = OpeningBalance::new(input.year, &input.read()?, &self.store.accounts()?)?;
        let old = self.store.opening()?;
        if old.as_ref().map_or(0, |e| e.rev) != input.rev {
            return Err(Error::Conflict);
        }
        match balance.revision(old.as_ref())? {
            Some(revision) => self.store.append(revision).map(|_| ()),
            None => Ok(()),
        }
    }
}
