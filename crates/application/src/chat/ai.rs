use crate::{Message, Result};
use std::sync::atomic::AtomicBool;

/// AIに渡す文章
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// 守ってもらうこと
    pub guide: String,
    pub text: String,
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
    /// 使えるか。探すのに時間がかかることがある
    fn find(&self) -> bool;
    /// 返事が終わるまで待つ。`stop` が立ったら、途中でやめる
    fn ask(&self, prompt: &Prompt, stop: &AtomicBool, hear: &mut dyn FnMut(Heard)) -> Result<()>;
}
