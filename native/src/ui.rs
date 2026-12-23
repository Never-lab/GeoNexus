use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::{
    countries::Nation,
    economy::NationEconomy,
    game::GameClock,
    picking::NationFocus,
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
    mut economies: Query<&mut NationEconomy>,
) -> Result {
    let selected = focus
        .selected
        .and_then(|entity| nations.get(entity).ok());
    let selected_economy = focus
        .selected
        .and_then(|entity| economies.get(entity).ok().copied());
    let hovered = focus
        .hovered
        .and_then(|entity| nations.get(entity).ok());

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
                            ui.label(format!("Debito/PIL {:.2}%", economy.debt_to_gdp_pct));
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
                for mut economy in &mut economies {
                    economy.settle_month();
                }
            }
        });
    Ok(())
}
