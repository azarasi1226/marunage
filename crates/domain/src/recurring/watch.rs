use crate::Month;
use std::collections::BTreeSet;

/// 決まって来るものについて、人が決めたこと
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Watch {
    /// 来なかった月
    pub skipped: BTreeSet<Month>,
    /// 行ごと出さないか
    pub hidden: bool,
}

impl Watch {
    /// `skip` ならその月は来なかったことにし、そうでなければ取り消す
    pub fn skip(&mut self, month: Month, skip: bool) {
        if skip {
            self.skipped.insert(month)
        } else {
            self.skipped.remove(&month)
        };
    }
}
