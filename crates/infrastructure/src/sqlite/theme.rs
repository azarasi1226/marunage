//! 画面の配色。
use super::SqliteLedger;
use application::{Accent, Result, Theme, ThemeRepository};

const ACCENTS: [(Accent, &str); 4] =
    [(Accent::Green, "green"), (Accent::Blue, "blue"), (Accent::Purple, "purple"), (Accent::Pink, "pink")];

impl ThemeRepository for SqliteLedger {
    fn theme(&self) -> Result<Option<Theme>> {
        Ok(match self.preference("theme")?.as_deref() {
            Some("light") => Some(Theme::Light),
            Some("dark") => Some(Theme::Dark),
            _ => None,
        })
    }

    fn set_theme(&mut self, theme: Theme) -> Result<()> {
        self.set_preference("theme", if theme == Theme::Dark { "dark" } else { "light" })
    }

    fn accent(&self) -> Result<Option<Accent>> {
        let value = self.preference("accent")?;
        Ok(ACCENTS.iter().find(|(_, name)| Some(*name) == value.as_deref()).map(|(accent, _)| *accent))
    }

    fn set_accent(&mut self, accent: Accent) -> Result<()> {
        let (_, name) = ACCENTS.iter().find(|(a, _)| *a == accent).unwrap_or(&ACCENTS[0]);
        self.set_preference("accent", name)
    }
}
