//! 年の締め。
use crate::Result;
use domain::Balances;

mod close;
mod closed_through;
mod closing_changes;
mod next_to_close;
mod reopen;
pub use closing_changes::Change;

pub trait ClosingRepository {
    /// 締めている一番新しい年。それより前の年も、すべて締めた扱いになる
    fn closed_through(&self) -> Result<Option<u16>>;
    /// その年を最後に締めたときの、翌年に移す残高。締めを外したあとも残る
    fn last_closing(&self, year: u16) -> Result<Option<Balances>>;
    fn close(&mut self, year: u16, next: &Balances) -> Result<()>;
    /// その年から後の締めを全部外し、外した年を返す
    fn reopen(&mut self, from: u16) -> Result<Vec<u16>>;
}
