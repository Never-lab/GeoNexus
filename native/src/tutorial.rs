//! Playable first-month guided tutorial (`#91`, `#221`): starts with the goal
//! overview (scenario, promises, election date, three ways to lose), walks
//! through three real player actions (budget, energy, Parliament), and closes
//! with how to read a monthly cycle.

use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TutorialStep {
    Overview,
    Budget,
    Energy,
    Parliament,
    MonthlyRead,
    Complete,
}

impl TutorialStep {
    pub fn title(self) -> &'static str {
        match self {
            Self::Overview => "1/5 · Scopo e rischi",
            Self::Budget => "2/5 · Scelta di bilancio",
            Self::Energy => "3/5 · Scelta energetica",
            Self::Parliament => "4/5 · Voto in Parlamento",
            Self::MonthlyRead => "5/5 · Leggere il mese",
            Self::Complete => "Primo mese completato",
        }
    }

    pub fn instruction(self) -> &'static str {
        match self {
            Self::Overview => {
                "Ecco come si vince e come si perde prima di iniziare il mandato."
            }
            Self::Budget => {
                "Apri Economia e valuta o conferma una manovra fiscale per gestire cassa e debito."
            }
            Self::Energy => {
                "Apri Energia e verifica la copertura della rete o avvia la costruzione di un impianto."
            }
            Self::Parliament => {
                "Apri Politica → Leggi e porta una proposta al voto dell'Aula."
            }
            Self::MonthlyRead => {
                "Controlla la barra in alto (cassa, spread, scadenze) e la scheda Stato → «Perché è cambiato» a fine mese."
            }
            Self::Complete => {
                "Hai completato la guida del primo mese. L’obiettivo resta sempre in alto a un clic."
            }
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct TutorialState {
    pub skipped: bool,
    pub overview_done: bool,
    pub budget_done: bool,
    pub energy_done: bool,
    pub parliament_done: bool,
    pub monthly_read_done: bool,
    /// Simulation seed this tutorial run belongs to, so a fresh game resets it (#221).
    pub bound_seed: u64,
}

impl TutorialState {
    pub fn current_step(&self) -> TutorialStep {
        if !self.overview_done {
            TutorialStep::Overview
        } else if !self.budget_done {
            TutorialStep::Budget
        } else if !self.energy_done {
            TutorialStep::Energy
        } else if !self.parliament_done {
            TutorialStep::Parliament
        } else if !self.monthly_read_done {
            TutorialStep::MonthlyRead
        } else {
            TutorialStep::Complete
        }
    }

    pub fn is_active(&self) -> bool {
        !self.skipped && self.current_step() != TutorialStep::Complete
    }

    pub fn mark_overview_done(&mut self) {
        self.overview_done = true;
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

    pub fn mark_monthly_read_done(&mut self) {
        self.monthly_read_done = true;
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

    /// Configure the tutorial for a freshly started game (`#221`).
    pub fn reset_for_new_game(&mut self, show_tutorial: bool) {
        *self = Self::default();
        if !show_tutorial {
            self.skipped = true;
        }
    }

    /// Reset when a new game starts (day 0 with a different simulation seed).
    pub fn sync_for_run(&mut self, day: u32, run_seed: u64, show_tutorial: bool) {
        if day == 0 && self.bound_seed != run_seed {
            self.reset_for_new_game(show_tutorial);
            self.bound_seed = run_seed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tutorial_progresses_skips_and_resumes() {
        let mut tut = TutorialState::default();
        assert!(tut.is_active());
        assert_eq!(tut.current_step(), TutorialStep::Overview);

        tut.skip();
        assert!(!tut.is_active());
        tut.resume();
        assert!(tut.is_active());

        tut.mark_overview_done();
        assert_eq!(tut.current_step(), TutorialStep::Budget);
        tut.mark_budget_done();
        assert_eq!(tut.current_step(), TutorialStep::Energy);
        tut.mark_energy_done();
        assert_eq!(tut.current_step(), TutorialStep::Parliament);
        tut.mark_parliament_done();
        assert_eq!(tut.current_step(), TutorialStep::MonthlyRead);
        tut.mark_monthly_read_done();
        assert_eq!(tut.current_step(), TutorialStep::Complete);
        assert!(!tut.is_active());

        tut.reset();
        assert!(tut.is_active());
        assert_eq!(tut.current_step(), TutorialStep::Overview);

        tut.reset_for_new_game(false);
        assert!(!tut.is_active());
        assert!(tut.skipped);
        tut.reset_for_new_game(true);
        assert!(tut.is_active());
        assert!(!tut.skipped);
    }
}
