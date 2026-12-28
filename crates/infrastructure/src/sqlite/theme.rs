//! 画面の配色。
use super::{SqliteLedger, storage};
use application::{Result, Theme, ThemeRepository};
use rusqlite::OptionalExtension;

impl ThemeRepository for SqliteLedger {
    fn theme(&self) -> Result<Option<Theme>> {
        let value: Option<String> = self
            .db
            .query_row("SELECT value FROM preferences WHERE name='theme'", [], |r| r.get(0))
            .optional()
            .map_err(storage)?;
        Ok(match value.as_deref() {
            Some("light") => Some(Theme::Light),
            Some("dark") => Some(Theme::Dark),
            _ => None,
        })
    }

    fn set_theme(&mut self, theme: Theme) -> Result<()> {
        let value = if theme == Theme::Dark { "dark" } else { "light" };
        let sql = "INSERT INTO preferences VALUES ('theme', ?1) ON CONFLICT (name) DO UPDATE SET value=?1";
        self.db.execute(sql, [value]).map(|_| ()).map_err(storage)
    }
}
