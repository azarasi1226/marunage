use crate::{ChosenAi, ChosenAiRepository, Result};

/// 選んだAI。まだ選んでいなければ、はじめのAI
pub fn saved_ai(ais: &dyn ChosenAiRepository) -> Result<ChosenAi> {
    Ok(ais.chosen_ai()?.unwrap_or_default())
}
