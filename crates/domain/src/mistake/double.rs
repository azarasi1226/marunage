use super::{Booked, Distinct};
use crate::{AccountId, Date, RecurringKey};
use std::collections::BTreeMap;

/// 同じものを2回以上入れたかもしれない仕訳。必ず2件以上
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Double {
    pub entries: Vec<Booked>,
}

/// 日付、金額、科目が同じ仕訳を探す。摘要は、書き方が違うことがあるので見ない
pub fn find_doubles(booked: &[Booked], distinct: &Distinct) -> Vec<Double> {
    alike(booked, |a, b| {
        // 1つの明細に並ぶものは、本当に2回ある
        let listed = a.set.is_some() && a.set == b.set;
        let apart = a.apart.contains(&b.no) || b.apart.contains(&a.no);
        !listed && !apart && !distinct.has_entries(a.no, b.no)
    })
}

/// 日付、金額、科目が同じ仕訳のうち、`same` に合う相手がいるものをまとめる
pub(super) fn alike(booked: &[Booked], same: impl Fn(&Booked, &Booked) -> bool) -> Vec<Double> {
    let mut groups = BTreeMap::<(Date, i64, Vec<AccountId>, Vec<AccountId>), Vec<&Booked>>::new();
    for b in booked {
        if let Some(RecurringKey { debits, credits, .. }) = RecurringKey::of(&b.item) {
            groups.entry((b.item.date, b.item.amount, debits, credits)).or_default().push(b);
        }
    }
    let read = |group: Vec<&Booked>| {
        let hit = |a: &&&Booked| group.iter().any(|b| a.no != b.no && same(a, b));
        let entries: Vec<Booked> = group.iter().filter(hit).map(|b| (*b).clone()).collect();
        (!entries.is_empty()).then_some(Double { entries })
    };
    groups.into_values().filter_map(read).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Happened;
    use crate::ids::sample::{account, no};

    fn booked(n: i64, day: u8, summary: &str, amount: i64) -> Booked {
        let date = Date::new(2027, 5, day).unwrap();
        let (debits, credits, partner) = (vec![account(1)], vec![account(2)], String::new());
        let item = Happened { date, summary: summary.into(), partner, debits, credits, amount };
        Booked { no: no(n), rev: crate::Rev::FIRST, item, set: None, apart: vec![] }
    }
    fn find(all: &[Booked], distinct: &Distinct) -> Vec<Vec<i64>> {
        find_doubles(all, distinct).iter().map(|d| d.entries.iter().map(|b| b.no.get()).collect()).collect()
    }

    #[test]
    fn finds_the_same_payment_entered_twice() {
        let mut all = vec![
            booked(1, 14, "東京ガス", 4902),
            booked(2, 14, "ガス代", 4902),
            booked(3, 15, "ガス代", 4902),
            booked(4, 14, "ガス代", 4903),
        ];
        let mut distinct = Distinct::default();
        assert_eq!(find(&all, &distinct), [[1, 2]]);
        all.push(booked(5, 14, "ガス代", 4902));
        let found = find_doubles(&all, &distinct);
        assert_eq!(find(&all, &distinct), [[1, 2, 5]]);
        distinct.keep_double(&found[0], true);
        assert!(find(&all, &distinct).is_empty());
        assert_eq!(distinct.doubles(&all), found);
        // あとから増えたものは、また知らせる
        all.push(booked(6, 14, "ガス代", 4902));
        assert_eq!(find(&all, &distinct), [[1, 2, 5, 6]]);
        all.pop();
        distinct.keep_double(&found[0], false);
        assert_eq!(distinct, Distinct::default());
    }

    #[test]
    fn rows_of_one_statement_are_not_doubles() {
        let mut all = [booked(1, 14, "電車", 200), booked(2, 14, "電車", 200)];
        all.iter_mut().for_each(|b| b.set = Some(7));
        assert!(find(&all, &Distinct::default()).is_empty());
        all[1].set = Some(8);
        assert_eq!(find(&all, &Distinct::default()), [[1, 2]]);
        // 別だと決めた相手とだけ、比べない
        all[1].apart = vec![no(1)];
        assert!(find(&all, &Distinct::default()).is_empty());
        all[1].apart = vec![no(3)];
        assert_eq!(find(&all, &Distinct::default()), [[1, 2]]);
    }
}
