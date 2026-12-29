use crate::sqlite::{SqliteLedger, storage};
use application::{ChatSummary, ChatsQueryService};
use domain::Result;

impl ChatsQueryService for SqliteLedger {
    fn chats(&self, year: u16) -> Result<Vec<ChatSummary>> {
        let sql = "
            SELECT c.id, c.title, date(max(m.created_at), 'localtime'),
                   (SELECT count(*) FROM drafts d WHERE d.status='pending' AND d.change_set_id IN
                     (SELECT change_set_id FROM chat_messages WHERE chat_id = c.id))
              FROM chats c JOIN chat_messages m ON m.chat_id = c.id WHERE c.year = ?
             GROUP BY c.id ORDER BY max(m.created_at) DESC, c.id DESC";
        self.db
            .prepare_cached(sql)
            .and_then(|mut st| {
                st.query_map([year], |r| {
                    let waiting = r.get::<_, i64>(3)? as usize;
                    Ok(ChatSummary { id: r.get(0)?, title: r.get(1)?, date: r.get(2)?, waiting })
                })?
                .collect()
            })
            .map_err(storage)
    }
}
