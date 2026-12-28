use crate::Result;
use domain::Balances;

/// 集計して読むだけの約束
pub trait ReportRepository {
    /// その年の、科目ごとの「借方 − 貸方」。使い始めの残高は含めない
    fn totals(&self, year: u16) -> Result<Balances>;
    /// 一番古い仕訳の年。使い始めの残高は含めない
    fn first_year(&self) -> Result<Option<u16>>;
}
