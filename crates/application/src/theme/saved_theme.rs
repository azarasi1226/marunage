use crate::{Result, Theme, ThemeRepository};

/// 選んだ配色。まだ選んでいなければ `None`
pub fn saved_theme(themes: &dyn ThemeRepository) -> Result<Option<Theme>> {
    themes.theme()
}
