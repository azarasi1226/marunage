use crate::{Error, Result, text::is_hidden};
use std::{fmt, ops::Deref};

/// 科目の名前。空白と、仕訳の書き方に使う記号は入れられない
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountName(String);

impl AccountName {
    pub const MAX: usize = 30;

    pub fn new(name: &str) -> Result<Self> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::EmptyName);
        }
        if name.contains(|c: char| c.is_whitespace() || is_hidden(c) || "/+／＋".contains(c)) {
            return Err(Error::BadName);
        }
        if name.chars().count() > Self::MAX {
            return Err(Error::TooLong("科目の名前", Self::MAX));
        }
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Deref for AccountName {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}
impl fmt::Display for AccountName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl PartialEq<&str> for AccountName {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_must_be_usable() {
        assert_eq!(AccountName::new(" 会議費 ").unwrap(), "会議費");
        assert_eq!(AccountName::new(" "), Err(Error::EmptyName));
        for s in ["a b", "a/b", "a＋b", "a　b"] {
            assert_eq!(AccountName::new(s), Err(Error::BadName), "{s}");
        }
        assert!(AccountName::new(&"あ".repeat(30)).is_ok());
        assert_eq!(AccountName::new(&"あ".repeat(31)), Err(Error::TooLong("科目の名前", 30)));
    }
}
