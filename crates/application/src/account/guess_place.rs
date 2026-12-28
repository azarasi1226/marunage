use crate::{Error, Kind, Ledger, Place, Result};

impl Ledger {
    /// 名前から見当を付けた、決算書の場所
    pub fn guess_place(&self, kind: Kind, name: &str) -> Result<Place> {
        let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
        let line = match kind {
            Kind::Expense if has(&["仕入"]) => Some("仕入金額"),
            Kind::Asset if has(&["銀行", "預金", "信金", "口座"]) => Some("その他の預金"),
            Kind::Liability if has(&["カード", "未払"]) => Some("未払金"),
            Kind::Liability if has(&["ローン", "借入"]) => Some("借入金"),
            _ => None,
        };
        let mut places = self.places_for(kind)?;
        let at = places.iter().position(|p| line.is_some() && p.name.as_deref() == line).unwrap_or(0);
        if places.is_empty() { Err(Error::FixedAccount) } else { Ok(places.swap_remove(at)) }
    }
}
