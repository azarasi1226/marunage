//! 画面の配色。会計の決まりではないので、domainには置かない。
use crate::Result;

mod saved_accent;
mod saved_theme;
mod set_accent;
mod set_theme;
pub(crate) use saved_accent::saved_accent;
pub(crate) use saved_theme::saved_theme;
pub(crate) use set_accent::set_accent;
pub(crate) use set_theme::set_theme;

/// 画面の明るさ
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// 明るい画面
    Light,
    /// 暗い画面
    Dark,
}

/// ボタンや、選んでいるものに使う色
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Accent {
    /// 緑。はじめの色
    #[default]
    Green,
    /// 青
    Blue,
    /// 紫
    Purple,
    /// 桃
    Pink,
}

impl Accent {
    /// 画面に並べる順
    pub const ALL: [Self; 4] = [Self::Green, Self::Blue, Self::Purple, Self::Pink];
}

pub trait ThemeRepository {
    /// まだ選んでいなければ `None`
    fn theme(&self) -> Result<Option<Theme>>;
    fn set_theme(&mut self, theme: Theme) -> Result<()>;
    /// まだ選んでいなければ `None`
    fn accent(&self) -> Result<Option<Accent>>;
    fn set_accent(&mut self, accent: Accent) -> Result<()>;
}
