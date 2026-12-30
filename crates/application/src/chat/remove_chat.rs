use crate::{ChatRepository, Result};

/// 会話だけを消す。出した下書きは、承認待ちに残る
pub fn remove_chat(chats: &mut dyn ChatRepository, chat: i64) -> Result<()> {
    chats.delete_chat(chat)
}
