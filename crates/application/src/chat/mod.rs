//! チャット。このPCにあるAIに頼み、返事を残す。
//! AIは、読むことと案を出すことだけができる [`crate::Assistant`] を使う。
mod ai;
mod ask_ai;
mod chats;
mod hear_ai;
mod open_chat;
mod remove_chat;
mod rename_chat;
pub use ai::{Ai, AiState, Heard, Paper, PaperKind, Prompt};
pub(crate) use ask_ai::ask_ai;
pub(crate) use chats::chats;
pub use chats::{ChatSummary, ChatsQueryService};
pub(crate) use hear_ai::hear_ai;
pub(crate) use open_chat::open_chat;
pub use open_chat::{ChatQueryService, ChatView, DraftedView};
pub(crate) use remove_chat::remove_chat;
pub(crate) use rename_chat::rename_chat;
