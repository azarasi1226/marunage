use crate::{Account, EntryView, Repository, Result};

/// AIが使う機能の入り口。読むことと案を出すことだけができ、帳簿は変えられない
pub struct Assistant {
    pub(crate) repo: Box<dyn Repository>,
    pub(crate) name: String,
}

impl Assistant {
    /// `name` は、案を作ったAIの名前として残る
    pub fn new(repo: Box<dyn Repository>, name: &str) -> Self {
        Self { repo, name: name.to_owned() }
    }

    pub fn accounts(&self) -> Result<Vec<Account>> {
        Ok(self.repo.accounts()?.into_iter().filter(|a| a.shown).collect())
    }

    pub fn entries(&self, year: u16) -> Result<Vec<EntryView>> {
        self.repo.current(year)
    }

    pub fn history(&self, no: i64) -> Result<Vec<EntryView>> {
        self.repo.history(no)
    }
}
