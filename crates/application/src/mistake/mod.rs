//! 表記ゆれと二重登録。
mod align_typo;
mod keep_double;
mod keep_typo;
mod mistakes;
mod undo_align;
pub(crate) use align_typo::align_typo;
pub(crate) use keep_double::keep_double;
pub(crate) use keep_typo::keep_typo;
pub(crate) use mistakes::mistakes;
pub use mistakes::{BookedQueryService, DoubleView, Mistakes, TypoView};
pub(crate) use undo_align::undo_align;
