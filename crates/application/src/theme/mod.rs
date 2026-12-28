//! 画面の配色。会計の決まりではないので、domainには置かない。
use crate::Result;

mod saved_theme;
mod set_theme;
pub(crate) use saved_theme::saved_theme;
pub(crate) use set_theme::set_theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

pub trait ThemeRepository {
    /// まだ選んでいなければ `None`
    fn theme(&self) -> Result<Option<Theme>>;
    fn set_theme(&mut self, theme: Theme) -> Result<()>;
}
