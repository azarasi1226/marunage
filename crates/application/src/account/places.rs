use crate::{Ledger, Place, Result};

impl Ledger {
    pub fn places(&self) -> Result<Vec<Place>> {
        self.store.places()
    }
}
