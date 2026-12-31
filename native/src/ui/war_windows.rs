//! Windows of a finished war: the treaty to dictate (#201) and the summary (#193).

use super::*;
use crate::peace::TreatyPreview;

/// Price and effects of a ceasefire, the same words in the War tab, in the
/// diplomacy card and in the confirmation.
pub(crate) fn ceasefire_terms(war: &crate::war::WarFront, day: u32) -> String {
    let relief = war::peace_relief_share(war, day);
    format!(
        "Costa {:.0} CP: logoramento -{:.0}, stabilità +{:.0}, relazioni a -35. Nessuna cessione e nessuna riparazione.",
        war::PEACE_COST,
        20.0 * relief,
        6.0 * relief
    )
}

/// Second step of a ceasefire. True when the player confirms.
pub(crate) fn draw_ceasefire_confirm(
    ui: &mut egui::Ui,
    wars: &ActiveWars,
    player: &str,
    target: &str,
    day: u32,
    world_ui: &mut WorldUiState,
    sfx: &mut SfxRequests,
) -> bool {
    if world_ui.peace_confirm.as_deref() != Some(target) {
        return false;
    }
    let front = wars.fronts.iter().find(|war| {
        (war.attacker == player && war.defender == target)
            || (war.attacker == target && war.defender == player)
    });
    let Some(front) = front.filter(|war| !war.is_capitulated()) else {
        world_ui.peace_confirm = None;
        return false;
    };
    let message = format!(
        "Cessate il fuoco con {}? {} Il fronte ({:+.0}) si perde.",
        crate::economy::nation_name(target).unwrap_or(target),
        ceasefire_terms(front, day),
        war::player_front_progress(front, player)
    );
    let mut cancel = false;
    let confirmed = crate::modals::confirm_box(
        ui,
        theme::ACCENT_AMBER,
        &message,
        "Ferma la guerra",
        sfx,
        &mut cancel,
    );
    if confirmed || cancel {
        world_ui.peace_confirm = None;
    }
    confirmed
}

/// Draws one window at a time, after crises, calls and mandate outcomes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_war_windows(
    ctx: &egui::Context,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    world_ui: &mut WorldUiState,
    sfx: &mut SfxRequests,
) {
    if !world.wars.awaits_player()
        || peacetime_decision_pending(&world.events, &world.mandate, &world.nexus)
    {
        return;
    }
    if let Some(recap) = &world.wars.aftermath.recap {
        if draw_recap(ctx, recap) {
            sfx.play(SfxKind::UiClick);
            world.wars.aftermath.recap = None;
        }
        return;
    }
    let Some(index) = world.wars.fronts.iter().position(|war| war.log.prompt) else {
        return;
    };
    let government = world.campaign.player_government;
    let war = &world.wars.fronts[index];
    let nations: Vec<&NationEconomy> = economies.iter().map(|(_, economy)| economy).collect();
    let previews: Vec<(TreatyTerm, TreatyPreview)> = TreatyTerm::ALL
        .into_iter()
        .filter_map(|term| {
            crate::peace::treaty_preview(war, term, &nations, &world.intel, &world.diplomacy)
                .map(|preview| (term, preview))
        })
        .collect();
    drop(nations);
    match draw_treaty_window(ctx, clock.day, war, &previews, government, world_ui, sfx) {
        Some(TreatyAnswer::Later) => {
            world_ui.treaty_confirm = None;
            world.wars.fronts[index].log.prompt = false;
        }
        Some(TreatyAnswer::Sign(term)) => {
            world_ui.treaty_confirm = None;
            let mut nations = nation_slice(economies);
            notice.message = match crate::war::settle_war_treaty(
                &mut world.wars,
                &mut nations,
                &mut world.intel,
                &mut world.diplomacy,
                world.player.iso(),
                government,
                index,
                term,
                clock.day,
            ) {
                Ok(item) => {
                    sfx.play(SfxKind::TreatySigned);
                    news.push(item.day, item.text());
                    write_back(economies, &nations);
                    item.body
                }
                Err(message) => message,
            };
        }
        None => {}
    }
}

#[derive(Debug, PartialEq)]
enum TreatyAnswer {
    Later,
    Sign(TreatyTerm),
}

fn war_window<'a>(ctx: &egui::Context, id: &'a str, width: f32) -> egui::Window<'a> {
    let _ = crate::modals::backdrop(ctx, &format!("{id}-backdrop"), 199);
    egui::Window::new(id)
        .id(egui::Id::new(id))
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .order(egui::Order::Foreground)
        .frame(crate::modals::modal_frame())
        .min_width(width)
        .max_width(width)
}

fn text(ui: &mut egui::Ui, text: &str, size: f32, color: egui::Color32) {
    ui.add(egui::Label::new(egui::RichText::new(text).size(size).color(color)).wrap());
}

fn draw_treaty_window(
    ctx: &egui::Context,
    day: u32,
    war: &crate::war::WarFront,
    previews: &[(TreatyTerm, TreatyPreview)],
    government: bool,
    world_ui: &mut WorldUiState,
    sfx: &mut SfxRequests,
) -> Option<TreatyAnswer> {
    let loser = crate::economy::nation_name(&war.loser).unwrap_or(&war.loser);
    let left = war::treaty_days_left(war, government, day);
    let screen = ctx.viewport_rect();
    let width = 820.0_f32.min(screen.width() - 32.0).max(300.0);
    let mut answer = None;
    war_window(ctx, "war-treaty-window", width).show(ctx, |ui| {
        ui.set_width(width);
        let caption = format!(
            "{} giorni di guerra · spesa {} · forze perse {:.1} punti",
            war::war_days(war, war.capitulated_day.unwrap_or(day)),
            format_billions(war.log.cost_b),
            war.log.forces_lost
        );
        crate::modals::modal_header(ui, width, &format!("{loser} capitola"), &caption, None);
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(20, 14))
            .show(ui, |ui| {
                ui.set_width(width - 40.0);
                egui::ScrollArea::vertical()
                    .max_height((screen.height() - 250.0).max(180.0))
                    .show(ui, |ui| {
                        for pair in previews.chunks(2) {
                            ui.columns(2, |columns| {
                                for (ui, (term, preview)) in columns.iter_mut().zip(pair) {
                                    if draw_treaty_card(ui, *term, preview, loser, government) {
                                        sfx.play(SfxKind::UiClick);
                                        if term.needs_confirm() {
                                            world_ui.treaty_confirm = Some(*term);
                                        } else {
                                            answer = Some(TreatyAnswer::Sign(*term));
                                        }
                                    }
                                }
                            });
                            ui.add_space(8.0);
                        }
                    });
            });
        crate::modals::modal_footer(ui, width, |ui| {
            if let Some(term) = world_ui.treaty_confirm {
                let mut cancel = false;
                let message = match term {
                    TreatyTerm::Annexation => {
                        format!("Annettere {loser}? Non si può tornare indietro.")
                    }
                    _ => format!("Occupare {loser}? Potrai ritirarti dalla scheda Guerra."),
                };
                if crate::modals::confirm_box(
                    ui,
                    theme::ACCENT_CRIMSON,
                    &message,
                    &format!("Firma: {}", term.label()),
                    sfx,
                    &mut cancel,
                ) {
                    answer = Some(TreatyAnswer::Sign(term));
                } else if cancel {
                    world_ui.treaty_confirm = None;
                }
                return;
            }
            ui.horizontal(|ui| {
                if theme::button(ui, "Decidi dopo", ButtonVariant::Secondary, ButtonSize::Medium)
                    .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    answer = Some(TreatyAnswer::Later);
                }
                text(
                    ui,
                    &format!(
                        "Hai {left} giorni, poi scatta un armistizio senza cessioni. La scadenza resta nella barra in alto."
                    ),
                    12.0,
                    theme::TEXT_SECONDARY,
                );
            });
        });
    });
    answer
}

fn draw_treaty_card(
    ui: &mut egui::Ui,
    term: TreatyTerm,
    preview: &TreatyPreview,
    loser: &str,
    government: bool,
) -> bool {
    let mut clicked = false;
    // Columns justify their text; a card reads better aligned to the left.
    let left = egui::Layout::top_down(egui::Align::Min);
    let card = |ui: &mut egui::Ui| {
        ui.set_width(ui.available_width());
        theme::section_title(ui, term.label());
        for (who, lines) in [("Per noi", &preview.ours), (loser, &preview.theirs)] {
            text(ui, who, 12.0, theme::TEXT_MUTED);
            for line in lines {
                text(ui, &format!("• {line}"), 12.0, theme::TEXT_SECONDARY);
            }
        }
        if let Some(refusal) = &preview.refusal {
            text(ui, refusal, 12.0, theme::TEXT_WARN);
        }
        ui.add_space(4.0);
        clicked = theme::button_enabled(
            ui,
            &format!("Scegli {}", term.label().to_lowercase()),
            ButtonVariant::Primary,
            ButtonSize::Small,
            government && preview.refusal.is_none(),
        )
        .clicked();
    };
    theme::section().show(ui, |ui| ui.with_layout(left, card));
    clicked
}

/// True when the player has read it.
fn draw_recap(ctx: &egui::Context, recap: &crate::peace::WarRecap) -> bool {
    let width = 480.0_f32.min(ctx.viewport_rect().width() - 32.0).max(280.0);
    let enemy = crate::economy::nation_name(&recap.enemy).unwrap_or(&recap.enemy);
    let mut read = false;
    war_window(ctx, "war-recap-window", width).show(ctx, |ui| {
        ui.set_width(width);
        let title = format!("Fine della guerra con {enemy}");
        crate::modals::modal_header(ui, width, &title, "Bilancio del conflitto", None);
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(20, 14))
            .show(ui, |ui| {
                ui.set_width(width - 40.0);
                let approval = recap
                    .approval_change
                    .map_or("n.d.".to_string(), |change| format!("{change:+.1} punti"));
                for (label, value) in [
                    ("Durata", format!("{} giorni", recap.days)),
                    ("Spesa di guerra", format_billions(recap.cost_b)),
                    ("Forze perse", format!("{:.1} punti", recap.forces_lost)),
                    ("Fronte finale", format!("{:+.0}", recap.front)),
                    ("Consenso dall’inizio", approval),
                ] {
                    ui.horizontal(|ui| {
                        text(ui, label, 13.0, theme::TEXT_MUTED);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            text(ui, &value, 14.0, theme::TEXT_PRIMARY)
                        });
                    });
                }
                ui.add_space(6.0);
                text(ui, &recap.outcome, 13.0, theme::TEXT_SECONDARY);
            });
        crate::modals::modal_footer(ui, width, |ui| {
            read =
                theme::button(ui, "Continua", ButtonVariant::Primary, ButtonSize::Medium).clicked();
        });
    });
    read
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs a frame at 1280x720 and returns the texts with their centres.
    fn frame(
        ctx: &egui::Context,
        click: Option<egui::Pos2>,
        mut draw: impl FnMut(&egui::Context),
    ) -> Vec<(String, egui::Pos2)> {
        let Some(pos) = click else {
            return pass(ctx, Vec::new(), &mut draw);
        };
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        pass(ctx, vec![egui::Event::PointerMoved(pos)], &mut draw);
        pass(ctx, vec![button(true)], &mut draw);
        pass(ctx, vec![button(false)], &mut draw)
    }

    fn pass(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        draw: &mut impl FnMut(&egui::Context),
    ) -> Vec<(String, egui::Pos2)> {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 720.0),
                )),
                events,
                ..Default::default()
            },
            |ui| draw(ui.ctx()),
        );
        output.textures_delta.clear();
        super::super::tests::painted_texts(&output.shapes)
    }

    fn at(texts: &[(String, egui::Pos2)], label: &str) -> egui::Pos2 {
        texts
            .iter()
            .find(|(text, _)| text == label)
            .unwrap_or_else(|| panic!("{label} missing in {texts:?}"))
            .1
    }

    /// #201: annexing takes two clicks, putting it off takes one.
    #[test]
    fn annexation_asks_twice_and_can_wait() {
        let mut wars = ActiveWars::default();
        let war = &mut wars.fronts[0];
        (war.attacker, war.defender) = ("380".into(), "434".into());
        (war.winner, war.loser) = ("380".into(), "434".into());
        war.capitulated = true;
        war.capitulated_day = Some(40);
        let nations: Vec<NationEconomy> = ["380", "434"]
            .into_iter()
            .map(|iso| crate::economy::economy_for(iso).unwrap())
            .collect();
        let previews: Vec<_> = TreatyTerm::ALL
            .into_iter()
            .map(|term| {
                let preview = crate::peace::treaty_preview(
                    &wars.fronts[0],
                    term,
                    &nations,
                    &IntelState::default(),
                    &DiplomacyState::default(),
                );
                (term, preview.unwrap())
            })
            .collect();
        let ctx = egui::Context::default();
        theme::apply_theme(&ctx);
        let (mut ui_state, mut sfx) = (WorldUiState::default(), SfxRequests::default());
        let mut step = |click: Option<egui::Pos2>| {
            let mut answer = None;
            let texts = frame(&ctx, click, |ctx| {
                let got = draw_treaty_window(
                    ctx,
                    41,
                    &wars.fronts[0],
                    &previews,
                    true,
                    &mut ui_state,
                    &mut sfx,
                );
                answer = answer.take().or(got);
            });
            (answer, texts)
        };
        // The window needs a few frames to centre itself on its own height.
        for _ in 0..8 {
            step(None);
        }
        let (_, texts) = step(None);
        assert!(texts.iter().any(|(text, _)| text == "Libia capitola"));
        assert!(texts.iter().any(|(text, _)| text.contains("rivolta")));
        let later = at(&texts, "Decidi dopo");
        assert_eq!(step(Some(later)).0, Some(TreatyAnswer::Later));

        assert_eq!(step(Some(at(&texts, "Scegli annessione"))).0, None);
        step(None);
        let (_, texts) = step(None);
        let sign = at(&texts, "Firma: Annessione");
        assert_eq!(
            step(Some(sign)).0,
            Some(TreatyAnswer::Sign(TreatyTerm::Annexation))
        );
    }

    #[test]
    fn the_summary_tells_length_cost_and_outcome() {
        let recap = crate::peace::WarRecap {
            enemy: "434".into(),
            days: 63,
            cost_b: 12.5,
            forces_lost: 4.2,
            front: 18.0,
            approval_change: Some(-3.0),
            outcome: "Cessate il fuoco.".into(),
        };
        let ctx = egui::Context::default();
        theme::apply_theme(&ctx);
        let mut read = false;
        let mut show = |click| frame(&ctx, click, |ctx| read |= draw_recap(ctx, &recap));
        for _ in 0..3 {
            show(None);
        }
        let texts = show(None);
        for expected in ["63 giorni", "4.2 punti", "Cessate il fuoco."] {
            at(&texts, expected);
        }
        show(Some(at(&texts, "Continua")));
        assert!(read);
    }
}
