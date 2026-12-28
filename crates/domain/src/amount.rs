use crate::{Error, Result, text::half_width};

/// 1円以上の金額
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Amount(i64);

impl Amount {
    pub const MAX: i64 = 999_999_999_999;
    pub fn new(yen: i64) -> Result<Self> {
        if (1..=Self::MAX).contains(&yen) { Ok(Self(yen)) } else { Err(Error::BadAmount) }
    }
    pub fn yen(self) -> i64 {
        self.0
    }

    /// `5,000`、`5000円` を読む
    pub fn read(s: &str) -> Result<Self> {
        Self::new(read_digits(s).ok_or(Error::BadAmount)?)
    }
}

/// 区切りや「円」を除いて、数字だけなら読む
pub(crate) fn read_digits(s: &str) -> Option<i64> {
    let s = half_width(s).replace(['\u{ffe5}', '\\', '¥', ',', '円'], "");
    if s.bytes().all(|b| b.is_ascii_digit()) { s.parse().ok() } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_people_type() {
        for s in ["5000", "5,000円", "５，０００", "¥5000"] {
            assert_eq!(Amount::read(s).unwrap().yen(), 5000, "{s}");
        }
        for s in ["", "0", "-5", "1.5", "+5", "99999999999999999999"] {
            assert_eq!(Amount::read(s), Err(Error::BadAmount), "{s}");
        }
    }
}
