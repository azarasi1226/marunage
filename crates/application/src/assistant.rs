//! AIから呼ぶ窓口。保存先をユースケースに渡すだけで、処理は書かない。
use crate::{Account, DraftInput, DraftSet, EntryView, Result, Store, account, draft, entry};

/// AIが使う機能の入り口。読むことと案を出すことだけができ、帳簿は変えられない
pub struct Assistant {
    store: Box<dyn Store>,
    name: String,
}

impl Assistant {
    /// `name` は、案を作ったAIの名前として残る
    pub fn new(store: Box<dyn Store>, name: &str) -> Self {
        Self { store, name: name.to_owned() }
    }

    pub fn accounts(&self) -> Result<Vec<Account>> {
        account::accounts(&*self.store)
    }

    pub fn propose(&mut self, year: u16, title: &str, inputs: &[DraftInput]) -> Result<i64> {
        draft::propose(&mut *self.store, &self.name, year, title, inputs)
    }

    pub fn pending(&self) -> Result<Vec<DraftSet>> {
        draft::pending(&*self.store)
    }

    pub fn entries(&self, year: u16) -> Result<Vec<EntryView>> {
        entry::entries(&*self.store, year)
    }

    pub fn history(&self, no: i64) -> Result<Vec<EntryView>> {
        entry::history(&*self.store, no)
    }
}
