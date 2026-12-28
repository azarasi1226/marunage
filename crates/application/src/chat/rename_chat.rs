use crate::{ChatRepository, Result};

pub fn rename_chat(chats: &mut dyn ChatRepository, chat: i64, title: &str) -> Result<()> {
    let mut chat = chats.find_chat(chat)?;
    chat.rename(title)?;
    chats.save_chat(&chat).map(|_| ())
}
