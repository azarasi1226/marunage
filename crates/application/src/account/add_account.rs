use super::{AccountInput, NewAccount};
use crate::{Error, Kind, Ledger, Result};

impl Ledger {
    pub fn add_account(&mut self, kind: Kind, input: &AccountInput) -> Result<i64> {
        if kind == Kind::Equity {
            return Err(Error::FixedAccount);
        }
        let name = self.check_name(None, &input.name)?;
        self.check_place(kind, input.place)?;
        self.repo.save_account(&NewAccount {
            id: None,
            kind,
            name,
            reading: String::new(),
            place: input.place,
            shown: input.shown,
        })
    }
}
