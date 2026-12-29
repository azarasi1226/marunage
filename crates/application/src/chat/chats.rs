use crate::Result;

/// 履歴の1行
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatSummary {
    pub id: i64,
    pub title: String,
    /// 最後にやり取りした日
    pub date: String,
    /// 出した下書きのうち、承認待ちの数
    pub waiting: usize,
}

pub trait ChatsQueryService {
    fn chats(&self, year: u16) -> Result<Vec<ChatSummary>>;
}

/// その年のチャット。最後にやり取りしたのが新しい順
pub fn chats(query: &dyn ChatsQueryService, year: u16) -> Result<Vec<ChatSummary>> {
    query.chats(year)
}
