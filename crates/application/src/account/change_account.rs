use super::{AccountInput, NewAccount};
use crate::{Error, Ledger, Result};

impl Ledger {
    /// 載る場所を変えられるのは、自分で足した科目だけ
    pub fn change_account(&mut self, id: i64, input: &AccountInput) -> Result<()> {
        let old = self.changeable(id)?;
        let name = self.check_name(Some(id), &input.name)?;
        if input.place != old.place {
            if !old.own {
                return Err(Error::BadPlace);
            }
            self.check_place(old.kind, input.place)?;
        }
        // 名前を変えたら、前の読みでは探せないようにする
        let reading = if name == old.name { old.reading } else { String::new() };
        let (kind, place, shown) = (old.kind, input.place, input.shown);
        self.repo.save_account(&NewAccount { id: Some(id), kind, name, reading, place, shown }).map(|_| ())
    }
}
