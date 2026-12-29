//! チャット。AIに頼んだことと、その返事。
mod aggregate;
mod message;
mod repository;

pub use aggregate::Chat;
pub use message::Message;
pub use repository::ChatRepository;
