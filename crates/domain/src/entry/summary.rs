use crate::{Error, Result, text};
use std::fmt;

/// 摘要。何のお金か
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary(String);

impl Summary {
    pub const MAX: usize = 100;

    pub fn new(s: &str) -> Result<Self> {
        Self::read(s)?.ok_or(Error::EmptySummary)
    }

    /// 空なら `None`。長すぎれば断る
    pub fn read(s: &str) -> Result<Option<Self>> {
        let s = text::one_line(s);
        if s.chars().count() > Self::MAX {
            return Err(Error::TooLong("摘要", Self::MAX));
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

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_is_one_short_line_and_never_blank() {
        assert_eq!(Summary::new(" 電気代\r\n6月分\t").unwrap().as_str(), "電気代 6月分");
        assert_eq!(Summary::new(" \n"), Err(Error::EmptySummary));
        assert!(Summary::read(&"あ".repeat(100)).is_ok());
        assert_eq!(Summary::read(&"あ".repeat(101)), Err(Error::TooLong("摘要", 100)));
        assert_eq!(Summary::cut(&"あ".repeat(101)).unwrap().as_str(), "あ".repeat(100));
    }
}
