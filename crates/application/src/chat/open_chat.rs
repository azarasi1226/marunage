use crate::{Message, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatView {
    pub title: String,
    pub messages: Vec<Message>,
    pub drafted: Vec<DraftedView>,
}

/// チャットで出した、下書きのまとまりの今
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftedView {
    pub set: i64,
    pub title: String,
    /// 承認待ちの数
    pub waiting: usize,
}

pub trait ChatQueryService {
    fn chat(&self, id: i64) -> Result<ChatView>;
}

pub fn open_chat(query: &dyn ChatQueryService, id: i64) -> Result<ChatView> {
    query.chat(id)
}
