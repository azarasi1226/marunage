//! AIから呼ぶ窓口。保存先をユースケースに渡すだけで、処理は書かない。
use crate::{
    Account, Books, Date, Draft, DraftInput, DraftSet, EntryInput, EntryView, Filter, Recurrings, Result, Store,
    account, draft, entry, recurring, report,
};

/// AIが使う機能の入り口。読むことと案を出すことだけができ、帳簿は変えられない
pub struct Assistant {
    store: Box<dyn Store + Send>,
    name: String,
}

impl Assistant {
    /// `name` は、案を作ったAIの名前として残る
    pub fn new(store: Box<dyn Store + Send>, name: &str) -> Self {
        Self { store, name: name.to_owned() }
    }

    pub fn accounts(&self) -> Result<Vec<Account>> {
        account::accounts(&*self.store)
    }

    /// 案を作ったAIの名前を変える
    pub fn set_name(&mut self, name: &str) {
        name.clone_into(&mut self.name);
    }

    pub fn propose(&mut self, year: u16, title: &str, inputs: &[DraftInput]) -> Result<i64> {
        draft::propose(&mut *self.store, &self.name, year, title, inputs)
    }

    pub fn pending(&self) -> Result<Vec<DraftSet>> {
        draft::pending(&*self.store)
    }

    pub fn edit_draft(&mut self, seen: &Draft, year: u16, input: &EntryInput) -> Result<()> {
        draft::edit_draft(&mut *self.store, seen, year, input, &[])
    }

    pub fn recurrings(&self, year: u16, today: Date) -> Result<Recurrings> {
        recurring::recurrings(&*self.store, year, today)
    }

    pub fn books(&self, year: u16) -> Result<Books> {
        report::books(&*self.store, year)
    }

    pub fn find_entries(&self, year: u16, filter: &Filter) -> Result<Vec<EntryView>> {
        entry::find_entries(&*self.store, year, filter)
    }

    pub fn entries(&self, year: u16) -> Result<Vec<EntryView>> {
        entry::entries(&*self.store, year)
    }

    pub fn history(&self, no: i64) -> Result<Vec<EntryView>> {
        entry::history(&*self.store, no)
    }
}
