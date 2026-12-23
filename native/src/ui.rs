use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::{
    countries::Nation,
    economy::NationEconomy,
    game::GameClock,
    picking::NationFocus,
    save::{read_save, save_path, write_save, NativeSave, SaveNotice},
};

pub struct NationUiPlugin;

impl Plugin for NationUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .init_resource::<GameClock>()
            .add_systems(EguiPrimaryContextPass, draw_nation_panel);
    }
}

fn draw_nation_panel(
    mut contexts: EguiContexts,
    mut clock: ResMut<GameClock>,
    focus: Res<NationFocus>,
    nations: Query<&Nation>,
    mut economies: Query<(&Nation, &mut NationEconomy)>,
    mut notice: ResMut<SaveNotice>,
) -> Result {
    let selected = focus.selected.and_then(|entity| nations.get(entity).ok());
    let selected_economy = focus
        .selected
        .and_then(|entity| economies.get(entity).ok().map(|(_, economy)| *economy));
    let hovered = focus.hovered.and_then(|entity| nations.get(entity).ok());

    egui::Window::new("GeoNexus")
        .default_pos([12.0, 12.0])
        .resizable(false)
        .show(contexts.ctx_mut()?, |ui| {
            ui.label(format!("{:04}-{:02}", clock.year, clock.month));
            match selected {
                Some(nation) => {
                    ui.label(format!("{} ({})", nation.name, nation.iso_num));
                    match selected_economy {
                        Some(economy) => {
                            ui.label(format!("PIL {:.2} mld $", economy.gdp_b));
                            ui.label(format!("Crescita {:.2}%", economy.gdp_growth_pct));
                            ui.label(format!("Inflazione {:.2}%", economy.inflation_pct));
                            ui.label(format!("Disoccupazione {:.2}%", economy.unemployment_pct));
                            ui.label(format!("Debito/PIL {:.2}%", economy.debt_to_gdp_pct));
                            ui.label(format!("Spread {:.2} pb", economy.spread_bps));
                            ui.label(format!("Cassa {:.2} mld $", economy.treasury_b));
                            ui.label(format!("Saldo mese {:.2} mld $", economy.monthly_balance_b));
                            ui.label(format!(
                                "Riserva energia {:.2}",
                                economy.energy_reserve_ratio
                            ));
                            ui.label(format!(
                                "Prezzo elettricità {:.2}",
                                economy.electricity_price_idx
                            ));
                        }
                        None => {
                            ui.label("Economia non ancora portata");
                        }
                    }
                }
                None => {
                    ui.label("Nessuna nazione selezionata");
                }
            }
            if let Some(nation) = hovered {
                ui.label(format!("Hover: {}", nation.name));
            }
            if ui.button("Avanza turno").clicked() {
                clock.advance_month();
                for (_, mut economy) in &mut economies {
                    economy.settle_month(clock.year, clock.month);
                }
            }
            ui.horizontal(|ui| {
                if ui.button("Salva").clicked() {
                    let snapshot = NativeSave::capture(&clock, &economies);
                    notice.message = match write_save(&save_path(), &snapshot) {
                        Ok(()) => "Salvato".into(),
                        Err(err) => format!("Salvataggio fallito: {err}"),
                    };
                }
                if ui.button("Carica").clicked() {
                    notice.message = match read_save(&save_path()) {
                        Ok(save) => match save.apply(&mut clock, &mut economies) {
                            Ok(()) => "Caricato".into(),
                            Err(err) => format!("Caricamento fallito: {err}"),
                        },
                        Err(err) => format!("Caricamento fallito: {err}"),
                    };
                }
            });
            if !notice.message.is_empty() {
                ui.label(&notice.message);
            }
        });
    Ok(())
}
