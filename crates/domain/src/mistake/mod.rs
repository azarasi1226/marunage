//! 入力のミスかもしれないもの。表記ゆれと、二重登録。
mod booked;
mod distinct;
mod double;
mod repository;
mod typo;

pub use booked::Booked;
pub use distinct::Distinct;
pub use double::{Double, find_doubles};
pub use repository::DistinctRepository;
pub use typo::{Typo, find_typos};
