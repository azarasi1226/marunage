use super::{Happened, Recurring, RecurringKey, SLACK};
use crate::{Month, text::without_dates};
use std::collections::{BTreeMap, BTreeSet};

/// 帳簿から、決まって来るものを探す。迷うものは出さない
pub fn find_recurring(happened: Vec<Happened>) -> Vec<Recurring> {
    let mut groups = BTreeMap::<RecurringKey, Vec<Happened>>::new();
    for h in happened {
        if let Some(key) = RecurringKey::of(&h) {
            groups.entry(key).or_default().push(h);
        }
    }
    groups.into_iter().filter_map(|(key, items)| read(key, items)).collect()
}

fn read(key: RecurringKey, mut items: Vec<Happened>) -> Option<Recurring> {
    items.sort_by_key(|h| h.date);
    let day = usual_day(&items)?;
    let slots: Vec<Month> = items.iter().map(|h| slot(h, day)).collect::<Option<_>>()?;
    // ひと月に何度もあるものや、日にちがばらばらのものは外す
    let near: BTreeSet<Month> =
        items.iter().zip(&slots).filter(|(h, _)| apart(h.date.day(), day) <= SLACK).map(|(_, m)| *m).collect();
    if near.len() * 4 < items.len() * 3 {
        return None;
    }
    let (every, came) = [1, 2, 3, 6, 12].into_iter().find_map(|every| Some((every, rhythm(&slots, every)?)))?;
    let recent: BTreeSet<i64> = items.iter().rev().take(3).map(|h| h.amount).collect();
    let last = items.pop()?;
    let name = without_dates(&last.summary);
    Some(Recurring { key, name, last, steady: recent.len() == 1, day, every, start: *came.first()?, came })
}

/// 月末と月初は近いとみなして、日にちの差を出す
fn apart(a: u8, b: u8) -> i64 {
    let days = i64::from(a.abs_diff(b));
    days.min((30 - days).max(0))
}

/// ほかの日にちに一番近い日にち
fn usual_day(items: &[Happened]) -> Option<u8> {
    let days = || items.iter().map(|h| h.date.day());
    days().min_by_key(|a| days().map(|b| apart(*a, b)).sum::<i64>())
}

/// 何月の分か。いつもの日が一番近い月にするので、月末の分が翌月の初めにずれてもよい
pub(super) fn slot(h: &Happened, day: u8) -> Option<Month> {
    let gap = |m: &Month| m.day(day).ok().map(|d| (d.number() - h.date.number()).abs());
    let month = Month::of(h.date);
    [month, month.plus(-1), month.plus(1)].into_iter().filter(|m| gap(m).is_some()).min_by_key(gap)
}

/// `every` か月ごとに来ているなら、来た月を返す
fn rhythm(slots: &[Month], every: i32) -> Option<BTreeSet<Month>> {
    let first = *slots.first()?;
    let phase = |m: Month| m.since(first).rem_euclid(every);
    let usual = (0..every).max_by_key(|p| (slots.iter().filter(|m| phase(**m) == *p).count(), -p))?;
    let mut came: BTreeSet<Month> = slots.iter().copied().filter(|m| phase(*m) == usual).collect();
    let on_time = slots.iter().filter(|m| phase(**m) == usual).count();
    if on_time * 4 < slots.len() * 3 || came.len() < if every == 12 { 2 } else { 3 } {
        return None;
    }
    // 余っているものは、隣の月が空いていれば、その分とみなす
    let start = *came.first()?;
    let mut seen = BTreeSet::new();
    for m in slots.iter().filter(|m| phase(**m) != usual || !seen.insert(**m)) {
        let mut beside = [m.plus(-1), m.plus(1)].into_iter();
        if let Some(m) = beside.find(|m| *m > start && phase(*m) == usual && !came.contains(m)) {
            came.insert(m);
        }
    }
    let expected = came.last()?.since(start) / every + 1;
    (came.len() * 3 >= expected as usize * 2).then_some(came)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MonthState, Watch};

    /// `年/月/日` を並べて1つの支払いを作り、2027年の12か月を記号で見る。`o`=来た `x`=抜け `.`=来ない
    fn look(dates: &[(u16, u8, u8)], today: (u16, u8, u8)) -> Option<String> {
        let date = |(y, m, d)| crate::Date::new(y, m, d).unwrap();
        let item = |d: &(u16, u8, u8)| Happened {
            date: date(*d),
            summary: format!("水道代 {}月分", d.1),
            partner: String::new(),
            debits: vec![1],
            credits: vec![2],
            amount: i64::from(d.0) + i64::from(d.1),
        };
        let found = find_recurring(dates.iter().map(item).collect());
        assert!(found.len() <= 1);
        let found = found.into_iter().next()?;
        assert_eq!((found.name.as_str(), found.steady), ("水道代", false));
        let sign = |m| match found.state(Month::new(2027, m).unwrap(), date(today), &Watch::default()).unwrap() {
            MonthState::Came => 'o',
            MonthState::Missing => 'x',
            _ => '.',
        };
        Some((1..=12).map(sign).collect())
    }
    fn year(days: &[(u8, u8)]) -> Option<String> {
        let dates: Vec<_> = days.iter().map(|(m, d)| (2027, *m, *d)).collect();
        look(&dates, (2028, 2, 1))
    }

    #[test]
    fn finds_the_gap_in_each_rhythm() {
        let monthly = [(1, 27), (2, 26), (3, 29), (5, 27), (6, 28)];
        assert_eq!(year(&monthly).unwrap(), "oooxooxxxxxx");
        // 2か月ごと。6月の分だけ7月に入っていても、抜けにしない
        assert_eq!(year(&[(2, 10), (4, 12), (7, 9), (8, 10), (12, 10)]).unwrap(), ".o.o.o.o.x.o");
        assert_eq!(year(&[(1, 5), (4, 5), (7, 5)]).unwrap(), "o..o..o..x..");
        // 年1回は、前の年までの帳簿から見つける
        assert_eq!(look(&[(2025, 5, 30), (2026, 5, 31)], (2027, 7, 1)).unwrap(), "....x.......");
        assert_eq!(look(&[(2026, 5, 31)], (2027, 7, 1)), None);
    }

    #[test]
    fn month_ends_may_slip_into_the_next_month() {
        assert_eq!(year(&[(1, 31), (3, 1), (3, 31), (4, 30), (6, 1), (6, 30)]).unwrap(), "ooooooxxxxxx");
        // 5月の分を、6月にまとめて払った
        assert_eq!(year(&[(3, 27), (4, 27), (6, 25), (6, 27), (7, 27)]).unwrap(), "..oooooxxxxx");
    }

    #[test]
    fn irregular_things_are_left_out() {
        assert_eq!(year(&[(1, 27), (2, 27)]), None);
        assert_eq!(year(&[(5, 2), (5, 20), (6, 10), (6, 10), (7, 3)]), None); // SUICA
        assert_eq!(year(&[(1, 5), (2, 5), (3, 5), (8, 5), (12, 5)]), None);
        assert_eq!(year(&[(1, 1), (2, 12), (3, 22), (4, 5)]), None);
    }

    #[test]
    fn months_to_come_are_not_missing() {
        let dates = [(2027, 1, 27), (2027, 2, 27), (2027, 3, 27)];
        assert_eq!(look(&dates, (2027, 5, 4)).unwrap(), "ooo.........");
        assert_eq!(look(&dates, (2027, 5, 5)).unwrap(), "ooox........");
    }
}
