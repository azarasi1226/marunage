/// 全角の数字と記号を半角にする
pub fn half_width(s: &str) -> String {
    s.trim().chars().map(half).collect()
}

fn half(c: char) -> char {
    match c {
        '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        _ => c,
    }
}

/// 「電気代 6月分」の「6月分」のような、日付の部分を除く
pub fn without_dates(summary: &str) -> String {
    let text: String = undated(summary).into_iter().map(|(_, c)| c).collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 日付、数字、記号を除いた文字と、元の文での位置。小文字にそろえる
pub(crate) fn letters(summary: &str) -> Vec<(usize, char)> {
    let lower = |(i, c): (usize, char)| Some((i, c.to_lowercase().next()?));
    undated(summary).into_iter().filter(|(_, c)| c.is_alphabetic()).filter_map(lower).collect()
}

/// 日付の部分を除いた文字と、元の文での位置。半角にそろえる
fn undated(summary: &str) -> Vec<(usize, char)> {
    let all: Vec<_> = summary.char_indices().map(|(i, c)| (i, half(c))).collect();
    let mut out = vec![];
    let mut rest = &all[..];
    let count = |s: &[(usize, char)], f: fn(char) -> bool| s.iter().take_while(|(_, c)| f(*c)).count();
    while let Some(first) = rest.first() {
        let digits = count(rest, |c| c.is_ascii_digit());
        let units = count(&rest[digits..], |c| matches!(c, '年' | '月' | '日'));
        if digits > 0 && units > 0 {
            rest = &rest[digits + units..];
            rest = &rest[usize::from(rest.first().is_some_and(|(_, c)| matches!(c, '分' | '度')))..];
        } else if digits > 0 {
            out.extend(&rest[..digits]);
            rest = &rest[digits..];
        } else {
            out.push(*first);
            rest = &rest[1..];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_do_not_depend_on_the_month() {
        for s in ["電気代", "電気代 6月分", "2027年6月分 電気代", "電気代\u{3000}１２月", "電気代 6月度"]
        {
            assert_eq!(without_dates(s), "電気代", "{s}");
        }
        assert_eq!(without_dates("第2ビル 家賃"), "第2ビル 家賃");
        assert_eq!(without_dates("6月分"), "");
    }
}
