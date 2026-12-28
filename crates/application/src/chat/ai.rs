use crate::{Message, Result};
use std::sync::atomic::AtomicBool;

/// AIに渡す文章
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// 守ってもらうこと
    pub guide: String,
    pub text: String,
    /// 帳簿を読み、案を出す道具を使わせるか
    pub books: bool,
}

/// AIから届くもの
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    /// 返事の続き。書き終わると、全文が [`Message::Answered`] で届く
    More(String),
    Message(Message),
}

/// このPCで動くAI
pub trait Ai: Send + Sync {
    /// 下書きを作ったAIの名前として残る
    fn name(&self) -> &str;
    /// 使えるか。探すのに時間がかかることがある
    fn find(&self) -> bool;
    /// 返事が終わるまで待つ。`stop` が立ったら、途中でやめる
    fn ask(&self, prompt: &Prompt, stop: &AtomicBool, hear: &mut dyn FnMut(Heard)) -> Result<()>;
}
