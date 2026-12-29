use crate::{Error, Result, text};
use std::fmt;

/// 案を出した理由や、直した理由
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason(String);

impl Reason {
    pub const MAX: usize = 500;

    pub fn new(s: &str) -> Result<Self> {
        Self::read(s)?.ok_or(Error::EmptyReason)
    }

    /// 空なら `None`。長すぎれば断る
    pub fn read(s: &str) -> Result<Option<Self>> {
        let s = text::one_line(s);
        if s.chars().count() > Self::MAX {
            return Err(Error::TooLong("理由", Self::MAX));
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

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reason_may_be_longer_but_not_blank() {
        assert_eq!(Reason::new(" 去年も\n同じ科目").unwrap().as_str(), "去年も 同じ科目");
        assert_eq!(Reason::new(" \n"), Err(Error::EmptyReason));
        assert!(Reason::read(&"あ".repeat(500)).is_ok());
        assert_eq!(Reason::read(&"あ".repeat(501)), Err(Error::TooLong("理由", 500)));
        assert_eq!(Reason::cut(&"あ".repeat(501)).unwrap().as_str(), "あ".repeat(500));
    }
}
