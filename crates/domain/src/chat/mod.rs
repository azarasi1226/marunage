//! チャット。AIに頼んだことと、その返事。
use crate::{Error, Result, Title, text::cut};

mod repository;
pub use repository::ChatRepository;

/// 題名に使う、最初の頼みごとの長さ
const TITLE: usize = 24;
/// 1回の頼みごとの長さ
const ASKED: usize = 10_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// 人が頼んだこと
    Asked(String),
    /// AIの返事
    Answered(String),
    /// AIが帳簿を読むなどした、作業の1つ
    Did { what: String, detail: String },
    /// AIが出した下書きのまとまりの番号
    Drafted(i64),
}

/// 1つのチャット。1つの年のもので、作ったり直したりできるのはその年だけ。言葉は足すだけで、直したり消したりしない
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chat {
    /// まだ保存していなければ0
    pub id: i64,
    pub year: u16,
    pub title: Title,
    pub messages: Vec<Message>,
}

impl Chat {
    /// 最初の頼みごとを、題名にする
    pub fn start(year: u16, text: &str) -> Result<Self> {
        let line = text.trim().lines().next().unwrap_or_default();
        let mut title = cut(line, TITLE);
        if line.chars().count() > TITLE {
            title.push('…');
        }
        let title = Title::read(&title)?.ok_or(Error::NothingAsked)?;
        let mut chat = Self { id: 0, year, title, messages: vec![] };
        chat.ask(text)?;
        Ok(chat)
    }

    pub fn ask(&mut self, text: &str) -> Result<()> {
        let text = text.trim();
        if text.is_empty() {
            return Err(Error::NothingAsked);
        }
        if text.chars().count() > ASKED {
            return Err(Error::TooLong("頼みごと", ASKED));
        }
        self.messages.push(Message::Asked(text.into()));
        Ok(())
    }

    /// AIの言葉や作業を足す。空の返事と、続けて同じ作業は足さない
    pub fn hear(&mut self, message: Message) {
        let blank = matches!(&message, Message::Answered(text) if text.trim().is_empty());
        if !blank && self.messages.last() != Some(&message) {
            self.messages.push(message);
        }
    }

    pub fn rename(&mut self, title: &str) -> Result<()> {
        self.title = Title::new(title)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_request_becomes_the_title() {
        assert_eq!(Chat::start(2027, " \n"), Err(Error::NothingAsked));
        assert_eq!(Chat::start(2027, " ガス代を入れて\n12月分").unwrap().title.as_str(), "ガス代を入れて");
        assert_eq!(Chat::start(2027, &"あ".repeat(25)).unwrap().title.as_str(), "あ".repeat(24) + "…");
        assert_eq!(Chat::start(2027, &"あ".repeat(10_001)), Err(Error::TooLong("頼みごと", 10_000)));
    }

    #[test]
    fn blank_answers_and_repeated_work_are_not_kept() {
        let mut chat = Chat::start(2027, "a").unwrap();
        let did = Message::Did { what: "仕訳を検索".into(), detail: "ガス".into() };
        for m in [did.clone(), did.clone(), Message::Answered(" ".into()), Message::Drafted(3), did.clone()] {
            chat.hear(m);
        }
        assert_eq!(chat.messages[1..], [did.clone(), Message::Drafted(3), did]);
    }
}
