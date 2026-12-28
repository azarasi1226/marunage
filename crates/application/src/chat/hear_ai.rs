use crate::{ChatRepository, Message, Result};

/// AIの返事や作業を残す
pub fn hear_ai(chats: &mut dyn ChatRepository, chat: i64, message: Message) -> Result<()> {
    let mut chat = chats.find_chat(chat)?;
    chat.hear(message);
    chats.save_chat(&chat).map(|_| ())
}
