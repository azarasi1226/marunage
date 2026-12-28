use crate::{Account, Assistant, Ledger, Result, Store};

impl Ledger {
    /// 選ぶときに出す科目
    pub fn accounts(&self) -> Result<Vec<Account>> {
        shown(&*self.store)
    }
}

impl Assistant {
    pub fn accounts(&self) -> Result<Vec<Account>> {
        shown(&*self.store)
    }
}

fn shown(store: &dyn Store) -> Result<Vec<Account>> {
    Ok(store.accounts()?.into_iter().filter(|a| a.shown).collect())
}
