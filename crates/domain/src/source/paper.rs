use super::{SourceItem, item::TEXT};
use crate::{Amount, Date, text::cut};

/// 紙の明細から読んだもの
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaperStatement {
    pub rows: Vec<PaperRow>,
    /// 紙に印刷してある、出ていったお金の合計。なければ `None`
    pub total: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaperRow {
    pub date: Option<Date>,
    /// 出ていったお金。返金はマイナス
    pub out: Option<i64>,
    pub into: Option<i64>,
    /// この行のあとの残高
    pub balance: Option<i64>,
    pub text: String,
}

impl PaperRow {
    /// 増えた分。出ていったお金はマイナス
    fn change(&self) -> Option<i64> {
        if self.out.is_none() && self.into.is_none() {
            return None;
        }
        self.into.unwrap_or(0).checked_sub(self.out.unwrap_or(0))
    }
}

impl PaperStatement {
    /// 日付と金額の両方が読める行だけを明細にする。先の日付は読み違いとみなす。片方しか読めない行の数も返す
    pub(super) fn read(&self, today: Date) -> (Vec<SourceItem>, usize) {
        let (mut items, mut unread) = (vec![], 0);
        for (i, r) in self.rows.iter().enumerate() {
            let change = r.change().and_then(|n| Some((Amount::new(n.checked_abs()?).ok()?, n < 0)));
            match (r.date.filter(|d| *d <= today), change) {
                (Some(date), Some((amount, out))) => items.push(SourceItem {
                    id: 0,
                    row: i as i64 + 1,
                    date: Some(date),
                    amount: Some(amount),
                    out,
                    text: cut(&r.text, TEXT),
                    done: false,
                }),
                (None, None) if r.date.is_none() => {}
                _ => unread += 1,
            }
        }
        (items, unread)
    }

    /// 残高のつながりか、印刷してある合計と合わない
    pub(super) fn is_doubtful(&self) -> bool {
        // 古い順か新しい順かは、銀行によって違う
        let broken = |new: usize, old: usize| {
            self.rows.windows(2).any(|w| match (w[old].balance, w[new].balance) {
                (Some(before), Some(after)) => w[new].change().and_then(|n| before.checked_add(n)) != Some(after),
                _ => false,
            })
        };
        let sum = self.rows.iter().filter_map(PaperRow::change).fold(0, i64::saturating_add);
        let paid = self.rows.iter().filter_map(|r| r.out).fold(0, i64::saturating_add);
        (broken(1, 0) && broken(0, 1)) || self.total.is_some_and(|t| t != paid && t != sum.saturating_neg())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(rows: &[(i64, i64, i64)]) -> Vec<PaperRow> {
        let some = |n: i64| Some(n).filter(|n| *n != 0);
        let row = |(out, into, balance): &(i64, i64, i64)| PaperRow {
            date: Date::new(2027, 1, 5).ok(),
            out: some(*out),
            into: some(*into),
            balance: some(*balance),
            text: "a".into(),
        };
        rows.iter().map(row).collect()
    }

    #[test]
    fn notices_misread_numbers() {
        let doubt = |r: &[(i64, i64, i64)], total| PaperStatement { rows: rows(r), total }.is_doubtful();
        let old_first = [(100, 0, 900), (0, 50, 950), (300, 0, 650)];
        let new_first = [(300, 0, 650), (0, 50, 950), (100, 0, 900)];
        assert!(!doubt(&old_first, None) && !doubt(&new_first, None));
        assert!(doubt(&[(100, 0, 900), (0, 60, 950), (300, 0, 650)], None));
        // 残高のない明細は、合計で確かめる。返金を引いた合計もある
        let card = [(100, 0, 0), (0, 30, 0), (200, 0, 0)];
        assert!(!doubt(&card, None) && !doubt(&card, Some(300)) && !doubt(&card, Some(270)));
        assert!(doubt(&card, Some(310)));
    }

    #[test]
    fn keeps_only_readable_rows() {
        let mut r = rows(&[(100, 0, 0), (0, 0, 0), (0, 200, 0), (-30, 0, 0), (0, 0, 900)]);
        r[2].date = Date::new(2028, 1, 1).ok();
        r[4].date = None;
        let (items, unread) = PaperStatement { rows: r, total: None }.read(Date::new(2027, 12, 28).unwrap());
        let read: Vec<_> = items.iter().map(|i| (i.row, i.amount.unwrap().yen(), i.out)).collect();
        assert_eq!((read, unread), (vec![(1, 100, true), (4, 30, false)], 2));
    }
}
