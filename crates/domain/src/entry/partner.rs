use crate::{Error, Result, text};
use std::fmt;

/// 取引先。なくてもよい
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partner(String);

impl Partner {
    pub const MAX: usize = 100;

    /// 空なら `None`。長すぎれば断る
    pub fn read(s: &str) -> Result<Option<Self>> {
        let s = text::one_line(s);
        if s.chars().count() > Self::MAX {
            return Err(Error::TooLong("取引先", Self::MAX));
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

impl fmt::Display for Partner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partner_is_one_short_line_or_nothing() {
        assert_eq!(Partner::read(" みほん\nガス ").unwrap().unwrap().as_str(), "みほん ガス");
        assert_eq!((Partner::read(" "), Partner::cut(" ")), (Ok(None), None));
        assert!(Partner::read(&"あ".repeat(100)).is_ok());
        assert_eq!(Partner::read(&"あ".repeat(101)), Err(Error::TooLong("取引先", 100)));
        assert_eq!(Partner::cut(&"あ".repeat(101)).unwrap().as_str(), "あ".repeat(100));
    }
}
