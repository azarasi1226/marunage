use crate::{Date, Month};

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

/// 全角と半角をそろえる。英数字と記号は半角、カナは全角にする。探すときに使う
pub fn same_width(s: &str) -> String {
    full_kana(s.char_indices().map(|(i, c)| (i, half(c)))).into_iter().map(|(_, c)| c).collect()
}

/// 半角のカナを全角にする。「ｶﾞ」は「ガ」の1文字にまとめ、位置は「ｶ」のほうを残す
fn full_kana(chars: impl IntoIterator<Item = (usize, char)>) -> Vec<(usize, char)> {
    const FULL: &str = "。「」、・ヲァィゥェォャュョッーアイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワン゛゜";
    let mut out: Vec<(usize, char)> = vec![];
    for (i, c) in chars {
        let marked = out.last_mut().and_then(|(_, last)| Some((voiced(*last, c)?, last)));
        if let Some((new, last)) = marked {
            *last = new;
        } else {
            let at = (c as usize).checked_sub(0xff61);
            out.push((i, at.and_then(|n| FULL.chars().nth(n)).unwrap_or(c)));
        }
    }
    out
}

/// 「カ」に「ﾞ」を付けた「ガ」。付かない組なら `None`
fn voiced(c: char, mark: char) -> Option<char> {
    let by = match (c, mark) {
        ('ウ', 'ﾞ') => return Some('ヴ'),
        ('カ' | 'キ' | 'ク' | 'ケ' | 'コ' | 'サ' | 'シ' | 'ス' | 'セ' | 'ソ', 'ﾞ') => 1,
        ('タ' | 'チ' | 'ツ' | 'テ' | 'ト' | 'ハ' | 'ヒ' | 'フ' | 'ヘ' | 'ホ', 'ﾞ') => 1,
        ('ハ' | 'ヒ' | 'フ' | 'ヘ' | 'ホ', 'ﾟ') => 2,
        _ => return None,
    };
    char::from_u32(c as u32 + by)
}

/// `i` から始まる1文字。半角の「ｶﾞ」は、2つで1文字とみなす
pub(crate) fn letter_at(s: &str, i: usize) -> &str {
    let mut rest = s[i..].chars();
    rest.next();
    if rest.as_str().starts_with(['ﾞ', 'ﾟ']) {
        rest.next();
    }
    &s[i..s.len() - rest.as_str().len()]
}

/// 「電気代 6月分」の「6月分」のような、日付の部分を除く
pub fn without_dates(summary: &str) -> String {
    let text: String = undated(summary).into_iter().map(|(_, c)| c).collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 「電気代 6月分」なら「電気代」。日付しか書いていなければ、そのまま
pub fn name_of(summary: &str) -> String {
    let name = without_dates(summary);
    if name.is_empty() { summary.into() } else { name }
}

/// 日付、数字、記号を除いて、小文字と全角のカナにそろえる。同じものかを見分けるために使う
pub(crate) fn plain(summary: &str) -> String {
    letters(summary).into_iter().map(|(_, c)| c).collect()
}

/// 見えない文字か。改行のほか、文字の並ぶ向きを変えて、違うものに見せるもの
pub(crate) fn is_hidden(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// 1行にする。見えない文字は、まとめて1つの空白にする
pub(crate) fn one_line(s: &str) -> String {
    s.split(is_hidden).map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
}

/// 1行にして、長ければ `max` 文字で切る
pub(crate) fn cut(s: &str, max: usize) -> String {
    let line = one_line(s);
    match line.char_indices().nth(max) {
        Some((end, _)) => line[..end].trim_end().into(),
        None => line,
    }
}

/// 日付、数字、記号を除いた文字と、元の文での位置。小文字と全角のカナにそろえる
pub(crate) fn letters(summary: &str) -> Vec<(usize, char)> {
    let lower = |(i, c): (usize, char)| Some((i, c.to_lowercase().next()?));
    full_kana(undated(summary)).into_iter().filter(|(_, c)| c.is_alphabetic()).filter_map(lower).collect()
}

/// 摘要の中の「6月」や「2027年6月」を、`by` か月ずらす。月が1つだけでなければ `None`
pub(crate) fn move_month(summary: &str, date: Date, by: i32) -> Option<String> {
    let all: Vec<_> = summary.char_indices().map(|(i, c)| (i, half(c))).collect();
    // `end` の前に並ぶ数字の、始まり
    let digits = |end: usize| end - all[..end].iter().rev().take_while(|(_, c)| c.is_ascii_digit()).count();
    let read = |from: usize, to: usize| all[from..to].iter().map(|(_, c)| c).collect::<String>().parse::<u16>().ok();
    let marks: Vec<usize> = (0..all.len()).filter(|i| all[*i].1 == '月' && digits(*i) < *i).collect();
    let [mark] = marks[..] else { return None };
    let from = digits(mark);
    let number = u8::try_from(read(from, mark)?).ok()?;
    let (start, year) = match from.checked_sub(1).filter(|i| all[*i].1 == '年') {
        Some(i) => (digits(i), Some(read(digits(i), i).filter(|y| *y >= 1000)?)),
        None => (from, None),
    };
    let to = Month::new(year.unwrap_or(date.year()), number).ok()?.plus(by);
    let years = year.map(|_| format!("{}年", to.year())).unwrap_or_default();
    Some(format!("{}{years}{}{}", &summary[..all[start].0], to.number(), &summary[all[mark].0..]))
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
        let slashed = if digits == 4 { slashed(&rest[4..]) } else { None };
        if let Some(more) = slashed {
            rest = &rest[digits + more..];
        } else if digits > 0 && units > 0 {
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

/// 「2027/6/5」の、年のあとの長さ
fn slashed(s: &[(usize, char)]) -> Option<usize> {
    let part = |s: &[(usize, char)]| {
        let (_, '/') = s.first()? else { return None };
        let digits = s[1..].iter().take_while(|(_, c)| c.is_ascii_digit()).count();
        (1..=2).contains(&digits).then_some(1 + digits)
    };
    let month = part(s)?;
    Some(month + part(&s[month..])?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn months_in_a_summary_move_together() {
        let move_by = |s, by| move_month(s, Date::new(2027, 11, 5).unwrap(), by);
        for (from, by, to) in [
            ("電気代 6月分", 1, "電気代 7月分"),
            ("電気代１２月", 1, "電気代1月"),
            ("2027年11月分 家賃", 3, "2028年2月分 家賃"),
            ("家賃(3月) 第2ビル", -3, "家賃(12月) 第2ビル"),
        ] {
            assert_eq!(move_by(from, by).as_deref(), Some(to));
        }
        for none in ["電気代", "5月〜6月 水道代", "27年6月分", "毎月の家賃", "13月"] {
            assert_eq!(move_by(none, 1), None, "{none}");
        }
    }

    #[test]
    fn names_do_not_depend_on_the_month() {
        for s in [
            "電気代",
            "電気代 6月分",
            "2027年6月分 電気代",
            "電気代\u{3000}１２月",
            "電気代 6月度",
            "電気代 2027/5/18 2027/6/17",
        ] {
            assert_eq!(without_dates(s), "電気代", "{s}");
        }
        assert_eq!(without_dates("第2ビル 家賃"), "第2ビル 家賃");
        assert_eq!(without_dates("1/2サイズ 2027/6"), "1/2サイズ 2027/6");
        assert_eq!(without_dates("6月分"), "");
    }

    #[test]
    fn half_kana_is_the_same_as_full_kana() {
        assert_eq!(same_width("ｱｵﾊﾞｶﾞｽ ﾌﾟﾘﾝﾀｰ･ｳﾞｨｰ ＡＢＣ １"), "アオバガス プリンター・ヴィー ABC 1");
        assert_eq!(plain("ﾃﾞﾝｷﾀﾞｲ 6月分"), plain("デンキダイ 7月分"));
        assert_eq!(same_width("ｱﾞ"), "ア゛");
        // 見せる名前は、書いたとおりに残す
        assert_eq!(without_dates("ｱｵﾊﾞｶﾞｽ 6月分"), "ｱｵﾊﾞｶﾞｽ");
        assert_eq!((letter_at("ｵﾊﾞｶ", 0), letter_at("ｵﾊﾞｶ", 3), letter_at("ガス", 0)), ("ｵ", "ﾊﾞ", "ガ"));
    }

    #[test]
    fn hidden_characters_become_one_blank() {
        assert_eq!(one_line(" 電気代\r\n\n6月分\t"), "電気代 6月分");
        assert_eq!(one_line("a\u{202e}b\u{2028}"), "a b");
        assert_eq!(one_line("\u{202e}\n"), "");
    }

    #[test]
    fn long_text_is_cut_by_characters() {
        assert_eq!(cut("電気代", 3), "電気代");
        assert_eq!(cut("電気 代", 3), "電気");
        assert_eq!(cut(&"あ".repeat(10_000_000), 100), "あ".repeat(100));
    }
}
