use crate::{Result, Theme, ThemeRepository};

pub fn set_theme(themes: &mut dyn ThemeRepository, theme: Theme) -> Result<()> {
    themes.set_theme(theme)
}
