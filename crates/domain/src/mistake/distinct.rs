use super::{Double, Typo};
use std::collections::BTreeSet;

/// 似ているが別のものだと、人が決めた組。どちらの組も、小さいほうを先に置く
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Distinct {
    /// 数字や記号を除いた摘要
    pub names: BTreeSet<(String, String)>,
    /// 仕訳の番号
    pub entries: BTreeSet<(i64, i64)>,
}

fn pair<T: Ord>(a: T, b: T) -> (T, T) {
    if a <= b { (a, b) } else { (b, a) }
}

impl Distinct {
    pub(super) fn has_names(&self, a: &str, b: &str) -> bool {
        self.names.contains(&pair(a.to_owned(), b.to_owned()))
    }

    pub(super) fn has_entries(&self, a: i64, b: i64) -> bool {
        self.entries.contains(&pair(a, b))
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
