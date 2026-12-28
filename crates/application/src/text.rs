//! 打ったままの文字を読み、画面に出す形にする。
use crate::Result;
use domain::{Amount, Date, DomainError};

/// 全角の数字と記号を半角にする
pub(crate) fn half_width(s: &str) -> String {
    s.trim()
        .chars()
        .map(|c| match c {
            '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
            _ => c,
        })
        .collect()
}

/// `2027-06-13`、`6/13`、`0613` を読む。年がなければ会計年度を使う
pub(crate) fn parse_date(s: &str, year: u16) -> std::result::Result<Date, DomainError> {
    let s = half_width(s);
    let num = |t: &str| t.parse::<u16>().map_err(|_| DomainError::BadDate);
    let small = |t: &str| t.parse::<u8>().map_err(|_| DomainError::BadDate);
    let parts: Vec<_> = s.split(['/', '-', '.']).collect();
    match parts[..] {
        [y, m, d] => Date::new(num(y)?, small(m)?, small(d)?),
        [m, d] => Date::new(year, small(m)?, small(d)?),
        [md] if md.len() == 4 && md.is_ascii() => Date::new(year, small(&md[..2])?, small(&md[2..])?),
        _ => Err(DomainError::BadDate),
    }
}

/// `5,000`、`5000円` を読む
pub(crate) fn parse_amount(s: &str) -> std::result::Result<Amount, DomainError> {
    let s = half_width(s).replace(['\u{ffe5}', '\\', '¥', ',', '円'], "");
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(DomainError::BadAmount);
    }
    Amount::new(s.parse().map_err(|_| DomainError::BadAmount)?)
}

/// 入力の途中の金額を読む。読めなければ `None`
pub fn read_yen(s: &str) -> Option<i64> {
    parse_amount(s).ok().map(Amount::yen)
}

/// `5,000円` の形にする
pub fn format_yen(yen: i64) -> String {
    let digits = yen.unsigned_abs().to_string();
    let mut out = String::from(if yen < 0 { "-" } else { "" });
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out + "円"
}

pub(crate) fn year_of(date: &str) -> Result<u16> {
    Ok(date.parse::<Date>()?.year())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_people_type() {
        for s in ["2027-06-13", "6/13", "0613", "\u{ff16}\u{ff0f}\u{ff11}\u{ff13}", " 6.13 "] {
            assert_eq!(parse_date(s, 2027).unwrap().to_string(), "2027-06-13", "{s}");
        }
        for s in ["", "13", "2/30", "あああ", "6/13/1/1"] {
            assert!(parse_date(s, 2027).is_err(), "{s}");
        }
        for s in ["5000", "5,000円", "\u{ff15}\u{ff0c}\u{ff10}\u{ff10}\u{ff10}", "¥5000"] {
            assert_eq!(parse_amount(s).unwrap().yen(), 5000, "{s}");
        }
        for s in ["", "0", "-5", "1.5", "+5", "99999999999999999999"] {
            assert!(parse_amount(s).is_err(), "{s}");
        }
    }

    #[test]
    fn formats_yen() {
        assert_eq!(format_yen(0), "0円");
        assert_eq!(format_yen(999), "999円");
        assert_eq!(format_yen(-1234567), "-1,234,567円");
    }
}
