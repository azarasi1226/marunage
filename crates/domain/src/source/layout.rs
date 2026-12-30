use super::{SourceItem, item::TEXT};
use crate::{
    Amount, Date,
    text::{cut, half_width},
};

/// 明細の1つの表の、どの列に何があるか。列は0から数える
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    /// ファイルの何行目から何行目までか。1から数える
    pub rows: (usize, usize),
    /// 表の全部が同じものの料金なら、その名前。例: ガス代
    pub label: String,
    /// 年、月、日が別の列のこともある
    pub date: Vec<usize>,
    pub text: Vec<usize>,
    pub money: MoneyColumns,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoneyColumns {
    /// 出金と入金が別の列
    Split { out: usize, into: usize },
    /// 1つの列で、出金はマイナス
    Signed(usize),
    /// 1つの列で、使った金額。返金はマイナス
    Spent(usize),
    /// 1つの列で、別の列の言葉が出金か入金かを表す
    Marked { amount: usize, mark: usize, out: Vec<String>, into: Vec<String> },
}

impl Layout {
    /// 答えより下にも表が続いていれば、最後まで広げる。空の行か、列の数が変わるところまでを1つの表とみなす
    pub(super) fn to_end(&self, rows: &[Vec<String>], next: usize) -> Self {
        let (from, to) = self.rows;
        let width = |row: usize| rows.get(row.wrapping_sub(1)).map_or(0, Vec::len);
        let more = (to.saturating_add(1)..next).take_while(|row| width(*row) > 0 && width(*row) == width(to));
        Self { rows: (from, more.last().unwrap_or(to)), ..self.clone() }
    }

    /// 日付と金額の両方が読める行だけを明細にする。片方しか読めない行の数も返す。
    /// 見出しや、日付も金額もない行と、ここまでの合計と同じ金額の行は数えない
    pub(super) fn read(&self, rows: &[Vec<String>]) -> (Vec<SourceItem>, usize) {
        let (mut items, mut unread) = (vec![], 0);
        let (from, to) = self.rows;
        // 出ていったお金の合計と、入金を引いた合計
        let (mut paid, mut rest) = (0, 0);
        for (i, row) in rows.iter().enumerate().take(to).skip(from.saturating_sub(1)) {
            let date = read_date(&join(row, &self.date, "/"));
            match (date, self.money.read(row)) {
                (Some(date), Some((amount, out))) => {
                    paid += if out { amount.yen() } else { 0 };
                    rest += if out { amount.yen() } else { -amount.yen() };
                    items.push(SourceItem {
                        id: 0,
                        row: i as i64 + 1,
                        date: Some(date),
                        amount: Some(amount),
                        out,
                        text: cut(&format!("{} {}", self.label, join(row, &self.text, " ")), TEXT),
                        done: false,
                    });
                }
                (None, None) => {}
                (None, Some((total, _))) if [paid, rest.abs()].contains(&total.yen()) => {}
                _ => unread += 1,
            }
        }
        (items, unread)
    }
}

impl MoneyColumns {
    /// 金額と、出ていったお金か
    fn read(&self, row: &[String]) -> Option<(Amount, bool)> {
        let yen = |i: &usize| read_yen(cell(row, *i));
        // 出金をマイナスにそろえる
        let signed = match self {
            Self::Split { out, into } => match (yen(out), yen(into)) {
                (None, None) => None,
                (out, into) => Some(into.unwrap_or(0) - out.unwrap_or(0)),
            },
            Self::Signed(i) => yen(i),
            Self::Spent(i) => yen(i).map(|n| -n),
            Self::Marked { amount, mark, out, into } => {
                let mark = half_width(cell(row, *mark));
                let has = |words: &[String]| words.iter().any(|w| half_width(w) == mark);
                match (has(out), has(into)) {
                    (true, false) => yen(amount).map(|n| -n),
                    (false, true) => yen(amount),
                    _ => None,
                }
            }
        }?;
        Some((Amount::new(signed.abs()).ok()?, signed < 0))
    }
}

fn cell(row: &[String], i: usize) -> &str {
    row.get(i).map_or("", |s| s.trim())
}

fn join(row: &[String], columns: &[usize], with: &str) -> String {
    columns.iter().map(|i| cell(row, *i)).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(with)
}

/// `-1,234`、`△1,234`、`¥1,234円` を読む
fn read_yen(s: &str) -> Option<i64> {
    let s: String = half_width(s).chars().filter(|c| !c.is_whitespace() && !",\"\\¥\u{ffe5}円+".contains(*c)).collect();
    let digits = s.trim_start_matches(['-', '\u{2212}', '△', '▲']);
    let minus = digits.len() < s.len();
    let n = Some(digits).filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))?.parse::<i64>().ok()?;
    Some(if minus { -n } else { n })
}

/// 銀行やカードの明細に出てくる形の日付を読む。
/// 年が2桁で20より小さいと、西暦か和暦か分からないので読まない
fn read_date(s: &str) -> Option<Date> {
    let s = half_width(s);
    // 時刻や曜日は捨てる
    let s = s.split('(').next()?;
    let s = match s.split_once(':') {
        Some((before, _)) => before.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches([' ', 'T']),
        None => s,
    };
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let era = [("令和", 2018), ("R", 2018), ("平成", 1988), ("H", 1988)];
    let (s, base) = era.iter().find_map(|(e, y)| s.strip_prefix(e).map(|s| (s, *y))).unwrap_or((&s, 0));
    let s = s.replace("元年", "1年").replace(['年', '月', '-', '.'], "/").replace('日', "");
    let parts: Vec<&str> = s.split('/').collect();
    let (y, m, d) = match parts[..] {
        [y, m, d] => (y, m, d),
        [all] if all.is_ascii() && [6, 8].contains(&all.len()) => {
            let at = all.len() - 4;
            (&all[..at], &all[at..at + 2], &all[at + 2..])
        }
        _ => return None,
    };
    let year: u16 = y.parse().ok()?;
    let year = match (base, year) {
        (0, 0..20 | 100..1900) => return None,
        (0, 20..100) => 2000 + year,
        _ => year.checked_add(base)?,
    };
    Date::new(year, m.parse().ok()?, d.parse().ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_dates_of_many_banks() {
        for s in [
            "2027/1/5",
            "2027-01-05",
            "20270105",
            "2027年1月5日",
            "2027.01.05",
            "27/01/05",
            "270105",
            "R9.1.5",
            "令和 9年 1月 5日",
            "2027/01/05 10:23:11",
            "2027-01-05T10:23",
            "2027/1/5(火)",
            "２０２７／１／５",
        ] {
            assert_eq!(read_date(s).map(|d| d.to_string()).as_deref(), Some("2027-01-05"), "{s}");
        }
        for s in ["", "日付", "合計", "9/1/5", "1/5", "2027/2/30", "あ", "12345678901", "ああああああ"] {
            assert_eq!(read_date(s), None, "{s}");
        }
    }

    #[test]
    fn reads_money() {
        for (s, n) in [("1,234", 1234), ("-1,234", -1234), ("△1,234円", -1234), ("¥1234", 1234), ("０", 0)] {
            assert_eq!(read_yen(s), Some(n), "{s}");
        }
        for s in ["", "-", "***", "1.5", "お支払金額"] {
            assert_eq!(read_yen(s), None, "{s}");
        }
    }

    fn read(money: MoneyColumns, rows: &[[&str; 4]]) -> (Vec<(i64, bool)>, usize) {
        let rows: Vec<Vec<String>> = rows.iter().map(|r| r.iter().map(|c| (*c).into()).collect()).collect();
        let (items, unread) =
            Layout { rows: (1, rows.len()), label: String::new(), date: vec![0], text: vec![1], money }.read(&rows);
        (items.iter().map(|i| (i.amount.unwrap().yen(), i.out)).collect(), unread)
    }

    #[test]
    fn a_table_continues_to_its_end() {
        let rows: Vec<Vec<String>> = [2, 2, 2, 2, 0, 2, 2, 3].iter().map(|n| vec![String::from("a"); *n]).collect();
        let end = |from, to, next| {
            let money = MoneyColumns::Signed(1);
            Layout { rows: (from, to), label: String::new(), date: vec![0], text: vec![], money }
                .to_end(&rows, next)
                .rows
        };
        assert_eq!(end(1, 2, usize::MAX), (1, 4));
        assert_eq!(end(1, 2, 4), (1, 3));
        assert_eq!(end(6, 6, usize::MAX), (6, 7));
        assert_eq!(end(1, 8, usize::MAX), (1, 8));
        assert_eq!(end(1, 99, usize::MAX), (1, 99));
    }

    #[test]
    fn money_has_a_direction() {
        let d = "2027/1/5";
        // 見出しは数えず、日付のない行は、読めなかった行にする
        let split = MoneyColumns::Split { out: 2, into: 3 };
        let rows =
            [["日付", "内容", "出金", "入金"], [d, "a", "100", "0"], [d, "b", "", "200"], ["", "計", "100", "250"]];
        assert_eq!(read(split, &rows), (vec![(100, true), (200, false)], 1));
        // 合計が合っていれば数えない
        let total = |yen| [[d, "a", "100", ""], [d, "b", "30", ""], ["", "合計", yen, ""]];
        assert_eq!(read(MoneyColumns::Spent(2), &total("130")).1, 0);
        assert_eq!(read(MoneyColumns::Spent(2), &total("131")).1, 1);
        assert_eq!(read(MoneyColumns::Signed(2), &[[d, "a", "-100", ""]]).0, [(100, true)]);
        assert_eq!(
            read(MoneyColumns::Spent(2), &[[d, "a", "100", ""], [d, "a", "-30", ""]]).0,
            [(100, true), (30, false)]
        );
        let marked =
            MoneyColumns::Marked { amount: 2, mark: 3, out: vec!["支払".into()], into: vec!["入金".into()] };
        let rows = [[d, "a", "100", "支払"], [d, "b", "200", "入金"], [d, "c", "300", "訂正"]];
        assert_eq!(read(marked, &rows), (vec![(100, true), (200, false)], 1));
    }
}
