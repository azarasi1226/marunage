#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statement {
    /// 損益計算書
    Profit,
    /// 貸借対照表
    Balance,
}

/// 決算書の行。科目は必ずどれか1つに載る
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub id: i64,
    pub statement: Statement,
    /// 用紙の部分。経費、資産の部など。どの部分にも入らない行なら `None`
    pub section: Option<String>,
    /// 用紙の行の名前。`None` なら、科目の名前のまま載せる
    pub name: Option<String>,
}
