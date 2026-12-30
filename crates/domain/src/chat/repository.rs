use super::Chat;
use crate::Result;

pub trait ChatRepository {
    fn find_chat(&self, id: i64) -> Result<Chat>;
    /// 新しいものは足し、あるものは題名と、増えた言葉だけを保存する。番号を返す
    fn save_chat(&mut self, chat: &Chat) -> Result<i64>;
    /// 言葉も一緒に消す。出した下書きは残す
    fn delete_chat(&mut self, id: i64) -> Result<()>;
}
