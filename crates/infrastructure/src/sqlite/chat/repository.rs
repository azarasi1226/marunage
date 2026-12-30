use super::read;
use crate::sqlite::{SqliteLedger, storage};
use domain::{Chat, ChatRepository, Error, Message, Result};
use rusqlite::params;

impl ChatRepository for SqliteLedger {
    fn find_chat(&self, id: i64) -> Result<Chat> {
        read(&self.db, id)
    }

    fn save_chat(&mut self, chat: &Chat) -> Result<i64> {
        let tx = self.begin()?;
        let mut kept = 0;
        let id = if chat.id == 0 {
            tx.execute("INSERT INTO chats (year, title) VALUES (?,?)", params![chat.year, chat.title.as_str()])
                .map_err(storage)?;
            tx.last_insert_rowid()
        } else {
            let old = read(&tx, chat.id)?;
            // 取り出したあとに、ほかで言葉が足されていないか
            if !chat.messages.starts_with(&old.messages) {
                return Err(Error::Conflict);
            }
            kept = old.messages.len();
            tx.execute("UPDATE chats SET title=? WHERE id=?", params![chat.title.as_str(), chat.id])
                .map_err(storage)?;
            chat.id
        };
        for (i, m) in chat.messages.iter().enumerate().skip(kept) {
            let (kind, text, detail, set) = match m {
                Message::Asked(text) => ("asked", &text[..], "", None),
                Message::Answered(text) => ("answered", &text[..], "", None),
                Message::Did { what, detail } => ("did", &what[..], &detail[..], None),
                Message::Drafted(set) => ("drafted", "", "", Some(set)),
            };
            let sql = "INSERT INTO chat_messages (chat_id, no, kind, text, detail, change_set_id) VALUES (?,?,?,?,?,?)";
            tx.execute(sql, params![id, i as i64 + 1, kind, text, detail, set]).map_err(storage)?;
        }
        tx.commit().map_err(storage)?;
        Ok(id)
    }

    fn delete_chat(&mut self, id: i64) -> Result<()> {
        let tx = self.begin()?;
        tx.execute("DELETE FROM chat_messages WHERE chat_id=?", [id]).map_err(storage)?;
        if tx.execute("DELETE FROM chats WHERE id=?", [id]).map_err(storage)? == 0 {
            return Err(Error::Conflict);
        }
        tx.commit().map_err(storage)
    }
}
