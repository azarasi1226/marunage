use crate::{ClosingRepository, Result};

/// 締めている一番新しい年
pub fn closed_through(closings: &dyn ClosingRepository) -> Result<Option<u16>> {
    closings.closed_through()
}
