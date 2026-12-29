/// 取り込んだものの種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    /// 銀行やカードの明細
    Statement,
    /// 電気やガスなどの、料金の一覧
    Bill,
    /// 領収書かレシート
    Receipt,
}
