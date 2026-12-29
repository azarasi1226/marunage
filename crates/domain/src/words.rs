//! 1行の欄に入れる文字。長さの上限があり、改行は入らない。
use crate::{
    Error, Result,
    text::{cut, one_line},
};

/// 文字の型を作る。どれも `read` か `cut` を通らないと作れない
macro_rules! words {
    ($(#[$doc:meta])* $name:ident, $label:literal, $max:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name(String);

        impl $name {
            pub const MAX: usize = $max;

            /// 空なら `None`。長すぎれば断る
            pub fn read(s: &str) -> Result<Option<Self>> {
                let s = one_line(s);
                if s.chars().count() > Self::MAX {
                    return Err(Error::TooLong($label, Self::MAX));
                }
                Ok(Some(Self(s)).filter(|s| !s.0.is_empty()))
            }

            /// 空なら `None`。長すぎれば、途中で切る。ファイルや保存してあるものを読むときに使う
            pub fn cut(s: &str) -> Option<Self> {
                Some(Self(cut(s, Self::MAX))).filter(|s| !s.0.is_empty())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

words!(
    /// 摘要。何のお金か
    Summary,
    "摘要",
    100
);
words!(
    /// 取引先。なくてもよい
    Partner,
    "取引先",
    100
);
words!(
    /// 下書きのまとまりや、チャットの題名
    Title,
    "題名",
    100
);
words!(
    /// 案を出した理由や、直した理由
    Reason,
    "理由",
    500
);

impl Summary {
    pub fn new(s: &str) -> Result<Self> {
        Self::read(s)?.ok_or(Error::EmptySummary)
    }
}

impl Title {
    pub fn new(s: &str) -> Result<Self> {
        Self::read(s)?.ok_or(Error::EmptyTitle)
    }
}

impl Reason {
    pub fn new(s: &str) -> Result<Self> {
        Self::read(s)?.ok_or(Error::EmptyReason)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_one_short_line() {
        assert_eq!(Summary::new(" 電気代\r\n6月分\t").unwrap().as_str(), "電気代 6月分");
        assert_eq!(Summary::new("\u{202e}\n"), Err(Error::EmptySummary));
        assert_eq!(Partner::read(" "), Ok(None));
        assert!(Summary::new(&"あ".repeat(100)).is_ok());
        assert_eq!(Summary::new(&"あ".repeat(101)), Err(Error::TooLong("摘要", 100)));
        assert_eq!(Summary::cut(&"あ".repeat(10_000_000)).unwrap().as_str(), "あ".repeat(100));
    }
}
