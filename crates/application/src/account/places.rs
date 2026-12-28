use crate::{AccountRepository, Place, Result};

pub fn places(accounts: &dyn AccountRepository) -> Result<Vec<Place>> {
    accounts.places()
}
