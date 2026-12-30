use crate::{Message, Result};
use std::sync::atomic::AtomicBool;

/// AIに渡す文章
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// 守ってもらうこと
    pub guide: String,
    pub text: String,
    /// 帳簿を読み、案を出す道具を使わせるなら、案を出してよい年
    pub books: Option<u16>,
    /// 一緒に見せる画像
    pub paper: Option<Paper>,
}

/// 領収書の画像かPDF
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paper {
    pub kind: PaperKind,
    pub data: Vec<u8>,
}

/// ファイルの形式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaperKind {
    /// 画像。PNGなども、JPEGに直してから渡す
    Jpeg,
    /// PDF
    Pdf,
}

/// AIから届くもの
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    /// 返事の続き。書き終わると、全文が [`Message::Answered`] で届く
    More(String),
    /// 書き終わった返事や、AIがした作業
    Message(Message),
}

/// AIを使える状態か
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiState {
    /// 使える
    Ready,
    /// 入っているが、ログインしていない
    LoggedOut,
    /// 見つからない
    Missing,
}

/// このPCで動くAI
pub trait Ai: Send + Sync {
    /// 下書きを作ったAIの名前として残る
    fn name(&self) -> &str;
    /// 使えるか。時間がかかることがある
    fn check(&self) -> AiState;
    /// 返事が終わるまで待つ。`stop` が立ったら、途中でやめる
    fn ask(&self, prompt: &Prompt, stop: &AtomicBool, hear: &mut dyn FnMut(Heard)) -> Result<()>;
}
