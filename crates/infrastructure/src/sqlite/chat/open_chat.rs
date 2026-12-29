use super::read;
use crate::sqlite::{SqliteLedger, storage};
use application::{ChatQueryService, ChatView, DraftedView};
use domain::Result;

impl ChatQueryService for SqliteLedger {
    fn chat(&self, id: i64) -> Result<ChatView> {
        let chat = read(&self.db, id)?;
        let sql = "
            SELECT s.id, s.title, (SELECT count(*) FROM drafts d WHERE d.change_set_id = s.id AND d.status='pending')
              FROM change_sets s WHERE s.id IN (SELECT change_set_id FROM chat_messages WHERE chat_id=?)";
        let drafted = self
            .db
            .prepare_cached(sql)
            .and_then(|mut st| {
                st.query_map([id], |r| {
                    Ok(DraftedView { set: r.get(0)?, title: r.get(1)?, waiting: r.get::<_, i64>(2)? as usize })
                })?
                .collect()
            })
            .map_err(storage)?;
        Ok(ChatView { title: chat.title.to_string(), messages: chat.messages, drafted })
    }
}
