# Graph Report - GeoNexus  (2026-12-27)

## Corpus Check
- 131 files · ~2,144,134 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3537 nodes · 9952 edges · 157 communities (143 shown, 14 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 465 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e97d7ac0`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- UI shell and panels
- Windows EXE build
- Simulation and politics
- World 2026 data
- HOI4 strategic map
- Globe and geography
- Project documentation
- Electron desktop shell
- Package and allowScripts
- HOI4 map palette
- TypeScript config
- Frontend toolchain
- Diplomacy and layers
- Saves and app runtime
- Portable install script
- Portable Node setup
- Vite config
- CampaignState
- IntelState
- intelligence.ts
- orbit_camera
- economy.rs
- cabinet.rs
- types.ts
- war.ts
- picking.rs
- sync_routes
- DiplomacyState
- NationEconomy
- ActiveWars
- campaign.ts
- campaign.rs
- sync_trade_planes
- cabinet.ts
- sync_trade_ships
- diplomacyAdvanced.ts
- events.rs
- portraitRegistry.ts
- build-admin1.mjs
- DiplomacyPanel.tsx
- politicians.ts
- war.rs
- audio.ts
- GovernmentPanel.tsx
- SettingsModal.tsx
- spawn_map
- act
- provinceLoader.ts
- holdOfficialSummit
- main.cjs
- simulation.test.ts
- theme.rs
- 1. Token esatti
- laws.rs
- PoliticianPortrait.tsx
- countries.rs
- Nation
- dist:win
- geoLoader.ts
- dependencies
- load_countries
- sync_view_visibility
- StartScreen.tsx
- mandate.ts
- files
- scripts
- package.json
- systems.ts
- extract-zip Electron unpack
- windows-exe job
- Audit iniziale — 2026-12-22
- GRAPH.md
- spawn_countries
- PlantKind
- attach_world_economies
- NewsItem
- Backlog GeoNexus — 22 dicembre 2026
- UI nativa — piano a settori (24 dicembre 2026)
- GeoNexus — Spec shell nativa (egui) dai pannelli web
- Funzionalità Principali
- export-world-2026.mjs
- export-world-countries.mjs
- CrisisModal.tsx
- Guerra — stato al 22 dicembre 2026
- CountriesPlugin
- EconomyPlugin
- MapPlugin
- WarRecord
- admin1-json.d.ts
- Appendici — valori esatti dal sorgente web
- GameSettings
- texture_for
- draw_tab_economy
- Stato GeoNexus — 2026-12-27
- Audit qualità track migrazione nativa — Blocchi 1 e 2
- apply_display_mode
- Self
- synth_music_base
- Treaty
- String
- map_controls.rs
- advance_continuous_time
- Piano — Scheletro repo Rust-first, reparto documentazione, skill agenti e gestione dipendenze
- Piano — Upgrade visivo nativo GeoNexus
- Ministry
- MapMode
- .legend_model
- draw_outcome_modal
- graticule_segments
- 4. Note su salvataggi/retrocompatibilità e punti a rischio
- sync_map_presentation
- update_fps_meter
- draw_tab_news
- Roadmap e lavoro aperto — 2026-12-25
- Sviluppo motore Rust nativo
- Documentazione GeoNexus
- Ricerca ecosistema — crate, tooling e supporto grafico (2026-12-24)
- Aggiornamento grafo dopo cambiamenti upstream/main
- Blocco 4 — Inventario shell, salvataggi, audio e comandi (estratto audit read-only)
- validate-agent-assets.py
- AGENTS.md — GeoNexus (regole sempre attive)
- Setup agenti e Antigravity
- Dipendenze e supply chain
- Manutenzione documentazione
- Issue e PR
- Blocco 3 — Addendum all'inventario (delta verificati)
- bug_report.md
- AudioSettings
- ADR 0002 — Asset agenti in `docs/` caricati da Antigravity via manifest
- Contributing — regole di lavoro GeoNexus
- Legacy TypeScript — congelato
- Radar dipendenze e strumenti
- Porting web → nativo (1-1)
- Verifica visiva e manuale (QA nativo)
- feature_request.md
- pull_request_template.md
- Q: vedendo il progetto riesci a fare un clone ma con grafica alta e tutto già completo ?
- Q: Migliora l'attuale usando lo stesso motore e aggiungendo asset in blander o altro dobbiamo renderlo clamoroso
- IconTempo
- ADR 0001 — Solo motore Rust, TypeScript congelato
- WarRoomAudioPlugin
- GlobePlugin
- prism_mesh
- PlanesPlugin
- CabinetDirectiveId
- RoutesPlugin
- ShipsPlugin
- dependencies-policy.md
- docs-truth.md
- frozen-typescript.md
- rust-gates.md
- CREDITS.md
- CREDITS.md
- Dati geografici
- Vitest suite
- queue_test_sound

## God Nodes (most connected - your core abstractions)
1. `NationEconomy` - 410 edges
2. `IntelState` - 115 edges
3. `ActiveWars` - 95 edges
4. `Nation` - 85 edges
5. `draw_nation_panel()` - 82 edges
6. `player_iso()` - 76 edges
7. `DiplomacyState` - 71 edges
8. `economy_for()` - 65 edges
9. `NewsLog` - 62 edges
10. `CampaignState` - 61 edges

## Surprising Connections (you probably didn't know these)
- `Smoke test` --conceptually_related_to--> `Smoke test unpacked app`  [INFERRED]
  docs/BUILD.md → .github/workflows/build-windows.yml
- `europa_forte_plank_accepts_both_ue_laws_and_progress()` --calls--> `economy_for()`  [INFERRED]
  native/src/campaign.rs → native/src/economy.rs
- `nation_color_determinism_regression()` --calls--> `nation_color()`  [INFERRED]
  native/src/render_headless.rs → native/src/countries.rs
- `nation_look_does_not_panic_on_render_entities()` --calls--> `nation_look()`  [INFERRED]
  native/src/render_headless.rs → native/src/picking.rs
- `label_priority_order_puts_player_selected_hovered_first()` --calls--> `label_candidate_order()`  [INFERRED]
  native/src/ui/tests.rs → native/src/ui/labels.rs

## Import Cycles
- 1-file cycle: `native/src/audio.rs -> native/src/audio.rs`
- 2-file cycle: `native/src/intel.rs -> native/src/war.rs -> native/src/intel.rs`

## Hyperedges (group relationships)
- **Windows EXE CI pipeline** — github_workflows_build_windows_npm_ci, github_workflows_build_windows_typecheck, github_workflows_build_windows_npm_test, github_workflows_build_windows_dist_win, github_workflows_build_windows_smoke_test, github_workflows_build_windows_geonexus_windows_exe [EXTRACTED 1.00]

## Communities (157 total, 14 thin omitted)

### Community 0 - "UI shell and panels"
Cohesion: 0.13
Nodes (44): CampaignState, Default, Option, Nation, player_iso(), GameClock, reset_opening_world(), reset_opening_world_as() (+36 more)

### Community 1 - "Windows EXE build"
Cohesion: 0.12
Nodes (17): Avvio locale senza CI, extract-zip Electron unpack, Stale launcher path D:\giochi\geonexus-2026, Node.js 22 in CI, Node 26 e extract-zip, Node.js 20+, Requisiti, Windows x64 EXE host (+9 more)

### Community 2 - "Simulation and politics"
Cohesion: 0.08
Nodes (67): LabelsByIso, CityAnchor, curated_cities(), every_nation_has_at_least_one_and_at_most_five_cities(), iso_num_to_iso2(), Option, Self, String (+59 more)

### Community 3 - "World 2026 data"
Cohesion: 0.05
Nodes (113): From, HashSet, apply_modifiers(), appoint(), appoint_cost(), appoints_dismisses_and_recruits_with_gates(), bilateral_missions_enforce_cooldowns_and_apply_branches(), cabinet_map() (+105 more)

### Community 4 - "HOI4 strategic map"
Cohesion: 0.11
Nodes (50): Gender, all_63_assets_exist_and_decode_at_hd_resolution(), asset_for_key(), build_regional_pools(), CachedRosterPortraits, curated_override(), curated_overrides_give_every_italian_politician_a_bespoke_portrait(), decode_portrait_rgba() (+42 more)

### Community 5 - "Globe and geography"
Cohesion: 0.18
Nodes (21): draw_tab_energy(), energy_mix(), energy_stat_tile(), energy_stats(), EnergyStats, parse_plant_line(), plant_kind_color(), plant_kind_name() (+13 more)

### Community 6 - "Project documentation"
Cohesion: 0.10
Nodes (19): Architettura, countries-110m, React renderer, Client-side simulator, Simulated day tick, Build e CI, Grafo del progetto, graphify-out/graph.html (+11 more)

### Community 7 - "Electron desktop shell"
Cohesion: 0.18
Nodes (12): Ingresso, Inizia Simulazione, --smoke-test, Smoke test, smoke_result.json, Smoke test unpacked app, #root, /src/main.tsx module script (+4 more)

### Community 8 - "Package and allowScripts"
Cohesion: 0.13
Nodes (22): Mutex, dir(), dir_roundtrip(), dir_to_latlon(), fill_polygon(), grid(), is_land_dir(), LandGrid (+14 more)

### Community 9 - "HOI4 map palette"
Cohesion: 0.07
Nodes (35): next_fullscreen_mode(), drawer_footer_blocked(), ArchiveFilter, EconomySubTab, esc_modal_target(), EscModalTarget, filter_menu_nations(), GovAction (+27 more)

### Community 10 - "TypeScript config"
Cohesion: 0.12
Nodes (38): Frame, backdrop(), badge(), card_text_column(), confirm_box(), control_card(), controls_grid(), divider() (+30 more)

### Community 12 - "Diplomacy and layers"
Cohesion: 0.29
Nodes (7): electron/, Flusso di un giorno, src/components/, src/data/, src/engine/, Strati, WorldState

### Community 13 - "Saves and app runtime"
Cohesion: 0.15
Nodes (36): acknowledge(), acknowledge_with_transition(), build_promises(), build_quarterly_report(), clamp(), DebtCrisisChoice, dismiss_quarterly_report(), evaluate() (+28 more)

### Community 14 - "Portable install script"
Cohesion: 0.10
Nodes (19): closing_pause_when_previously_paused_stays_paused_and_plays_pause(), open_pause_saves_clock_and_close_restores_it(), PauseConfirm, Default, Into, Option, Self, String (+11 more)

### Community 15 - "Portable Node setup"
Cohesion: 0.14
Nodes (33): CausalLevel, Color32, parse_hex_color(), causal_bottlenecks(), causal_chain_nodes(), causal_footer_text(), causal_inputs(), CausalChainNode (+25 more)

### Community 16 - "Vite config"
Cohesion: 0.05
Nodes (37): A01 — Tab Intelligence vuota se è selezionata una nazione estera · ALTA, A02 — Inspector Intel: 7 bottoni in riga non wrap + ID interni in UI · ALTA, A03 — Dossier Istituzionale e Nomina Ministeriale: finestre grezze, senza scroll, Esc rotto · ALTA, A04 — Etichette mappa e highlight provincia si disegnano SOPRA Dossier/Nomina · ALTA, A05 — Le azioni dell'Inspector non danno feedback locale (e con drawer chiuso nessun feedback) · ALTA, A06 — Ticker: un solo item, non cliccabile, tag `[sim · info]`, e posizione sbagliata · MEDIA/ALTA, A07 — Tab Notizie: lista piatta "Giorno N - testo", senza filtri/severità · MEDIA, A08 — Testo debug "Hover: …" nel tab Stato e stato obiettivi in ASCII · MEDIA (+29 more)

### Community 17 - "CampaignState"
Cohesion: 0.08
Nodes (74): atomic_write(), backup_dir(), check_save_version(), civil_from_days(), corrupted_and_invalid_saves_are_skipped_or_rejected(), default_player_iso(), delete_corrupted_file(), delete_save_slot() (+66 more)

### Community 18 - "IntelState"
Cohesion: 0.05
Nodes (76): choose(), opening_blocs_match_typescript(), pole(), review(), Option, score(), active_assignments(), adjust_relations() (+68 more)

### Community 19 - "intelligence.ts"
Cohesion: 0.09
Nodes (30): dock_area_offset(), draw_nation_panel(), drawer_area_offset(), drawer_footer_height(), drawer_height(), drawer_icon(), drawer_width(), inspector_area_offset() (+22 more)

### Community 20 - "orbit_camera"
Cohesion: 0.06
Nodes (79): AccumulatedMouseScroll, apply_initial_map_frame(), apply_orbit(), apply_zoom(), CameraInput, clamp_distance(), clamp_map_center(), ease_in_out() (+71 more)

### Community 21 - "economy.rs"
Cohesion: 0.08
Nodes (34): CausalCategory, CausalImpact, CausalInsight, custom_causal_log(), default_causal_log(), default_coalition_cohesion(), economy_from_seed(), ensure_politicians() (+26 more)

### Community 22 - "cabinet.rs"
Cohesion: 0.19
Nodes (23): apply_eu_federation_milestone(), boost_party_support(), clamp(), electoral_stability_gives_the_leader_the_bonus_seats(), form_caretaker_opposition_government(), hamilton(), ideology(), js_round() (+15 more)

### Community 23 - "types.ts"
Cohesion: 0.06
Nodes (32): 0) Conteggio concetti e gap, 1.1 Menu Pausa (`B4-PAUSE`), 1.2 Salvataggi multi-slot (`B4-SAVE`), 1.3 Scorciatoie tastiera e HUD (`B4-KEYS`), 1.4 Hover provincia admin-1 (`B4-PROV`), 1.5 Impostazioni, schermo e grafica (`B4-SET`), 1.6 Audio war-room (`B4-AUDIO`), 1) Inventario 1-1 per area (+24 more)

### Community 24 - "war.ts"
Cohesion: 0.11
Nodes (31): Item, monthly_cabinet_news_propagates_from_advance_world_to_news_log(), role_party_selection_uses_coalition_or_opposition_pool(), advance_intel(), build_player_plant_accepts_different_coordinates(), build_player_plant_at(), build_player_plant_at_persists_chosen_coordinates(), build_player_plant_rejects_duplicate_coordinates() (+23 more)

### Community 25 - "picking.rs"
Cohesion: 0.06
Nodes (74): Added, Align2, attach_nation_picking(), attach_plant_marker_picking(), clear_hover_over_ui(), clear_map_hover(), clear_map_hover_clears_nation_and_province_but_keeps_selection(), clear_selection_on_ocean_click() (+66 more)

### Community 26 - "sync_routes"
Cohesion: 0.10
Nodes (34): arc_dir(), arc_line_mesh(), arc_point(), arc_point_antipodes_stay_finite_over_the_north_pole(), arc_point_endpoints_are_on_the_surface(), arc_point_lift_grows_with_distance(), arc_point_midpoint_lifts_above_the_surface(), dir() (+26 more)

### Community 27 - "DiplomacyState"
Cohesion: 0.06
Nodes (109): active_partner_treaties(), assert_reason(), clamp(), compute_ideology_centroid(), deterministic_roll(), diplomacy_bonus(), DiplomacyFile, DiplomacyState (+101 more)

### Community 28 - "NationEconomy"
Cohesion: 0.05
Nodes (17): ActiveStrike, all_thirteen_fiscal_sliders_update_books_and_respect_opposition(), expand_player_region_slot(), maneuver_draft_preview_confirm_and_cancel(), NationEconomy, player_nations(), ResourceBalance, resources_metadata_and_balances_match_web() (+9 more)

### Community 29 - "ActiveWars"
Cohesion: 0.10
Nodes (29): base_region_slots(), build_player_plant_in_region(), clamp(), compute_nation_breakdowns(), compute_partner_energy_reliability(), corridor_gw(), format_billions(), grid_snapshot() (+21 more)

### Community 30 - "campaign.ts"
Cohesion: 0.12
Nodes (23): active_war(), alert_has_d5_a4_and_overtone_partials(), assert_loop_seamless(), BellPartial, BrassNote, bus_volumes_and_gates_follow_audio_ts(), click_starts_near_540hz_and_sweeps_down_to_340hz(), every_clip_is_finite_bounded_and_non_silent() (+15 more)

### Community 31 - "campaign.rs"
Cohesion: 0.09
Nodes (34): adjust_parties(), call_snap_election(), CampaignAction, CareerRank, clamp(), deterministic_unit(), election_boost(), europa_forte_fulfilled() (+26 more)

### Community 32 - "sync_trade_planes"
Cohesion: 0.31
Nodes (12): antipodal_pose_is_finite_and_nonzero(), arc_dir(), is_long_route(), lat_lon_dir(), long_route_threshold_is_35_degrees(), mid_arc_height_grows_with_the_chord(), plane_pose(), PlaneRoutes (+4 more)

### Community 33 - "cabinet.ts"
Cohesion: 0.13
Nodes (26): AudioSink, advance_music_mix(), apply_audio_volumes(), cleanup_sfx_lifetime(), detect_crisis_alert(), music_base_presence(), music_mix_tracks_phase_war_crisis_and_glides_smoothly(), MusicBaseAudio (+18 more)

### Community 34 - "sync_trade_ships"
Cohesion: 0.09
Nodes (46): Children, CargoShipScene, hide_ship_fallback_when_scene_ready(), lat_lon_dir(), load_cargo_ship_scene(), mark_scene_mesh_descendants_unpickable(), mark_test_scene_meshes_unpickable(), move_ships() (+38 more)

### Community 35 - "diplomacyAdvanced.ts"
Cohesion: 0.12
Nodes (26): apply_fiscal_rate(), budget_approval_per_pp(), budget_bounds_of(), budget_field_index(), budget_rate_of(), confirm_tax_maneuver(), estimated_tax_revenue_b(), every_tax_slider_has_revenue_and_expected_effects() (+18 more)

### Community 36 - "events.rs"
Cohesion: 0.18
Nodes (27): apply_choice(), build_event(), c(), catalog_choice(), Choice, clamp(), dynamic_crisis(), EventState (+19 more)

### Community 37 - "portraitRegistry.ts"
Cohesion: 0.10
Nodes (38): Msaa, AppliedDisplayMode, broken_json_loads_defaults(), clamp01_f32(), clamp01_json(), defaults_match_web_settings_ts(), DisplayMode, GameSettings (+30 more)

### Community 38 - "build-admin1.mjs"
Cohesion: 0.12
Nodes (19): advance_clock_hours(), carry_accumulates_across_frames_until_a_full_day(), changing_speed_resets_the_carry(), civil_date(), days_due(), GameSpeed, hourly_clock_ticks_0_to_23_and_rolls_over_day_faster_at_x2(), is_leap() (+11 more)

### Community 39 - "DiplomacyPanel.tsx"
Cohesion: 0.07
Nodes (26): 1. Inventario per area, 2.1 `src/engine/simulation.test.ts` (111 righe aggiunte), 2.2 `src/engine/integration.test.ts` (modificato), 2.3 Test esistenti web impattati (non modificati nel commit), 2.4 Test nativi da aggiungere / aggiornare (per parity), 2. Test web aggiunti/modificati e valori attesi, 3.1 Gap P0 (motore / regressioni / test), 3.2 Gap P1 (UI e comportamento) (+18 more)

### Community 40 - "politicians.ts"
Cohesion: 0.23
Nodes (30): add_arp_bar(), add_bass_note(), add_bell(), add_brass_stab(), add_brass_voice(), add_clock_tick(), add_horn(), add_horn_pad() (+22 more)

### Community 41 - "war.rs"
Cohesion: 0.07
Nodes (93): WarUiAction, ActiveWars, advance_wars(), advance_wars_ai_mutual_exhaustion_is_status_quo_armistice(), advance_wars_auto_occupies_when_player_loses(), advance_wars_capitulates_player_win_until_treaty(), ai_commit(), aid_targets() (+85 more)

### Community 42 - "audio.ts"
Cohesion: 0.17
Nodes (30): TraitId, trait_meta(), TraitMeta, delta_tone(), draw_dossier_stat_row(), draw_ideology_pill(), draw_mini_stat_bar(), draw_party_pill() (+22 more)

### Community 43 - "GovernmentPanel.tsx"
Cohesion: 0.15
Nodes (19): atmosphere_alphas_at_distance(), atmosphere_alphas_fade_from_far_to_close_and_clamp(), generate_globe_textures(), globe_textures_are_equirect_and_preserve_political_hue(), GlobeTextures, image_from_rgba(), ocean_color_at_abs_latitude(), ocean_gradient_anchors_and_darkens_toward_poles() (+11 more)

### Community 44 - "SettingsModal.tsx"
Cohesion: 0.14
Nodes (22): draw_hud_date_box(), draw_hud_kpi_chip(), draw_hud_kpi_guide_card(), draw_hud_kpi_popover(), draw_hud_nation_chip(), draw_speed_controls(), hud_chip_palette(), hud_kpi_content() (+14 more)

### Community 45 - "spawn_map"
Cohesion: 0.06
Nodes (87): FlatSegment2, MapSurface, Admin1File, Admin1Province, antimeridian_countries_reach_both_map_edges(), clamp_u8(), clip_polygon_x(), clipped_segment_pieces() (+79 more)

### Community 46 - "act"
Cohesion: 0.15
Nodes (32): act(), act_detailed(), ActOutcome, apply_sanction_pressure(), clamp(), cut_links(), declare_war_and_peace_costs_match_war_and_diplomacy(), declare_war_news() (+24 more)

### Community 47 - "provinceLoader.ts"
Cohesion: 0.19
Nodes (17): advance_climate(), advance_world(), build_player_plant(), ClimateState, crop_conditions(), decommission_player_plant(), GlobalMarket, italy_plant_tax_and_budget_match_typescript() (+9 more)

### Community 48 - "holdOfficialSummit"
Cohesion: 0.11
Nodes (44): SummitTrackMeta, SaveNotice, write_back(), draw_inspector_diplomacy(), Option, Query, Ui, WorldResources (+36 more)

### Community 50 - "simulation.test.ts"
Cohesion: 0.26
Nodes (22): draw_flag(), h_stripes(), h_stripes_w(), hoist_triangle(), nordic_cross(), paint_blue_ensign(), paint_crescent(), paint_flag() (+14 more)

### Community 51 - "theme.rs"
Cohesion: 0.05
Nodes (88): CornerRadius, F, FontFamily, FontId, every_icon_allocates_a_stable_square_in_headless_context(), Icon, paint(), paint_war_room_crest() (+80 more)

### Community 52 - "1. Token esatti"
Cohesion: 0.12
Nodes (15): 1.1 Token condivisi web↔2D/3D — `HOI4_MAP_COLORS`, 1.2 Colori nazioni (political), 1.3 Globo 3D — oceano, graticola, atmosfera, stelle, bordi, 1.4 Mappa 2D — oceano, graticola, rilievi, bande, bordi, 1.5 Etichette 2D (il globo 3D non ha label testuali di paese), 1.6 Modi dati (palette `resolveHoi4NationTint`, non political), 1. Token esatti, 2.1 Globo 3D — Bézier quadratica (+7 more)

### Community 53 - "laws.rs"
Cohesion: 0.07
Nodes (64): ActiveBill, align_parties(), apply_franchi_tiratori(), catalog(), Category, clamp(), CoreVote, debate_days() (+56 more)

### Community 54 - "PoliticianPortrait.tsx"
Cohesion: 0.08
Nodes (24): Blocco 1 — Comando di Guerra e Capitolazione, Blocco 2 - Governo, Gabinetto e Missioni Ministeriali, Blocco 3 - Diplomazia 1.1.0, Parlamento ed Economia in UI, Blocco 4 - Shell di partita, Salvataggi, Audio e Comandi, Blocco 5 - Commit 573eaa5, UI audit, trattati e musica, Code review completa del lead (2026-12-24), Code review completa del lead — Blocco 2 (2026-12-24), Code review completa del lead — Blocco 3 (2026-12-24) (+16 more)

### Community 55 - "countries.rs"
Cohesion: 0.20
Nodes (23): BlocId, band_index(), bloc_color(), bloc_rgb(), color_channels(), controlled_territory_takes_controller_color(), debt_color(), drought_and_bloc_bands() (+15 more)

### Community 56 - "Nation"
Cohesion: 0.12
Nodes (9): plant_blueprint(), plant_blueprint_maintenance(), plant_infos_expose_kind_capacity_and_site_state(), plant_maintenance(), plant_upkeep(), PlantInfo, PlantKind, PlantSeed (+1 more)

### Community 57 - "dist:win"
Cohesion: 0.33
Nodes (6): CSC_IDENTITY_AUTO_DISCOVERY=false, Unsigned EXEs, CSC_IDENTITY_AUTO_DISCOVERY, npm run dist:win, Unsigned Windows EXEs, Windows SmartScreen

### Community 59 - "dependencies"
Cohesion: 0.20
Nodes (9): legacy_save_tuples_parse_into_structured_entries(), NewsItem, NewsLog, push_draft_prefixes_category_and_severity(), push_keeps_newest_and_caps_at_100(), Self, String, Vec (+1 more)

### Community 60 - "load_countries"
Cohesion: 0.22
Nodes (12): Geometry, LineString, geometry_polygons(), largest_exterior_centroid(), largest_exterior_centroid_square_and_antimeridian(), largest_exterior_geometry(), polygon_from_rings(), resolve_nation_label_anchor() (+4 more)

### Community 61 - "sync_view_visibility"
Cohesion: 0.14
Nodes (12): AtmosphereSurface, StarsSurface, App, Option, Plugin, Query, Res, Visibility (+4 more)

### Community 62 - "StartScreen.tsx"
Cohesion: 0.09
Nodes (22): Atmosfera Fresnel (subagent Q + fix embedded, verificata a runtime), Audit grafica (subagent, sola lettura) — cosa manca, Base, Bordi ribbon + framing mappa piatta (subagent P + mio fix, verificati a runtime), Build/test (questa sessione), Clock continuo (subagent E, verificato a runtime), Confronto web (febbre/UI) vs Rust — 2026-12-24, screenshot in `docs/web-2026-12-24.png` e `docs/grafica-2026-12-24.png`, Fatto dopo il confronto (subagent A+C, verificato con lancio+screenshot `docs/rust-verify-2026-12-24.png`) (+14 more)

### Community 63 - "mandate.ts"
Cohesion: 0.12
Nodes (25): Name, GlobeSurface, emphasize_hovered_plant_marker(), plant_marker_colors_and_tooltips_are_recognizable(), plant_marker_scale(), plant_marker_tooltip(), PlantMarker, PlantMarkerInfo (+17 more)

### Community 64 - "files"
Cohesion: 0.67
Nodes (3): contextIsolation, nodeIntegration off, window.geoNexusDesktop

### Community 66 - "package.json"
Cohesion: 0.12
Nodes (14): ChannelCount, Decodable, Decoder, Duration, Arc, Iterator, Option, synth_source_reports_decoder_metadata() (+6 more)

### Community 67 - "systems.ts"
Cohesion: 0.12
Nodes (36): SfxRequests, CameraFocus, StartMenuState, draw_menu(), draw_start_dossier(), draw_start_main_panel(), draw_start_new_game(), latest_save_hint() (+28 more)

### Community 68 - "extract-zip Electron unpack"
Cohesion: 0.20
Nodes (15): approx_arc_deg(), assert_color(), assert_hex(), debt_bands_at_boundaries(), emit_spherical_triangle(), energy_bands_at_boundaries(), faces_outward(), gdp_per_capita_bands_at_boundaries() (+7 more)

### Community 69 - "windows-exe job"
Cohesion: 0.10
Nodes (21): Build, dist/, Comandi, EXE payload, Cosa entra nell'EXE, GitHub Actions, npm 11 allowScripts, portable EXE (+13 more)

### Community 70 - "Audit iniziale — 2026-12-22"
Cohesion: 0.25
Nodes (8): Audit iniziale — 2026-12-22, Blockers per una distribuzione pubblica, Cosa è il progetto, Evidenza controllata, Evidenza mancante, Fix ad alto valore, Prossimo passo, Punti già solidi

### Community 71 - "GRAPH.md"
Cohesion: 0.10
Nodes (7): switch_map_view(), causal_base(), causal_chain_thresholds_match_web_overview(), enter_loaded_world_keeps_drawer_open_and_pause(), label_priority_order_puts_player_selected_hovered_first(), map_legend_chips_paint_compactly_in_every_mode(), switch_map_view_clears_hover_but_keeps_selection()

### Community 72 - "spawn_countries"
Cohesion: 0.15
Nodes (16): BorderSegment3, border_key(), border_segments(), border_segments_classified(), border_segments_dedup_shared_edge_on_radius(), country_land_index_keeps_sampled_sites_strictly_on_land(), CountryLandIndex, CountryShape (+8 more)

### Community 73 - "PlantKind"
Cohesion: 0.18
Nodes (23): MapView, draw_plant_badges_overlay(), draw_plant_placement_overlay(), globe_cursor_to_lat_lon(), kind_from_key(), paint_plant_badge(), plant_color32(), PlantPlacementState (+15 more)

### Community 74 - "attach_world_economies"
Cohesion: 0.09
Nodes (41): FreshGlobeNation, attach_world_economies(), build_causal_log(), campaign_drift_and_italy_election_match_typescript(), causal_log_order_cap_and_eu_dividend_match_web(), diplomacy_matches_treaty_drift_and_intel_sharing(), empty_social_groups_shift_sets_weighted_approval_to_50(), hash_iso_js() (+33 more)

### Community 75 - "NewsItem"
Cohesion: 0.11
Nodes (18): 1) Requisito 1 — Federazione Europea (`push_eu_federation`, milestone 100%, contatore UE, vertice federale, leggi UE/bonus, evento Stati Uniti d'Europa, dividendo UE), 2) Requisito 2 — Sanzioni per strumento (trade / finance / energy, `sanctionInstruments`, pressione, effetti economici), 3) Requisito 3 — 10 slider fiscali/bilancio mancanti in UI + dettaglio filiere, 4) Requisito 4 — Voto parlamentare con concessioni + KPI Stato (stima seggi Sì/No, partiti/emiciclo, 7 gruppi sociali, sparkline storiche, diario causale), 5) Requisito 5 — Selezione ruolo iniziale StartScreen (Governo/Opposizione) + ricerca testuale delle 173 nazioni, 6) Test web pertinenti e valori attesi, 7) Gap list ordinata (per impatto/sblocco), 8.1 Campi stato da aggiungere e serde default (+10 more)

### Community 76 - "Backlog GeoNexus — 22 dicembre 2026"
Cohesion: 0.40
Nodes (5): Backlog GeoNexus — 22 dicembre 2026, Blocco 1 — Funzioni mancanti, Blocco 2 — Test, progetto, codice, Blocco 3 — UI, Ordine consigliato

### Community 77 - "UI nativa — piano a settori (24 dicembre 2026)"
Cohesion: 0.40
Nodes (5): Non in scope, Onda 1 — parallela, file disgiunti (12 subagent), Onda 2 — dopo l'onda 1, sequenziale (lead), Regole per tutti i settori, UI nativa — piano a settori (24 dicembre 2026)

### Community 78 - "GeoNexus — Spec shell nativa (egui) dai pannelli web"
Cohesion: 0.33
Nodes (5): 1. Dimensioni esatte → `egui::Panel`, 2. Bottoni → `Style` egui, 3. Corrispondenza pannello web ↔ native ↔ intervento minimo, 4. Regole layout da NON perdere, GeoNexus — Spec shell nativa (egui) dai pannelli web

### Community 79 - "Funzionalità Principali"
Cohesion: 0.15
Nodes (13): Salvataggi, Desktop JSON saves, Alliances UE NATO G7 BRICS+ ASEAN MERCOSUR, Global diplomacy and autonomous AI, Butterfly-effect economy, Federazione Europea, Funzionalità Principali, localStorage (+5 more)

### Community 80 - "export-world-2026.mjs"
Cohesion: 0.18
Nodes (17): GlobePresentationAssets, ocean_mesh(), ocean_sphere_uv_matches_lat_lon_and_faces_outward(), PlantMarkerAssets, PlantMarkerLayer, points_mesh(), Assets, AssetServer (+9 more)

### Community 81 - "export-world-countries.mjs"
Cohesion: 0.12
Nodes (11): Material, MaterialPipeline, MaterialPipelineKey, MeshVertexBufferLayoutRef, AtmosphereMaterial, AlphaMode, LinearRgba, Result (+3 more)

### Community 82 - "CrisisModal.tsx"
Cohesion: 0.17
Nodes (15): player_nation(), Option, draw_tab_politics(), Query, WorldResources, draw_eu_federation_card(), draw_tab_world(), player_nations() (+7 more)

### Community 83 - "Guerra — stato al 22 dicembre 2026"
Cohesion: 0.17
Nodes (5): Fuori da questo taglio, Guerra — stato al 22 dicembre 2026, In gioco, Documenti storici — GeoNexus, GeoNexus 2026 — Simulatore Geopolitico Globale

### Community 84 - "CountriesPlugin"
Cohesion: 0.50
Nodes (3): CountriesPlugin, App, Plugin

### Community 85 - "EconomyPlugin"
Cohesion: 0.50
Nodes (3): EconomyPlugin, App, Plugin

### Community 86 - "MapPlugin"
Cohesion: 0.33
Nodes (10): FnOnce, draw_tab_war(), Query, String, Ui, WorldResources, war_choice_button(), war_frame() (+2 more)

### Community 87 - "WarRecord"
Cohesion: 0.15
Nodes (19): ClockSpeed, EconomyUiState, InspectorTab, UiTab, draw_tab_rail(), rail_button(), Response, Ui (+11 more)

### Community 88 - "admin1-json.d.ts"
Cohesion: 0.14
Nodes (18): move_planes(), Assets, Camera3d, Commands, Entity, Local, Mesh, Option (+10 more)

### Community 89 - "Appendici — valori esatti dal sorgente web"
Cohesion: 0.12
Nodes (16): 1. Inventario concetti web (esaustivo), 2. Test web di riferimento — `src/engine/cabinet.test.ts` (6 casi), 3. Gap list ordinata (per impatto sui 5 requisiti del Blocco 2), 4.1 Campi da aggiungere a `Politician` e `NationEconomy` (serde default per salvataggi vecchi), 4.2 Generazione nomi/ritratti deterministici — cosa manca in nativo, 4.3 Power plants e `build_days_left`, 4.4 UI schede ministri / modificatori / direttive / missioni, 4. Note di implementazione (+8 more)

### Community 90 - "GameSettings"
Cohesion: 0.20
Nodes (9): 1. Identità visiva, 2. Palette unica (single source of truth), 3. Stile illustrazioni, 4. Tipografia, 5. Componenti UI coerenti, 6. Regole "non fare" (coerenza globale), 7. Piano di attuazione a fasi, 8. Stato attuale (audit rapido) (+1 more)

### Community 91 - "texture_for"
Cohesion: 0.22
Nodes (12): ArtKey, draw_art_thumbnail(), draw_header_banner(), draw_news_thumbnail(), every_editorial_artwork_has_exact_rgba_dimensions_and_loads_cleanly(), Color32, Context, Option (+4 more)

### Community 92 - "draw_tab_economy"
Cohesion: 0.24
Nodes (15): draw_tab_economy(), economy_slider_row(), laffer_row_metrics(), LafferMetrics, macro_regime_diagnosis(), resource_dot(), Color32, Option (+7 more)

### Community 93 - "Stato GeoNexus — 2026-12-27"
Cohesion: 0.12
Nodes (16): Baseline storica e5deb6b (2026-12-24), Blocchi di porting, Blocco 5 — allineamento web `573eaa5`, UI, trattati e musica, Build, release e dipendenze, Cosa c'è nel motore nativo, Gate indipendenti del branch rebased — 2026-12-25, Giro 2026-12-25 — Issue `#42`, `#5`, `#6`, `#8`, `#9`, `#10`, `#22` + Orologio a 24 ore, Giro 2026-12-25 (P3) — Bilanciamento Economia/Energia + Issue `#38`, `#37`, `#36` (+8 more)

### Community 94 - "Audit qualità track migrazione nativa — Blocchi 1 e 2"
Cohesion: 0.12
Nodes (15): 1. Copertura inventari e concetti inventati, 2. Stati finali e righe `non applicabile`, 3. Riferimenti web, 4.1 Blocco 1 — `war.rs` (sistematico +16 righe; correzioni), 4.2 Blocco 1 — `countries.rs`, `economy.rs`, `ui.rs`, 4.3 Blocco 2 — problemi intrinsici (verificati anche su HEAD 016113d), 4.4 Blocco 2 — riferimenti drifted per il WIP Blocco 3 (verificare e riancorare), 4. Riferimenti nativi — problemi e correzioni proposte (+7 more)

### Community 95 - "apply_display_mode"
Cohesion: 0.15
Nodes (16): Monitor, apply_display_mode(), apply_graphics_profile(), persist_settings_changes(), Camera3d, Commands, Entity, Local (+8 more)

### Community 96 - "Self"
Cohesion: 0.17
Nodes (12): apply_fade_out(), Biquad, envelope(), InstrumentTables, master_base(), master_tension(), ramp_phase(), render_master() (+4 more)

### Community 97 - "synth_music_base"
Cohesion: 0.20
Nodes (7): ribbon_mesh_counts_radius_and_no_nan(), ribbon_mesh_from_segments(), Mesh, graticule_ribbon_counts_and_radius(), nation_color_determinism_regression(), nation_look_does_not_panic_on_render_entities(), ribbon_mesh_is_created_without_panic()

### Community 98 - "Treaty"
Cohesion: 0.31
Nodes (9): Feature, country_mesh(), country_mesh_carries_globe_uvs_for_relief_texture(), feature_iso(), large_country_triangles_do_not_sink_below_ocean(), load_countries(), loads_world_countries_and_builds_italy(), Result (+1 more)

### Community 99 - "String"
Cohesion: 0.33
Nodes (7): lat_lon_to_vec3(), north_pole_is_positive_y(), geographic_globe_mesh(), geographic_globe_uvs_match_game_coordinates_and_close_antimeridian_seam(), plant_marker_transform(), plant_marker_transform_sits_on_outer_shell_and_faces_outward(), Transform

### Community 100 - "map_controls.rs"
Cohesion: 0.24
Nodes (14): draw_legend_chip(), draw_map_legend(), draw_view_legend(), legend_color(), map_mode_combo(), map_view_button(), paint_legend_gradient(), Color32 (+6 more)

### Community 101 - "advance_continuous_time"
Cohesion: 0.21
Nodes (13): advance_continuous_time(), advance_live(), advance_one_day(), Query, Res, ResMut, Time, WorldResources (+5 more)

### Community 102 - "Piano — Scheletro repo Rust-first, reparto documentazione, skill agenti e gestione dipendenze"
Cohesion: 0.17
Nodes (11): Assunzioni da confermare, Contesto verificato (2026-12-24, sessione di pianificazione), Fuori scope ora (non fare), Phase 0 — Documentation Discovery, Phase 1 — Scheletro Rust-first e bot di repository, Phase 2 — Reparto documentazione e ricostruzione stato attuale, Phase 3 — Skill e regole agenti (Antigravity + OpenCode), Phase 4 — Dipendenze, ricerca ecosistema e transizione Rust-only (+3 more)

### Community 103 - "Piano — Upgrade visivo nativo GeoNexus"
Cohesion: 0.17
Nodes (11): Assunzioni e decisioni da confermare, Fuori scope, Phase 0 — Documentation Discovery e baseline, Phase 1 — Prova pipeline asset e primo vertical slice, Phase 2 — Globo hero e resa geografica, Phase 3 — Mappa strategica e shell war-room, Phase 4 — Profili, packaging e verifica finale, Piano — Upgrade visivo nativo GeoNexus (+3 more)

### Community 104 - "Ministry"
Cohesion: 0.33
Nodes (6): draw_inspector_intel(), intel_status_color(), Color32, Query, Ui, WorldResources

### Community 105 - "MapMode"
Cohesion: 0.12
Nodes (21): Changed, NationPaint, paint_alpha(), paint_alpha_for_surface(), paint_alpha_mode_for_surface(), presentation_alpha_preserves_country_rgb_tints(), recolor_nations_by_mode(), AlphaMode (+13 more)

### Community 106 - ".legend_model"
Cohesion: 0.21
Nodes (10): block_legend_has_all_three_blocs_with_real_colors(), discrete_legend(), gradient_legend(), gradient_legend_positions_follow_thresholds_and_colors(), gradient_sampling_clamps_ends_and_interpolates_stops(), map_legend_models_cover_all_six_modes(), MapLegendKind, MapLegendModel (+2 more)

### Community 107 - "draw_outcome_modal"
Cohesion: 0.35
Nodes (11): crisis_choice_button(), draw_crisis_modal(), draw_outcome_modal(), draw_quarterly_report_modal(), push_outcome_if_new(), Color32, Context, Query (+3 more)

### Community 108 - "graticule_segments"
Cohesion: 0.35
Nodes (10): graticule_points_are_on_the_expected_radius(), graticule_segments(), meridian_segments(), parallel_segments(), ring_segments(), Vec, Vec3, star_points() (+2 more)

### Community 109 - "4. Note su salvataggi/retrocompatibilità e punti a rischio"
Cohesion: 0.20
Nodes (9): 1. Tabella concetti web esaustiva, 2. Elenco test `src/engine/war.test.ts` (casi e valori attesi), 3. Gap list ordinata lato nativo (Blocco 1), 4.1 Serde e retrocompatibilità save, 4.2 Campi occupazione/annessione e guard esistenti, 4.3 News, 4.4 Bevy, resource e recolor (change detection), 4. Note su salvataggi/retrocompatibilità e punti a rischio (+1 more)

### Community 110 - "sync_map_presentation"
Cohesion: 0.50
Nodes (3): Cosa non fare, Direzione artistica unica — illustrazioni, banner, loghi, Regole non negoziabili

### Community 111 - "update_fps_meter"
Cohesion: 0.43
Nodes (5): draw_fps_badge(), fps_meter_samples_half_second_windows(), FpsMeter, Time, update_fps_meter()

### Community 112 - "draw_tab_news"
Cohesion: 0.33
Nodes (9): draw_news_card(), draw_tab_news(), news_category_label(), news_filter_categories(), news_severity_colors(), Color32, String, Ui (+1 more)

### Community 113 - "Roadmap e lavoro aperto — 2026-12-25"
Cohesion: 0.22
Nodes (9): Aperte (18), Audit UI nativo (analisi statica), Blocco 5 — allineamento al web `573eaa5` (commit `e5deb6b`), Chiuse in questo giro, In attesa di approvazione (bloccano la chiusura), Issue GitHub (adattate al motore Rust il 2026-12-25), Lavoro di repository già chiuso in questo giro, Residui dichiarati nel track di migrazione (+1 more)

### Community 114 - "Sviluppo motore Rust nativo"
Cohesion: 0.25
Nodes (7): Checklist rapida, Comandi utili, Mappa moduli (sintesi), Quando usarla, Regole, Sviluppo motore Rust nativo, Trappole note

### Community 115 - "Documentazione GeoNexus"
Cohesion: 0.25
Nodes (8): Agenti, Decisioni (ADR), Documentazione GeoNexus, Documenti canonici (da leggere per primi), Documenti storici, Immagini storiche, Migrazione e specifiche, Regole di manutenzione della documentazione

### Community 116 - "Ricerca ecosistema — crate, tooling e supporto grafico (2026-12-24)"
Cohesion: 0.29
Nodes (7): 1. Dipendenze runtime già in uso, 2. Candidate per debug, grafica e strumenti Bevy 0.20, 3. Tooling di repository e qualità, 4. Bot dipendenze, 5. Grafica e asset esterni, 6. Sintesi decisionale, Ricerca ecosistema — crate, tooling e supporto grafico (2026-12-24)

### Community 117 - "Aggiornamento grafo dopo cambiamenti upstream/main"
Cohesion: 0.29
Nodes (6): Aggiornamento grafo dopo cambiamenti upstream/main, Comando obbligatorio, Integrazione nel workflow, Perché questa regola, Se il grafo non è utile, Verifica post-aggiornamento

### Community 118 - "Blocco 4 — Inventario shell, salvataggi, audio e comandi (estratto audit read-only)"
Cohesion: 0.29
Nodes (6): Blocco 4 — Inventario shell, salvataggi, audio e comandi (estratto audit read-only), Conteggio concetti, Design senza nuove dipendenze, File di riferimento, Gap principali, WIP da preservare

### Community 119 - "validate-agent-assets.py"
Cohesion: 0.52
Nodes (6): check_manifest(), check_rules(), check_skills(), main(), parse_frontmatter(), Path

### Community 120 - "AGENTS.md — GeoNexus (regole sempre attive)"
Cohesion: 0.33
Nodes (6): AGENTS.md — GeoNexus (regole sempre attive), Comandi rapidi (da `native/`), File chiave, Progetto, Regole non negoziabili (MUST / MUST NOT), Skill e regole

### Community 121 - "Setup agenti e Antigravity"
Cohesion: 0.33
Nodes (6): Comandi utili, Come usarle, Cosa carica Antigravity da solo, OpenCode / Claude / altri agenti, Setup agenti e Antigravity, Verifica in Antigravity (manuale, da fare una volta)

### Community 122 - "Dipendenze e supply chain"
Cohesion: 0.33
Nodes (6): `deny.toml` — policy, Dipendenze Cargo dirette (`native/Cargo.toml`), Dipendenze e supply chain, Politica per nuove dipendenze, Ricerca ecosistema, Tooling di repository (non dipendenze runtime)

### Community 123 - "Manutenzione documentazione"
Cohesion: 0.33
Nodes (5): Manutenzione documentazione, Mappa rapida, Procedura, Quando usarla, Regole

### Community 124 - "Issue e PR"
Cohesion: 0.33
Nodes (5): Branch e PR, Issue, Issue e PR, Quando usarla, Regole

### Community 125 - "Blocco 3 — Addendum all'inventario (delta verificati)"
Cohesion: 0.33
Nodes (5): (a) Concetti web mancanti o coperti male — nuovi ID, (b) Correzioni a righe/valori dell'inventario, Blocco 3 — Addendum all'inventario (delta verificati), (c) Test web: valori attesi mancanti / precisazioni, (d) Note per il nativo: come modellare storico, sparkline, diario, emiciclo con i dati esistenti

### Community 126 - "bug_report.md"
Cohesion: 0.33
Nodes (5): Ambiente, Atteso, Come riprodurlo, Cosa succede, Note

### Community 127 - "AudioSettings"
Cohesion: 0.18
Nodes (14): AudioAssets, clamp01(), drain_sfx_requests(), drone_bus_volume(), master_gain(), PendingPlay, PendingSfx, Handle (+6 more)

### Community 128 - "ADR 0002 — Asset agenti in `docs/` caricati da Antigravity via manifest"
Cohesion: 0.40
Nodes (5): ADR 0002 — Asset agenti in `docs/` caricati da Antigravity via manifest, Alternative scartate, Conseguenze, Contesto, Decisione

### Community 129 - "Contributing — regole di lavoro GeoNexus"
Cohesion: 0.40
Nodes (5): Contributing — regole di lavoro GeoNexus, Dove scrivere le cose, Flusso di lavoro, Igiene repository, Regole non negoziabili

### Community 130 - "Legacy TypeScript — congelato"
Cohesion: 0.40
Nodes (5): Cosa significa congelato, Cosa è congelato, Criteri per la rimozione fisica (non ancora eseguita), Legacy TypeScript — congelato, Perché

### Community 131 - "Radar dipendenze e strumenti"
Cohesion: 0.40
Nodes (4): Procedura, Quando usarla, Radar dipendenze e strumenti, Regole

### Community 132 - "Porting web → nativo (1-1)"
Cohesion: 0.40
Nodes (4): Porting web → nativo (1-1), Procedura, Quando usarla, Regole

### Community 133 - "Verifica visiva e manuale (QA nativo)"
Cohesion: 0.40
Nodes (4): Limiti e regole, Procedura, Quando usarla, Verifica visiva e manuale (QA nativo)

### Community 134 - "feature_request.md"
Cohesion: 0.40
Nodes (4): Comportamento web di riferimento (se esiste), Criteri di accettazione, Note, Obiettivo di gioco

### Community 135 - "pull_request_template.md"
Cohesion: 0.40
Nodes (4): Cosa cambia, Regole GeoNexus, Tipo, Verifica

### Community 136 - "Q: vedendo il progetto riesci a fare un clone ma con grafica alta e tutto già completo ?"
Cohesion: 0.40
Nodes (4): Answer, Outcome, Q: vedendo il progetto riesci a fare un clone ma con grafica alta e tutto già completo ?, Source Nodes

### Community 137 - "Q: Migliora l'attuale usando lo stesso motore e aggiungendo asset in blander o altro dobbiamo renderlo clamoroso"
Cohesion: 0.40
Nodes (4): Answer, Outcome, Q: Migliora l'attuale usando lo stesso motore e aggiungendo asset in blander o altro dobbiamo renderlo clamoroso, Source Nodes

### Community 139 - "ADR 0001 — Solo motore Rust, TypeScript congelato"
Cohesion: 0.50
Nodes (4): ADR 0001 — Solo motore Rust, TypeScript congelato, Conseguenze, Contesto, Decisione

### Community 140 - "WarRoomAudioPlugin"
Cohesion: 0.50
Nodes (3): App, Plugin, WarRoomAudioPlugin

### Community 141 - "GlobePlugin"
Cohesion: 0.50
Nodes (3): GlobePlugin, App, Plugin

### Community 142 - "prism_mesh"
Cohesion: 0.67
Nodes (3): prism_has_top_bottom_and_sides(), prism_mesh(), Mesh

### Community 143 - "PlanesPlugin"
Cohesion: 0.50
Nodes (3): PlanesPlugin, App, Plugin

### Community 144 - "CabinetDirectiveId"
Cohesion: 0.50
Nodes (3): App, Plugin, SettingsPlugin

### Community 145 - "RoutesPlugin"
Cohesion: 0.50
Nodes (3): RoutesPlugin, App, Plugin

### Community 146 - "ShipsPlugin"
Cohesion: 0.50
Nodes (3): App, Plugin, ShipsPlugin

## Knowledge Gaps
- **397 isolated node(s):** `BellPartial`, `ResourceMeta`, `RouteArc`, `SeaLabel`, `PlantBuildOption` (+392 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Work-memory lessons

**Preferred sources** — corroborated by past sessions; start here.
- `map.rs` (2× useful, score=1.999347747) _(code changed — re-verify)_
- `theme.rs` (2× useful, score=1.999347747) _(code changed — re-verify)_
- `GlobeGraphicsQuality` (2× useful, score=1.999347747) _(code changed — re-verify)_
- `GraphicsQuality` (2× useful, score=1.999347747) _(code changed — re-verify)_

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `NationEconomy` connect `NationEconomy` to `UI shell and panels`, `Simulation and politics`, `World 2026 data`, `Globe and geography`, `Saves and app runtime`, `Portable Node setup`, `CampaignState`, `IntelState`, `intelligence.ts`, `orbit_camera`, `economy.rs`, `cabinet.rs`, `war.ts`, `picking.rs`, `sync_routes`, `DiplomacyState`, `ActiveWars`, `campaign.rs`, `sync_trade_ships`, `diplomacyAdvanced.ts`, `events.rs`, `war.rs`, `audio.ts`, `SettingsModal.tsx`, `act`, `provinceLoader.ts`, `holdOfficialSummit`, `laws.rs`, `countries.rs`, `Nation`, `mandate.ts`, `systems.ts`, `PlantKind`, `attach_world_economies`, `CrisisModal.tsx`, `MapPlugin`, `WarRecord`, `admin1-json.d.ts`, `draw_tab_economy`, `advance_continuous_time`, `Ministry`, `MapMode`, `draw_outcome_modal`?**
  _High betweenness centrality (0.260) - this node is a cross-community bridge._
- **Why does `ActiveWars` connect `war.rs` to `UI shell and panels`, `cabinet.ts`, `World 2026 data`, `diplomacyAdvanced.ts`, `events.rs`, `advance_continuous_time`, `attach_world_economies`, `audio.ts`, `act`, `provinceLoader.ts`, `holdOfficialSummit`, `CampaignState`, `IntelState`, `war.ts`, `sync_routes`, `DiplomacyState`, `ActiveWars`, `campaign.ts`?**
  _High betweenness centrality (0.059) - this node is a cross-community bridge._
- **Why does `draw_nation_panel()` connect `intelligence.ts` to `UI shell and panels`, `Simulation and politics`, `Globe and geography`, `HOI4 map palette`, `TypeScript config`, `Portable Node setup`, `CampaignState`, `picking.rs`, `NationEconomy`, `audio.ts`, `SettingsModal.tsx`, `holdOfficialSummit`, `dependencies`, `systems.ts`, `GRAPH.md`, `PlantKind`, `CrisisModal.tsx`, `MapPlugin`, `WarRecord`, `draw_tab_economy`, `map_controls.rs`, `advance_continuous_time`, `MapMode`, `draw_outcome_modal`, `update_fps_meter`, `draw_tab_news`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **Are the 48 inferred relationships involving `draw_nation_panel()` (e.g. with `player_iso()` and `draw_fps_badge()`) actually correct?**
  _`draw_nation_panel()` has 48 INFERRED edges - model-reasoned connections that need verification._
- **What connects `BellPartial`, `ResourceMeta`, `RouteArc` to the rest of the system?**
  _397 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `UI shell and panels` be split into smaller, more focused modules?**
  _Cohesion score 0.13273001508295626 - nodes in this community are weakly interconnected._
- **Should `Windows EXE build` be split into smaller, more focused modules?**
  _Cohesion score 0.11764705882352941 - nodes in this community are weakly interconnected._