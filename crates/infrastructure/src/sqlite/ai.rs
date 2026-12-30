//! 使うAIの選択。
use super::SqliteLedger;
use application::{ChosenAi, ChosenAiRepository, Result};

const AIS: [(ChosenAi, &str); 2] = [(ChosenAi::Off, "off"), (ChosenAi::Claude, "claude")];

impl ChosenAiRepository for SqliteLedger {
    fn chosen_ai(&self) -> Result<Option<ChosenAi>> {
        let value = self.preference("ai")?;
        Ok(AIS.iter().find(|(_, name)| Some(*name) == value.as_deref()).map(|(ai, _)| *ai))
    }

    fn set_chosen_ai(&mut self, ai: ChosenAi) -> Result<()> {
        let (_, name) = AIS.iter().find(|(a, _)| *a == ai).unwrap_or(&AIS[0]);
        self.set_preference("ai", name)
    }
}
