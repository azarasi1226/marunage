use super::Glance;
use crate::{BackupStore, Result};
use std::path::Path;

/// 戻すか決めるための、いまの帳簿と、ファイルの中の帳簿のあらまし
pub fn glance(store: &dyn BackupStore, file: &Path) -> Result<(Glance, Glance)> {
    Ok((store.glance(None)?, store.glance(Some(file))?))
}
