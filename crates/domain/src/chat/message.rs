/// チャットの言葉
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// 人が頼んだこと
    Asked(String),
    /// AIの返事
    Answered(String),
    /// AIが帳簿を読むなどした、作業の1つ
    Did { what: String, detail: String },
    /// AIが出した下書きのまとまりの番号
    Drafted(i64),
}
