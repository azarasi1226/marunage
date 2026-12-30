//! 使うAIの選択。会計の決まりではないので、domainには置かない。
use crate::Result;

mod saved_ai;
mod set_ai;
pub(crate) use saved_ai::saved_ai;
pub(crate) use set_ai::set_ai;

/// 使うAI
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChosenAi {
    /// 使わない
    Off,
    /// Claude。まだ選んでいないときも、見つかれば使う
    #[default]
    Claude,
}

pub trait ChosenAiRepository {
    /// まだ選んでいなければ `None`
    fn chosen_ai(&self) -> Result<Option<ChosenAi>>;
    fn set_chosen_ai(&mut self, ai: ChosenAi) -> Result<()>;
}
