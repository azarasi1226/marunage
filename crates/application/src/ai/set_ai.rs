use crate::{ChosenAi, ChosenAiRepository, Result};

pub fn set_ai(ais: &mut dyn ChosenAiRepository, ai: ChosenAi) -> Result<()> {
    ais.set_chosen_ai(ai)
}
