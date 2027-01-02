use super::{Booked, Distinct};
use crate::{
    RecurringKey,
    text::{letter_at, letters, plain, without_dates},
};
use std::collections::BTreeMap;

/// 摘要の打ち間違いかもしれないもの
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typo {
    /// 少ないほうの摘要
    pub name: String,
    /// 多いほうの摘要。こちらにそろえる
    pub right: String,
    /// 多いほうの件数
    pub often: usize,
    /// 少ないほうの、その年の仕訳
    pub entries: Vec<Booked>,
}

/// `year` 年の仕訳から、よくある摘要と1、2文字だけ違うものを探す。科目が同じものどうしだけを比べる
pub fn find_typos(booked: &[Booked], year: u16, distinct: &Distinct) -> Vec<Typo> {
    let mut groups = BTreeMap::<RecurringKey, Vec<&Booked>>::new();
    for b in booked {
        if let Some(key) = RecurringKey::of(&b.item) {
            groups.entry(key).or_default().push(b);
        }
    }
    let name = |all: &[&Booked]| {
        all.iter().max_by_key(|b| (b.item.date, b.no)).map(|b| without_dates(&b.item.summary)).unwrap_or_default()
    };
    let read = |(key, few): (&RecurringKey, &Vec<&Booked>)| {
        let entries: Vec<Booked> = few.iter().filter(|b| b.item.date.year() == year).map(|b| (*b).clone()).collect();
        if entries.is_empty() {
            return None;
        }
        let near = |(other, many): &(&RecurringKey, &Vec<&Booked>)| {
            few.len() * 2 <= many.len()
                && (&other.debits, &other.credits) == (&key.debits, &key.credits)
                && alike(&key.name, &other.name)
                && !distinct.has_names(&key.name, &other.name)
        };
        let (_, many) = groups.iter().filter(near).max_by_key(|(_, many)| many.len())?;
        Some(Typo { name: name(few), right: name(many), often: many.len(), entries })
    };
    groups.iter().filter_map(read).collect()
}

/// 打ち間違いといえるほど似ているか。短い言葉は、1文字違えば別の言葉のことが多いので比べない
fn alike(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let short = a.len().min(b.len());
    if short < 4 || a.len().abs_diff(b.len()) > 2 {
        return false;
    }
    match distance(&a, &b) {
        1 => true,
        // 「新宿店」と「渋谷店」のように、違うところに同じ文字がなければ、別の言葉とみなす
        2 if short >= 8 => {
            let (head, tail) = shared(&a, &b);
            a[head..a.len() - tail].iter().any(|c| b[head..b.len() - tail].contains(c))
        }
        _ => false,
    }
}

/// 何回直せば同じになるか。1文字の足し忘れ、余り、間違いと、隣どうしの入れ替わりを、それぞれ1回と数える
fn distance(a: &[char], b: &[char]) -> usize {
    let mut d = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            d[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let mut n =
                    (d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1])).min(d[i - 1][j] + 1).min(d[i][j - 1] + 1);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    n = n.min(d[i - 2][j - 2] + 1);
                }
                n
            };
        }
    }
    d[a.len()][b.len()]
}

/// 前から同じ文字数と、残りの後ろから同じ文字数
fn shared(a: &[char], b: &[char]) -> (usize, usize) {
    let head = a.iter().zip(b).take_while(|(a, b)| a == b).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(|(a, b)| a == b).count();
    (head, tail)
}

impl Typo {
    /// 数字や記号を除いた、2つの摘要
    pub(super) fn names(&self) -> (String, String) {
        (plain(&self.name), plain(&self.right))
    }

    /// 2つの摘要を、前の同じところ、違うところ、後ろの同じところに分ける。違うところは、少ないほう、多いほうの順
    pub fn parts(&self) -> [String; 4] {
        let (a, b): (Vec<char>, Vec<char>) = (self.name.chars().collect(), self.right.chars().collect());
        let (head, tail) = shared(&a, &b);
        [&a[..head], &a[head..a.len() - tail], &b[head..b.len() - tail], &a[a.len() - tail..]]
            .map(|c| c.iter().collect())
    }

    /// 摘要の違うところだけを、多いほうに合わせる。「6月分」や番号は、そのまま残す
    pub fn fix(&self, summary: &str) -> String {
        let (from, to) = (letters(summary), letters(&self.right));
        let chars = |l: &[(usize, char)]| l.iter().map(|(_, c)| *c).collect::<Vec<_>>();
        let (head, tail) = shared(&chars(&from), &chars(&to));
        let end = |i: usize| i + letter_at(summary, i).len();
        let wrong = &from[head..from.len() - tail];
        let (start, stop) = match (wrong, head) {
            ([first, .., last], _) => (first.0, end(last.0)),
            ([only], _) => (only.0, end(only.0)),
            ([], 0) => from.first().map_or((0, 0), |l| (l.0, l.0)),
            ([], _) => (end(from[head - 1].0), end(from[head - 1].0)),
        };
        let right = to[head..to.len() - tail].iter().map(|(i, _)| letter_at(&self.right, *i));
        // 違うところに挟まっている空白や数字は、後ろに残す
        let in_wrong = |at: usize| wrong.iter().any(|l| (l.0..end(l.0)).contains(&at));
        let between = summary[start..stop].char_indices().filter(|(i, _)| !in_wrong(start + i));
        let mut middle: String = right.collect();
        middle.extend(between.map(|(_, c)| c));
        format!("{}{middle}{}", &summary[..start], &summary[stop..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::sample::{account, no};
    use crate::{Date, Happened};

    fn booked(all: &[(u16, &str, i64)]) -> Vec<Booked> {
        let make = |(i, (year, summary, debit)): (usize, &(u16, &str, i64))| {
            let date = Date::new(*year, 1 + (i % 12) as u8, 5).unwrap();
            let (debits, credits, partner) = (vec![account(*debit)], vec![account(9)], String::new());
            let item = Happened { date, summary: (*summary).into(), partner, debits, credits, amount: 100 };
            Booked { no: no(i as i64 + 1), rev: crate::Rev::FIRST, item, set: None, apart: vec![] }
        };
        all.iter().enumerate().map(make).collect()
    }
    fn typo(name: &str, right: &str) -> Typo {
        Typo { name: name.into(), right: right.into(), often: 2, entries: vec![] }
    }

    #[test]
    fn typing_mistakes_are_alike() {
        let words = |a: &str, b: &str| alike(a, b) && alike(b, a);
        for (a, b) in [
            ("chatgpt", "chatgtp"),
            ("chatgpt", "chatgp"),
            ("suica", "suika"),
            ("コワーキングの利用料", "コワキングの利料用"),
            ("クレジットカード", "クレジツトカード"),
        ] {
            assert!(words(a, b), "{a} {b}");
        }
        for (a, b) in [
            ("電気代", "電話代"),
            ("東京ガス", "ガス代"),
            ("ファミリーマート新宿店", "ファミリーマート渋谷店"),
            ("chatgpt", "claude"),
            ("chatgpt", "chatgpt"),
        ] {
            assert!(!words(a, b), "{a} {b}");
        }
    }

    #[test]
    fn rare_spellings_of_common_things_are_found() {
        let none = Distinct::default();
        let base = [(2026, "ChatGPT 11月分", 1), (2026, "ChatGPT 12月分", 1), (2027, "ChatGTP 1月分", 1)];
        let all = booked(&base);
        let found = find_typos(&all, 2027, &none);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].name.as_str(), found[0].right.as_str(), found[0].often), ("ChatGTP", "ChatGPT", 2));
        assert_eq!(found[0].entries, all[2..]);
        assert!(find_typos(&all, 2026, &none).is_empty());

        let mut distinct = none.clone();
        distinct.keep_typo(&found[0], true);
        assert!(find_typos(&all, 2027, &distinct).is_empty());
        let kept = distinct.typos(&all).remove(0);
        assert_eq!((kept.name.as_str(), kept.right.as_str()), ("ChatGPT", "ChatGTP"));
        distinct.keep_typo(&kept, false);
        assert_eq!(distinct, none);

        // 科目が違うもの、同じくらいよくあるものは、別のもの
        let mut other = base;
        other[2].2 = 3;
        assert!(find_typos(&booked(&other), 2027, &none).is_empty());
        assert!(find_typos(&booked(&base[1..]), 2027, &none).is_empty());
    }

    #[test]
    fn only_the_wrong_letters_are_replaced() {
        for (name, right, from, to) in [
            ("ChatGTP", "ChatGPT", "ChatGTP 6月分", "ChatGPT 6月分"),
            ("ChatGTP", "ChatGPT", "2027年6月 chatgtp #12", "2027年6月 chatgPT #12"),
            ("ChatGP", "ChatGPT", "ChatGP(6月)", "ChatGPT(6月)"),
            ("hatGPT", "ChatGPT", "6月 hatGPT", "6月 ChatGPT"),
            ("ChatGPTT", "ChatGPT", "ChatGPTT 6月", "ChatGPT 6月"),
            ("インターネト料金", "インターネット料金", "インター ネト料金", "インター ネット料金"),
            ("Chat GTP", "Chat GPT", "ChatG 3TP", "ChatG 3PT"),
            ("ｱｵﾊﾞｶｽ", "アオバガス", "ｱｵﾊﾞｶｽ 6月分", "ｱｵﾊﾞガｽ 6月分"),
            ("ｱｵﾊﾟｶﾞｽ", "ｱｵﾊﾞｶﾞｽ", "ｱｵﾊﾟｶﾞｽ 6月分", "ｱｵﾊﾞｶﾞｽ 6月分"),
        ] {
            assert_eq!(typo(name, right).fix(from), to);
        }
        assert_eq!(typo("ChatGTP 5", "ChatGPT 5").parts(), ["ChatG", "TP", "PT", " 5"]);
        assert_eq!(typo("ChatGP", "ChatGPT").parts(), ["ChatGP", "", "T", ""]);
    }
}
