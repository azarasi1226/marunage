//! チャット。
use crate::sqlite::{broken, storage};
use domain::{Chat, Error, Message, Result, Title};
use rusqlite::{Connection, OptionalExtension};

mod chats;
mod open_chat;
mod repository;

fn read(db: &Connection, id: i64) -> Result<Chat> {
    let sql = "SELECT year, title FROM chats WHERE id=?";
    let found = db
        .query_row(sql, [id], |r| {
            let title = Title::cut(&r.get::<_, String>(1)?).ok_or_else(|| broken(Error::EmptyTitle))?;
            Ok((r.get(0)?, title))
        })
        .optional()
        .map_err(storage)?;
    let (year, title) = found.ok_or(Error::Conflict)?;
    let messages = db
        .prepare_cached("SELECT kind, text, detail, change_set_id FROM chat_messages WHERE chat_id=? ORDER BY no")
        .and_then(|mut st| {
            st.query_map([id], |r| {
                Ok(match r.get_ref(0)?.as_str()? {
                    "asked" => Message::Asked(r.get(1)?),
                    "answered" => Message::Answered(r.get(1)?),
                    "did" => Message::Did { what: r.get(1)?, detail: r.get(2)? },
                    _ => Message::Drafted(r.get(3)?),
                })
            })?
            .collect()
        })
        .map_err(storage)?;
    Ok(Chat { id, year, title, messages })
}
