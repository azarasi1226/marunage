use crate::Month;
use std::collections::BTreeSet;

/// 決まって来るものについて、人が決めたこと
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Watch {
    /// 来なかった月
    pub skipped: BTreeSet<Month>,
    /// この月から後は見張らない
    pub stopped: Option<Month>,
}

impl Watch {
    /// その月になければ、抜けとして知らせるか
    pub fn expects(&self, month: Month) -> bool {
        !self.skipped.contains(&month) && self.stopped.is_none_or(|from| month < from)
    }

    pub fn skip(&mut self, month: Month) {
        self.skipped.insert(month);
    }

    /// `from` から後を見張らない
    pub fn stop(&mut self, from: Month) {
        self.stopped = Some(self.stopped.map_or(from, |m| m.min(from)));
    }

    /// `month` を、また抜けとして知らせる
    pub fn resume(&mut self, month: Month) {
        self.skipped.remove(&month);
        if self.stopped.is_some_and(|from| from <= month) {
            self.stopped = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_can_be_taken_back() {
        let month = |n| Month::new(2027, n).unwrap();
        let expected = |w: &Watch| (1..=12).filter(|n| w.expects(month(*n))).collect::<Vec<_>>();
        let mut w = Watch::default();
        w.skip(month(3));
        w.stop(month(6));
        w.stop(month(9));
        assert_eq!(expected(&w), [1, 2, 4, 5]);
        w.resume(month(3));
        assert_eq!(expected(&w), [1, 2, 3, 4, 5]);
        w.resume(month(7));
        assert_eq!(expected(&w).len(), 12);
    }
}
