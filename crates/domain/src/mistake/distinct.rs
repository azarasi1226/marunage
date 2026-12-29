use super::{Booked, Double, Typo, double::alike};
use crate::{EntryNo, RecurringKey, text::without_dates};
use std::collections::BTreeSet;

/// 似ているが別のものだと、人が決めた組。どちらの組も、小さいほうを先に置く
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Distinct {
    /// 数字や記号を除いた摘要
    pub names: BTreeSet<(String, String)>,
    /// 仕訳の番号
    pub entries: BTreeSet<(EntryNo, EntryNo)>,
}

fn pair<T: Ord>(a: T, b: T) -> (T, T) {
    if a <= b { (a, b) } else { (b, a) }
}

impl Distinct {
    pub(super) fn has_names(&self, a: &str, b: &str) -> bool {
        self.names.contains(&pair(a.to_owned(), b.to_owned()))
    }

    pub(super) fn has_entries(&self, a: EntryNo, b: EntryNo) -> bool {
        self.entries.contains(&pair(a, b))
    }

    /// 別のものだと決めた摘要。帳簿にあれば、その書き方で返す
    pub fn typos(&self, booked: &[Booked]) -> Vec<Typo> {
        let written = |name: &String| {
            let last = booked.iter().rev().find(|b| RecurringKey::of(&b.item).is_some_and(|k| k.name == *name));
            last.map_or_else(|| name.clone(), |b| without_dates(&b.item.summary))
        };
        let read = |(a, b): &(String, String)| Typo { name: written(a), right: written(b), often: 0, entries: vec![] };
        self.names.iter().map(read).collect()
    }

    /// 別のものだと決めた仕訳のうち、今も日付、金額、科目が同じもの
    pub fn doubles(&self, booked: &[Booked]) -> Vec<Double> {
        alike(booked, |a, b| self.has_entries(a.no, b.no))
    }

    /// `keep` なら別のものにし、そうでなければ取り消す
    pub fn keep_typo(&mut self, typo: &Typo, keep: bool) {
        let (a, b) = typo.names();
        let pair = pair(a.to_owned(), b.to_owned());
        if keep {
            self.names.insert(pair)
        } else {
            self.names.remove(&pair)
        };
    }

    /// `keep` なら、どの2件も別のものにし、そうでなければ取り消す
    pub fn keep_double(&mut self, double: &Double, keep: bool) {
        for (i, a) in double.entries.iter().enumerate() {
            for b in &double.entries[i + 1..] {
                let pair = pair(a.no, b.no);
                if keep {
                    self.entries.insert(pair)
                } else {
                    self.entries.remove(&pair)
                };
            }
        }
    }
}
