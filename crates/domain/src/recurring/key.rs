use super::Happened;
use crate::text::half_width;

/// 同じものかを見分ける印。名前と科目が同じなら、同じものとみなす
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RecurringKey {
    /// 数字や記号を除いた名前
    pub name: String,
    /// 科目の番号。小さい順
    pub debits: Vec<i64>,
    pub credits: Vec<i64>,
}

impl RecurringKey {
    /// 名前に文字がなければ、見分けられないので `None`
    pub(super) fn of(happened: &Happened) -> Option<Self> {
        let name: String = plain(&happened.summary).to_lowercase().chars().filter(|c| c.is_alphabetic()).collect();
        let sorted = |ids: &[i64]| {
            let mut ids = ids.to_vec();
            ids.sort_unstable();
            ids.dedup();
            ids
        };
        let key = Self { name, debits: sorted(&happened.debits), credits: sorted(&happened.credits) };
        Some(key).filter(|k| !k.name.is_empty())
    }
}

/// 「電気代 6月分」の「6月分」のような、日付の部分を除く
pub(super) fn plain(summary: &str) -> String {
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
            assert_eq!(plain(s), "電気代", "{s}");
        }
        assert_eq!(plain("第2ビル 家賃"), "第2ビル 家賃");
        assert_eq!(plain("6月分"), "");
    }
}
