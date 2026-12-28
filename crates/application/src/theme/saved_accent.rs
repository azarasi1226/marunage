use crate::{Accent, Result, ThemeRepository};

/// 選んだ色。まだ選んでいなければ、はじめの色
pub fn saved_accent(themes: &dyn ThemeRepository) -> Result<Accent> {
    Ok(themes.accent()?.unwrap_or_default())
}
