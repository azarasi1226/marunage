use crate::{Accent, Result, ThemeRepository};

pub fn set_accent(themes: &mut dyn ThemeRepository, accent: Accent) -> Result<()> {
    themes.set_accent(accent)
}
