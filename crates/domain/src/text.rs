/// 全角の数字と記号を半角にする
pub fn half_width(s: &str) -> String {
    s.trim()
        .chars()
        .map(|c| match c {
            '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
            _ => c,
        })
        .collect()
}

/// 「電気代 6月分」の「6月分」のような、日付の部分を除く
pub fn without_dates(summary: &str) -> String {
    let text = half_width(&summary.replace('\u{3000}', " "));
    let mut out = String::new();
    let mut rest = text.as_str();
    while let Some(c) = rest.chars().next() {
        let after = rest.trim_start_matches(|c: char| c.is_ascii_digit());
        let unit = after.starts_with(['年', '月', '日']);
        if after.len() < rest.len() && unit {
            let after = after.trim_start_matches(['年', '月', '日']);
            rest = after.strip_prefix(['分', '度']).unwrap_or(after);
        } else if after.len() < rest.len() {
            out.push_str(&rest[..rest.len() - after.len()]);
            rest = after;
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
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
