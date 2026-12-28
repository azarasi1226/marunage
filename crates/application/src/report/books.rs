use super::{Balance, Books, auto_entries, load_year};
use crate::{Account, Ledger, Result};
use domain::Balances;

impl Ledger {
    pub fn books(&self, year: u16) -> Result<Books> {
        let (y, provisional) = load_year(&*self.store, year)?;
        let closing = y.closing()?;
        let get = |from: &Balances, a: &Account| a.kind.sign() * from.get(&a.id).copied().unwrap_or(0);
        let balances: Vec<_> = y
            .accounts
            .iter()
            .map(|a| Balance { opening: get(&y.opening, a), amount: get(&closing, a), account: a.clone() })
            .filter(|b| b.opening != 0 || b.amount != 0)
            .collect();
        let profit = closing
            .iter()
            .filter(|(id, _)| y.accounts.iter().any(|a| a.id == **id && a.kind.in_profit()))
            .map(|(_, n)| -n)
            .sum();
        let stock = self.store.stock(year)?;
        Ok(Books { balances, profit, provisional, stock, auto: auto_entries(&y, year)? })
    }
}
