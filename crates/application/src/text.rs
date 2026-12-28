//! 金額の、画面での形。
use domain::Amount;

/// 入力の途中の金額を読む。読めなければ `None`
pub fn read_yen(s: &str) -> Option<i64> {
    Amount::read(s).ok().map(Amount::yen)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_yen() {
        assert_eq!(format_yen(0), "0円");
        assert_eq!(format_yen(999), "999円");
        assert_eq!(format_yen(-1234567), "-1,234,567円");
    }
}
