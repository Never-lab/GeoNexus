//! Ports and airports the player can build (#242, #244).

use super::{clamp, geo_distance_km, CountryLandIndex, NationEconomy};
use crate::countries::lat_lon_to_vec3;
use crate::sea::sea_path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HubKind {
    Port,
    Airport,
}

pub struct HubBlueprint {
    pub cost_b: f64,
    pub build_days: u32,
    /// Net monthly income once open, in billions.
    pub income_b: f64,
    /// Points of yearly growth once open.
    pub growth_pt: f64,
}

/// Hubs of one kind a country can own.
pub const MAX_HUBS: usize = 4;
/// Two hubs of the same kind cannot stand closer than this.
pub const HUB_SPACING_KM: f64 = 100.0;
/// How far from the sea a port can stand.
pub const PORT_RANGE_KM: f64 = 25.0;

impl HubKind {
    pub fn blueprint(self) -> HubBlueprint {
        match self {
            Self::Port => HubBlueprint {
                cost_b: 4.0,
                build_days: 240,
                income_b: 0.035,
                growth_pt: 0.06,
            },
            Self::Airport => HubBlueprint {
                cost_b: 3.0,
                build_days: 180,
                income_b: 0.03,
                growth_pt: 0.04,
            },
        }
    }

    /// Key of the placement mode on the map.
    pub fn key(self) -> &'static str {
        match self {
            Self::Port => "port",
            Self::Airport => "airport",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        [Self::Port, Self::Airport]
            .into_iter()
            .find(|kind| kind.key() == key)
    }

    pub fn label_it(self) -> &'static str {
        match self {
            Self::Port => "Porto",
            Self::Airport => "Aeroporto",
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hub {
    pub kind: HubKind,
    pub lat: f32,
    pub lon: f32,
    #[serde(default)]
    pub build_days_left: u32,
    /// Country at the other end of the route.
    #[serde(default)]
    pub partner_iso: Option<String>,
}

/// Name shown to the player for the country at the other end of a route.
pub(crate) fn partner_name(iso: &str) -> String {
    super::economy_for(iso).map_or_else(|| iso.to_string(), |nation| nation.name)
}

/// True when open sea lies within `PORT_RANGE_KM` of a point.
fn near_sea(lat: f32, lon: f32, land: &CountryLandIndex) -> bool {
    const BEARINGS: u32 = 16;
    let (lat, lon) = (f64::from(lat), f64::from(lon));
    let shrink = lat.to_radians().cos().max(0.1);
    [0.34, 0.67, 1.0].into_iter().any(|part| {
        let reach = PORT_RANGE_KM * part / 111.2;
        (0..BEARINGS).any(|i| {
            let (sin, cos) = (std::f64::consts::TAU * f64::from(i) / f64::from(BEARINGS)).sin_cos();
            !land.is_any_land(lon + reach * cos / shrink, lat + reach * sin)
        })
    })
}

impl NationEconomy {
    /// A hub works when it is built and its partner still trades with us.
    pub fn hub_is_open(&self, hub: &Hub) -> bool {
        hub.build_days_left == 0
            && hub
                .partner_iso
                .as_deref()
                .is_some_and(|iso| self.trades_with(iso))
    }

    /// What the map shows of the hubs: it changes when one opens or is rerouted.
    pub fn hubs_key(&self) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        for hub in &self.hubs {
            let partner = self.hub_is_open(hub).then_some(hub.partner_iso.as_deref());
            (hub.kind, hub.lat.to_bits(), hub.lon.to_bits()).hash(&mut hasher);
            (hub.build_days_left > 0, partner.flatten()).hash(&mut hasher);
        }
        hasher.finish()
    }

    /// How well a kind of hub works: sanctions slow ports, war and unrest keep
    /// tourists away.
    fn hub_activity(&self, kind: HubKind) -> f64 {
        match kind {
            HubKind::Port => (1.0 - self.sanction_trade * 0.3).clamp(0.4, 1.0),
            HubKind::Airport if self.war_count > 0.0 => 0.0,
            HubKind::Airport => 1.0 - clamp(self.unrest_pct, 0.0, 100.0) / 100.0,
        }
    }

    fn sum_hubs(&self, kind: HubKind, value: f64) -> f64 {
        let open = self
            .hubs
            .iter()
            .filter(|hub| hub.kind == kind && self.hub_is_open(hub))
            .count();
        open as f64 * value * self.hub_activity(kind)
    }

    pub fn hub_growth_points(&self, kind: HubKind) -> f64 {
        self.sum_hubs(kind, kind.blueprint().growth_pt)
    }

    pub fn hub_income_b(&self) -> f64 {
        [HubKind::Port, HubKind::Airport]
            .map(|kind| self.sum_hubs(kind, kind.blueprint().income_b))
            .iter()
            .sum()
    }

    /// Partner for a hub at a site: one without a hub of this kind when there
    /// is one, and for ports one that ships can reach.
    fn pick_hub_partner(&self, kind: HubKind, lat: f32, lon: f32) -> Option<String> {
        let served = |iso: &str| {
            self.hubs
                .iter()
                .any(|hub| hub.kind == kind && hub.partner_iso.as_deref() == Some(iso))
        };
        let from = lat_lon_to_vec3(lat, lon, 1.0);
        let reachable = |iso: &str| {
            kind == HubKind::Airport
                || super::economy_for(iso).is_some_and(|partner| {
                    let to = lat_lon_to_vec3(partner.lat as f32, partner.lon as f32, 1.0);
                    sea_path(from, to).is_some()
                })
        };
        let (taken, free): (Vec<&String>, Vec<&String>) =
            self.partner_isos().iter().partition(|iso| served(iso));
        free.into_iter()
            .chain(taken)
            .find(|iso| reachable(iso))
            .cloned()
    }

    /// One day of work. Returns the hubs that opened today.
    pub(super) fn advance_hubs(&mut self) -> Vec<Hub> {
        let mut opened = Vec::new();
        for hub in &mut self.hubs {
            if hub.build_days_left > 0 {
                hub.build_days_left -= 1;
                if hub.build_days_left == 0 {
                    opened.push(hub.clone());
                }
            }
        }
        opened
    }

    /// Hubs that lost their partner look for another one.
    pub(super) fn reroute_hubs(&mut self) {
        for index in 0..self.hubs.len() {
            let hub = &self.hubs[index];
            let lost = hub
                .partner_iso
                .as_deref()
                .is_none_or(|iso| !self.trades_with(iso));
            if lost {
                let partner = self.pick_hub_partner(hub.kind, hub.lat, hub.lon);
                self.hubs[index].partner_iso = partner;
            }
        }
    }

    /// Conquest: a share of the loser's hubs changes hands, like its plants.
    pub(super) fn take_hubs(&mut self, loser: &mut NationEconomy, share: f64) {
        let count = (loser.hubs.len() as f64 * share.min(1.0)).round() as usize;
        self.hubs.extend(loser.hubs.drain(..count));
        self.reroute_hubs();
    }

    /// How many times the investments have made the towns grow (#242). A
    /// 12-month plan in agriculture or industry is worth two steps.
    pub fn urban_steps(&self) -> u32 {
        const STEP: f64 = 0.09;
        let growth: f64 = (0..super::SECTOR_NAMES.len())
            .map(|sector| self.sector_growth(sector))
            .sum();
        // The boosts are sums of decimals: 0.09 can be 0.08999.
        (growth / STEP + 1e-6).floor() as u32
    }
}

/// Spot on the player's coast closest to a point, for a port. The point can be
/// inland or out at sea, up to `REACH_KM` away.
pub fn port_site_near(
    (lat, lon): (f32, f32),
    owned: impl Fn(f32, f32) -> bool,
    land: &CountryLandIndex,
) -> Option<(f32, f32)> {
    const REACH_KM: f32 = 120.0;
    const STEP_KM: f32 = 10.0;
    const BEARINGS: u32 = 16;
    let dry = |(lat, lon): (f32, f32)| land.is_any_land(f64::from(lon), f64::from(lat));
    let shrink = lat.to_radians().cos().max(0.1);
    let at = |bearing: u32, ring: u32| {
        let (sin, cos) = (std::f32::consts::TAU * bearing as f32 / BEARINGS as f32).sin_cos();
        let reach = ring as f32 * STEP_KM / 111.2;
        (lat + reach * sin, lon + reach * cos / shrink)
    };
    let inland = dry((lat, lon));
    (1..=(REACH_KM / STEP_KM) as u32)
        .flat_map(|ring| (0..BEARINGS).map(move |bearing| (bearing, ring)))
        .filter_map(|(bearing, ring)| {
            let site = at(bearing, ring);
            if inland {
                // The sea starts here: the port goes one step back.
                (!dry(site)).then(|| at(bearing, ring - 1))
            } else {
                Some(site)
            }
        })
        .find(|&(lat, lon)| owned(lat, lon) && near_sea(lat, lon, land))
}

/// Why the player cannot build a hub at a point, if so.
pub fn hub_site_problem(
    nation: &NationEconomy,
    kind: HubKind,
    (lat, lon): (f32, f32),
    on_owned_land: bool,
    land: &CountryLandIndex,
) -> Option<String> {
    let name = kind.label_it();
    if !on_owned_land {
        return Some("Sito fuori dal tuo territorio: scegli un punto sulla terraferma.".into());
    }
    if nation.treasury_b <= -30.0 {
        return Some("Cassa oltre il limite di debito".into());
    }
    let same = || nation.hubs.iter().filter(|hub| hub.kind == kind);
    if same().count() >= MAX_HUBS {
        return Some(format!("{name}: hai già il massimo di {MAX_HUBS}."));
    }
    let too_close = same().any(|hub| {
        geo_distance_km(
            f64::from(hub.lat),
            f64::from(hub.lon),
            f64::from(lat),
            f64::from(lon),
        ) < HUB_SPACING_KM
    });
    if too_close {
        return Some(format!(
            "{name}: ne hai già uno a meno di {HUB_SPACING_KM:.0} km."
        ));
    }
    if kind == HubKind::Port && !near_sea(lat, lon, land) {
        return Some(format!(
            "Un porto va costruito sulla costa, entro {PORT_RANGE_KM:.0} km dal mare."
        ));
    }
    None
}

/// Starts a port or an airport for the player.
pub fn build_player_hub(
    player: &str,
    nations: &mut [NationEconomy],
    kind: HubKind,
    (lat, lon): (f32, f32),
    government: bool,
    land: &CountryLandIndex,
) -> Result<String, String> {
    if !government {
        return Err("Solo il governo può costruire porti e aeroporti.".into());
    }
    let Some(index) = nations.iter().position(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    if !lat.is_finite() || !lon.is_finite() {
        return Err("Punto non valido.".into());
    }
    let owned = |iso: &str| land.contains_point(iso, f64::from(lon), f64::from(lat));
    let on_owned_land = owned(player)
        || nations
            .iter()
            .any(|n| n.annexed && n.controller_iso == player && owned(&n.iso_num));
    let nation = &mut nations[index];
    if let Some(problem) = hub_site_problem(nation, kind, (lat, lon), on_owned_land, land) {
        return Err(problem);
    }
    let name = kind.label_it();
    let Some(partner) = nation.pick_hub_partner(kind, lat, lon) else {
        return Err(match kind {
            HubKind::Port => "Nessun partner commerciale raggiungibile via mare da qui.".into(),
            HubKind::Airport => "Serve almeno un partner commerciale.".into(),
        });
    };
    let plan = kind.blueprint();
    nation.pay_for_site(plan.cost_b);
    let message = format!(
        "{name} in cantiere: {} giorni, rotta verso {}.",
        plan.build_days,
        partner_name(&partner)
    );
    nation.hubs.push(Hub {
        kind,
        lat,
        lon,
        build_days_left: plan.build_days,
        partner_iso: Some(partner),
    });
    Ok(message)
}
