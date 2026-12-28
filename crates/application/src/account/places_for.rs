use crate::{Kind, Ledger, Place, Result};

impl Ledger {
    /// 自分で足した科目を載せられる場所。最初の1つが、ほかに当てはまらないときの場所
    pub fn places_for(&self, kind: Kind) -> Result<Vec<Place>> {
        let accounts = self.repo.accounts()?;
        let mut places = self.repo.places()?;
        let fixed = |p: &Place| accounts.iter().any(|a| a.role.is_some() && a.place == p.id);
        let part = own_part(kind);
        // 用紙の行には、同じ分類の標準の科目が載る。収益に空欄はないので、売上に合計する
        let used = |p: &Place| accounts.iter().any(|a| !a.own && a.kind == kind && a.place == p.id);
        places.retain(|p| match kind {
            Kind::Equity => false,
            Kind::Revenue => p.name.as_deref() == Some(SALES),
            _ if p.name.is_none() => p.section.as_deref() == part,
            _ => used(p) && !fixed(p),
        });
        places.sort_by_key(|p| p.name.is_some());
        Ok(places)
    }
}

const SALES: &str = "売上(収入)金額";

/// 用紙に行がない科目を、自分の名前で載せる部分
fn own_part(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::Expense => Some("経費"),
        Kind::Asset => Some("資産の部"),
        Kind::Liability => Some("負債の部"),
        Kind::Revenue | Kind::Equity => None,
    }
}
