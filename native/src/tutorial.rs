//! Playable first-month guided tutorial (`#91`): tracks three real player
//! actions (budget choice, energy choice, Parliament vote), skippable and
//! resumable from the State tab.

use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TutorialStep {
    Budget,
    Energy,
    Parliament,
    Complete,
}

impl TutorialStep {
    pub fn title(self) -> &'static str {
        match self {
            Self::Budget => "1/3 · Scelta di bilancio",
            Self::Energy => "2/3 · Scelta energetica",
            Self::Parliament => "3/3 · Voto in Parlamento",
            Self::Complete => "Primo mese completato",
        }
    }

    pub fn instruction(self) -> &'static str {
        match self {
            Self::Budget => {
                "Apri Economia e valuta o conferma una manovra fiscale per gestire cassa e debito."
            }
            Self::Energy => {
                "Apri Energia e verifica la copertura della rete o avvia la costruzione di un impianto."
            }
            Self::Parliament => {
                "Apri Politica → Leggi e porta una proposta al voto dell'Aula."
            }
            Self::Complete => {
                "Hai completato le tre azioni base di governo. Buon mandato!"
            }
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct TutorialState {
    pub skipped: bool,
    pub budget_done: bool,
    pub energy_done: bool,
    pub parliament_done: bool,
}

impl TutorialState {
    pub fn current_step(&self) -> TutorialStep {
        if !self.budget_done {
            TutorialStep::Budget
        } else if !self.energy_done {
            TutorialStep::Energy
        } else if !self.parliament_done {
            TutorialStep::Parliament
        } else {
            TutorialStep::Complete
        }
    }

    pub fn is_active(&self) -> bool {
        !self.skipped && self.current_step() != TutorialStep::Complete
    }

    pub fn mark_budget_done(&mut self) {
        self.budget_done = true;
    }

    pub fn mark_energy_done(&mut self) {
        self.energy_done = true;
    }

    pub fn mark_parliament_done(&mut self) {
        self.parliament_done = true;
    }

    pub fn skip(&mut self) {
        self.skipped = true;
    }

    pub fn resume(&mut self) {
        self.skipped = false;
    }

    #[cfg(test)]
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tutorial_progresses_skips_and_resumes() {
        let mut tut = TutorialState::default();
        assert!(tut.is_active());
        assert_eq!(tut.current_step(), TutorialStep::Budget);

        tut.skip();
        assert!(!tut.is_active());
        tut.resume();
        assert!(tut.is_active());

        tut.mark_budget_done();
        assert_eq!(tut.current_step(), TutorialStep::Energy);
        tut.mark_energy_done();
        assert_eq!(tut.current_step(), TutorialStep::Parliament);
        tut.mark_parliament_done();
        assert_eq!(tut.current_step(), TutorialStep::Complete);
        assert!(!tut.is_active());

        tut.reset();
        assert!(tut.is_active());
        assert_eq!(tut.current_step(), TutorialStep::Budget);
    }
}
