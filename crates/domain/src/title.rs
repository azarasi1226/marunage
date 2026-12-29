use crate::{Error, Result, text};
use std::fmt;

/// 下書きのまとまりや、チャットの題名
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Title(String);

impl Title {
    pub const MAX: usize = 100;

    pub fn new(s: &str) -> Result<Self> {
        Self::read(s)?.ok_or(Error::EmptyTitle)
    }

    /// 空なら `None`。長すぎれば断る
    pub fn read(s: &str) -> Result<Option<Self>> {
        let s = text::one_line(s);
        if s.chars().count() > Self::MAX {
            return Err(Error::TooLong("題名", Self::MAX));
        }
        Ok(if s.is_empty() { None } else { Some(Self(s)) })
    }

    /// 空なら `None`。長すぎれば、途中で切る。ファイルや保存してあるものを読むときに使う
    pub fn cut(s: &str) -> Option<Self> {
        let s = text::cut(s, Self::MAX);
        if s.is_empty() { None } else { Some(Self(s)) }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Title {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_is_one_short_line_and_never_blank() {
        assert_eq!(Title::new(" ガス代\n1〜12月").unwrap().as_str(), "ガス代 1〜12月");
        assert_eq!(Title::new(" \n"), Err(Error::EmptyTitle));
        assert!(Title::read(&"あ".repeat(100)).is_ok());
        assert_eq!(Title::read(&"あ".repeat(101)), Err(Error::TooLong("題名", 100)));
        assert_eq!(Title::cut(&"あ".repeat(101)).unwrap().as_str(), "あ".repeat(100));
    }
}
