//! Major cities (capoluoghi) per nation — strictly capped at `MAX_CITIES_PER_NATION` (5).
//!
//! Major nations use a curated list of real capoluoghi with accurate coordinates;
//! every other nation derives up to 5 entries from its capital + largest distinct
//! admin-1 regional anchors in `admin1.json`.

use std::collections::{BTreeMap, HashSet};

use bevy::prelude::*;

use crate::map::{province_anchor, ProvinceShape};

pub const MAX_CITIES_PER_NATION: usize = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct CityAnchor {
    pub iso_num: String,
    pub name: String,
    pub lat: f32,
    pub lon: f32,
    pub is_capital: bool,
    /// Strategic visual tier: 1 = Major powers / primary hubs, 2 = Regional
    /// centers, 3 = Minor capitals (shown only when zoomed in close so the map
    /// never floods with red dots across smaller states).
    pub tier: u8,
}

#[derive(Resource, Default, Clone, Debug)]
pub struct WorldCities {
    pub cities: Vec<CityAnchor>,
    /// Towns of the player's nation as they stand on the map, for the labels.
    pub grown: Vec<CityAnchor>,
    /// Places where each nation can grow new towns, the largest region first.
    sites: BTreeMap<String, Vec<CityAnchor>>,
}

/// New towns a nation can grow beside its main cities.
pub const MAX_NEW_TOWNS: usize = 12;
/// Towns keep this distance, in degrees, from every other city.
const TOWN_SPACING_DEG: f32 = 0.8;
/// A port or an airport makes the closest site within this distance grow.
const HUB_TOWN_KM: f64 = 300.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TownLevel {
    Village,
    Town,
    City,
}

impl TownLevel {
    fn from_points(points: u32) -> Option<Self> {
        match points {
            0 => None,
            1..=3 => Some(Self::Village),
            4..=6 => Some(Self::Town),
            _ => Some(Self::City),
        }
    }
}

impl WorldCities {
    /// Towns grown by investments, ports and airports. It depends only on the
    /// economy, so saves do not store it and older saves need nothing (#242).
    pub fn grown_towns(
        &self,
        nation: &crate::economy::NationEconomy,
        land: Option<&crate::countries::CountryLandIndex>,
    ) -> Vec<(&CityAnchor, TownLevel)> {
        let Some(sites) = self.sites.get(&nation.iso_num) else {
            return Vec::new();
        };
        // The centre of an archipelago can fall into the sea.
        let sites: Vec<&CityAnchor> = sites
            .iter()
            .filter(|site| {
                land.is_none_or(|land| {
                    land.contains_point(&site.iso_num, f64::from(site.lon), f64::from(site.lat))
                })
            })
            .collect();
        let steps = nation.urban_steps();
        // A new site every second step, while the ones before keep growing.
        let mut points: Vec<u32> = (0..sites.len() as u32)
            .map(|index| steps.saturating_sub(index * 2))
            .collect();
        for hub in nation.hubs.iter().filter(|hub| hub.build_days_left == 0) {
            let distance = |site: &CityAnchor| {
                crate::economy::geo_distance_km(
                    f64::from(hub.lat),
                    f64::from(hub.lon),
                    f64::from(site.lat),
                    f64::from(site.lon),
                )
            };
            let closest = sites
                .iter()
                .enumerate()
                .map(|(index, site)| (index, distance(site)))
                .filter(|(_, km)| *km <= HUB_TOWN_KM)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((index, _)) = closest {
                points[index] += 3;
            }
        }
        sites
            .into_iter()
            .zip(points)
            .filter_map(|(site, points)| Some((site, TownLevel::from_points(points)?)))
            .collect()
    }

    fn town_sites(
        iso: &str,
        cities: &[CityAnchor],
        regions: &[(String, f32, f32, f64)],
    ) -> Vec<CityAnchor> {
        let mut sites: Vec<CityAnchor> = Vec::new();
        for (name, lat, lon, _) in regions {
            if sites.len() >= MAX_NEW_TOWNS {
                break;
            }
            let name = name.trim();
            let crowded = cities
                .iter()
                .filter(|city| city.iso_num == iso)
                .chain(&sites)
                .any(|c| (c.lat - lat).hypot(c.lon - lon) < TOWN_SPACING_DEG);
            if name.is_empty() || crowded {
                continue;
            }
            sites.push(CityAnchor {
                iso_num: iso.to_string(),
                name: name.to_string(),
                lat: *lat,
                lon: *lon,
                is_capital: false,
                tier: 3,
            });
        }
        sites
    }

    /// Build the complete per-nation city list (at most `MAX_CITIES_PER_NATION`
    /// cities for each of the 173 nations).
    pub fn build(provinces: &[ProvinceShape]) -> Self {
        let mut by_iso2: BTreeMap<String, Vec<(String, f32, f32, f64)>> = BTreeMap::new();
        for p in provinces {
            if p.iso2.is_empty() {
                continue;
            }
            let anchor = province_anchor(p);
            by_iso2
                .entry(p.iso2.to_ascii_uppercase())
                .or_default()
                .push(anchor);
        }
        for list in by_iso2.values_mut() {
            list.sort_by(|a, b| b.3.total_cmp(&a.3));
        }

        let mut cities = Vec::new();
        for brief in crate::economy::world_briefs() {
            let iso = brief.iso_num.as_str();
            let major_power = brief.gdp_b >= 450.0
                || matches!(
                    iso,
                    "380"
                        | "250"
                        | "724"
                        | "276"
                        | "826"
                        | "840"
                        | "643"
                        | "156"
                        | "392"
                        | "356"
                        | "076"
                        | "124"
                        | "036"
                        | "616"
                        | "804"
                        | "792"
                        | "682"
                        | "410"
                        | "484"
                        | "032"
                        | "360"
                        | "710"
                        | "818"
                        | "566"
                        | "364"
                );
            let regional_power = brief.gdp_b >= 160.0;
            if let Some(curated) = curated_cities(iso) {
                let cap_limit = if major_power {
                    MAX_CITIES_PER_NATION
                } else if regional_power {
                    3
                } else {
                    2
                };
                for &(name, lat, lon, is_capital) in curated.iter().take(cap_limit) {
                    let tier = if major_power {
                        1
                    } else if is_capital || regional_power {
                        2
                    } else {
                        3
                    };
                    cities.push(CityAnchor {
                        iso_num: brief.iso_num.clone(),
                        name: name.to_string(),
                        lat,
                        lon,
                        is_capital,
                        tier,
                    });
                }
                continue;
            }

            // Non-curated nations: keep the world clean and uncluttered — only
            // mid-size regional economies get a second city; smaller states get
            // their capital alone (tier 3, revealed only at close zoom).
            let target_limit = if regional_power { 2 } else { 1 };
            let mut nation_cities: Vec<CityAnchor> = Vec::with_capacity(target_limit);
            let mut seen_names: HashSet<String> = HashSet::new();

            // 1. Add real capital if it is not a generic "Capitale (...)" placeholder.
            let cap_trimmed = brief.capital.trim();
            if !cap_trimmed.is_empty() && !cap_trimmed.starts_with("Capitale (") {
                if let Some(econ) = crate::economy::economy_for(iso) {
                    seen_names.insert(cap_trimmed.to_lowercase());
                    nation_cities.push(CityAnchor {
                        iso_num: brief.iso_num.clone(),
                        name: cap_trimmed.to_string(),
                        lat: econ.lat as f32,
                        lon: econ.lon as f32,
                        is_capital: true,
                        tier: if regional_power { 2 } else { 3 },
                    });
                }
            }

            // 2. Fill up to target_limit using largest distinct admin-1 anchors.
            if let Some(iso2) = iso_num_to_iso2(iso) {
                if let Some(regions) = by_iso2.get(iso2) {
                    for (name, lat, lon, _) in regions {
                        if nation_cities.len() >= target_limit {
                            break;
                        }
                        let trimmed = name.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        let key = trimmed.to_lowercase();
                        if seen_names.contains(&key) {
                            continue;
                        }
                        // Avoid stacking a regional label directly on top of an already-added city.
                        let too_close = nation_cities
                            .iter()
                            .any(|c| (c.lat - *lat).hypot(c.lon - *lon) < 0.35);
                        if too_close {
                            continue;
                        }
                        seen_names.insert(key);
                        let is_cap = nation_cities.is_empty();
                        nation_cities.push(CityAnchor {
                            iso_num: brief.iso_num.clone(),
                            name: trimmed.to_string(),
                            lat: *lat,
                            lon: *lon,
                            is_capital: is_cap,
                            tier: if regional_power { 2 } else { 3 },
                        });
                    }
                }
            }

            // 3. Fallback if still empty (micro-territories without admin-1 regions).
            if nation_cities.is_empty() {
                if let Some(econ) = crate::economy::economy_for(iso) {
                    let label = if !cap_trimmed.is_empty() && !cap_trimmed.starts_with("Capitale (")
                    {
                        cap_trimmed.to_string()
                    } else {
                        brief.name.clone()
                    };
                    nation_cities.push(CityAnchor {
                        iso_num: brief.iso_num.clone(),
                        name: label,
                        lat: econ.lat as f32,
                        lon: econ.lon as f32,
                        is_capital: true,
                        tier: 3,
                    });
                }
            }

            nation_cities.truncate(MAX_CITIES_PER_NATION);
            cities.extend(nation_cities);
        }

        let sites = crate::economy::world_isos()
            .filter_map(|iso| {
                let regions = by_iso2.get(iso_num_to_iso2(iso)?)?;
                Some((iso.to_string(), Self::town_sites(iso, &cities, regions)))
            })
            .collect();
        Self {
            cities,
            grown: Vec::new(),
            sites,
        }
    }
}

/// Curated capoluoghi (strictly <= 5 per nation): `(name, lat, lon, is_capital)`.
fn curated_cities(iso_num: &str) -> Option<&'static [(&'static str, f32, f32, bool)]> {
    Some(match iso_num {
        // Europa occidentale e mediterranea
        "380" => &[
            ("Roma", 41.90, 12.50, true),
            ("Milano", 45.46, 9.19, false),
            ("Torino", 45.07, 7.69, false),
            ("Napoli", 40.85, 14.27, false),
            ("Palermo", 38.12, 13.36, false),
        ],
        "250" => &[
            ("Parigi", 48.86, 2.35, true),
            ("Lione", 45.76, 4.84, false),
            ("Marsiglia", 43.30, 5.37, false),
            ("Lille", 50.63, 3.06, false),
            ("Bordeaux", 44.84, -0.58, false),
        ],
        "724" => &[
            ("Madrid", 40.42, -3.70, true),
            ("Barcellona", 41.39, 2.17, false),
            ("Valencia", 39.47, -0.38, false),
            ("Siviglia", 37.39, -5.98, false),
            ("Bilbao", 43.26, -2.93, false),
        ],
        "276" => &[
            ("Berlino", 52.52, 13.40, true),
            ("Monaco", 48.14, 11.58, false),
            ("Amburgo", 53.55, 9.99, false),
            ("Francoforte", 50.11, 8.68, false),
            ("Colonia", 50.94, 6.96, false),
        ],
        "826" => &[
            ("Londra", 51.51, -0.13, true),
            ("Manchester", 53.48, -2.24, false),
            ("Birmingham", 52.49, -1.89, false),
            ("Edimburgo", 55.95, -3.19, false),
            ("Belfast", 54.60, -5.93, false),
        ],
        "372" => &[
            ("Dublino", 53.35, -6.26, true),
            ("Cork", 51.90, -8.47, false),
            ("Galway", 53.27, -9.05, false),
            ("Limerick", 52.66, -8.63, false),
            ("Waterford", 52.26, -7.11, false),
        ],
        "620" => &[
            ("Lisbona", 38.72, -9.14, true),
            ("Porto", 41.16, -8.63, false),
            ("Coimbra", 40.21, -8.43, false),
            ("Braga", 41.55, -8.43, false),
            ("Faro", 37.02, -7.93, false),
        ],
        "528" => &[
            ("Amsterdam", 52.37, 4.90, true),
            ("Rotterdam", 51.92, 4.48, false),
            ("L'Aia", 52.07, 4.30, false),
            ("Utrecht", 52.09, 5.12, false),
            ("Eindhoven", 51.44, 5.47, false),
        ],
        "056" => &[
            ("Bruxelles", 50.85, 4.35, true),
            ("Anversa", 51.22, 4.40, false),
            ("Gand", 51.05, 3.72, false),
            ("Liegi", 50.63, 5.57, false),
            ("Charleroi", 50.41, 4.44, false),
        ],
        "756" => &[
            ("Berna", 46.95, 7.45, true),
            ("Zurigo", 47.37, 8.54, false),
            ("Ginevra", 46.20, 6.14, false),
            ("Basilea", 47.56, 7.59, false),
            ("Lugano", 46.00, 8.95, false),
        ],
        "040" => &[
            ("Vienna", 48.21, 16.37, true),
            ("Graz", 47.07, 15.44, false),
            ("Linz", 48.31, 14.29, false),
            ("Salisburgo", 47.81, 13.06, false),
            ("Innsbruck", 47.27, 11.40, false),
        ],
        "616" => &[
            ("Varsavia", 52.23, 21.01, true),
            ("Cracovia", 50.06, 19.94, false),
            ("Danzica", 54.35, 18.65, false),
            ("Breslavia", 51.11, 17.04, false),
            ("Poznan", 52.41, 16.93, false),
        ],
        "203" => &[
            ("Praga", 50.08, 14.44, true),
            ("Brno", 49.20, 16.61, false),
            ("Ostrava", 49.82, 18.26, false),
            ("Plzen", 49.74, 13.38, false),
        ],
        "348" => &[
            ("Budapest", 47.50, 19.04, true),
            ("Debrecen", 47.53, 21.63, false),
            ("Szeged", 46.25, 20.14, false),
            ("Miskolc", 48.10, 20.78, false),
            ("Pecs", 46.07, 18.23, false),
        ],
        "642" => &[
            ("Bucarest", 44.43, 26.10, true),
            ("Cluj-Napoca", 46.77, 23.62, false),
            ("Timisoara", 45.75, 21.23, false),
            ("Iasi", 47.16, 27.59, false),
            ("Costanza", 44.16, 28.63, false),
        ],
        "300" => &[
            ("Atene", 37.98, 23.73, true),
            ("Salonicco", 40.64, 22.94, false),
            ("Patrasso", 38.25, 21.73, false),
            ("Candia", 35.34, 25.14, false),
            ("Larissa", 39.64, 22.42, false),
        ],
        "100" => &[
            ("Sofia", 42.70, 23.32, true),
            ("Plovdiv", 42.14, 24.75, false),
            ("Varna", 43.21, 27.92, false),
            ("Burgas", 42.50, 27.46, false),
        ],
        "191" => &[
            ("Zagabria", 45.81, 15.98, true),
            ("Spalato", 43.51, 16.44, false),
            ("Fiume", 45.33, 14.44, false),
            ("Osijek", 45.55, 18.69, false),
        ],
        "688" => &[
            ("Belgrado", 44.79, 20.45, true),
            ("Novi Sad", 45.27, 19.83, false),
            ("Nis", 43.32, 21.90, false),
            ("Kragujevac", 44.01, 20.91, false),
        ],
        "752" => &[
            ("Stoccolma", 59.33, 18.07, true),
            ("Goteborg", 57.71, 11.97, false),
            ("Malmo", 55.60, 13.00, false),
            ("Uppsala", 59.86, 17.64, false),
            ("Umea", 63.83, 20.26, false),
        ],
        "578" => &[
            ("Oslo", 59.91, 10.75, true),
            ("Bergen", 60.39, 5.32, false),
            ("Trondheim", 63.43, 10.40, false),
            ("Stavanger", 58.97, 5.73, false),
            ("Tromso", 69.65, 18.96, false),
        ],
        "246" => &[
            ("Helsinki", 60.17, 24.94, true),
            ("Tampere", 61.50, 23.76, false),
            ("Turku", 60.45, 22.27, false),
            ("Oulu", 65.01, 25.47, false),
            ("Rovaniemi", 66.50, 25.73, false),
        ],
        "208" => &[
            ("Copenaghen", 55.68, 12.57, true),
            ("Aarhus", 56.16, 10.20, false),
            ("Odense", 55.40, 10.40, false),
            ("Aalborg", 57.05, 9.92, false),
        ],
        "804" => &[
            ("Kyiv", 50.45, 30.52, true),
            ("Kharkiv", 49.99, 36.23, false),
            ("Odessa", 46.48, 30.72, false),
            ("Dnipro", 48.46, 35.05, false),
            ("Leopoli", 49.84, 24.03, false),
        ],
        "643" => &[
            ("Mosca", 55.76, 37.62, true),
            ("San Pietroburgo", 59.93, 30.36, false),
            ("Novosibirsk", 55.01, 82.93, false),
            ("Ekaterinburg", 56.84, 60.60, false),
            ("Vladivostok", 43.12, 131.89, false),
        ],
        "792" => &[
            ("Ankara", 39.93, 32.86, true),
            ("Istanbul", 41.01, 28.98, false),
            ("Smirne", 38.42, 27.14, false),
            ("Bursa", 40.19, 29.06, false),
            ("Antalya", 36.90, 30.71, false),
        ],
        // Americhe
        "840" => &[
            ("Washington D.C.", 38.91, -77.04, true),
            ("New York", 40.71, -74.01, false),
            ("Los Angeles", 34.05, -118.24, false),
            ("Chicago", 41.88, -87.63, false),
            ("Houston", 29.76, -95.37, false),
        ],
        "124" => &[
            ("Ottawa", 45.42, -75.70, true),
            ("Toronto", 43.65, -79.38, false),
            ("Montreal", 45.50, -73.57, false),
            ("Vancouver", 49.28, -123.12, false),
            ("Calgary", 51.05, -114.07, false),
        ],
        "484" => &[
            ("Città del Messico", 19.43, -99.13, true),
            ("Guadalajara", 20.66, -103.35, false),
            ("Monterrey", 25.69, -100.32, false),
            ("Puebla", 19.04, -98.21, false),
            ("Tijuana", 32.51, -117.04, false),
        ],
        "076" => &[
            ("Brasilia", -15.79, -47.88, true),
            ("San Paolo", -23.55, -46.63, false),
            ("Rio de Janeiro", -22.91, -43.17, false),
            ("Salvador", -12.97, -38.50, false),
            ("Manaus", -3.12, -60.02, false),
        ],
        "032" => &[
            ("Buenos Aires", -34.60, -58.38, true),
            ("Cordoba", -31.42, -64.18, false),
            ("Rosario", -32.95, -60.64, false),
            ("Mendoza", -32.89, -68.85, false),
            ("Ushuaia", -54.80, -68.30, false),
        ],
        "170" => &[
            ("Bogotà", 4.71, -74.07, true),
            ("Medellin", 6.24, -75.58, false),
            ("Cali", 3.45, -76.53, false),
            ("Barranquilla", 10.96, -74.80, false),
            ("Cartagena", 10.39, -75.48, false),
        ],
        "152" => &[
            ("Santiago", -33.45, -70.67, true),
            ("Valparaiso", -33.05, -71.61, false),
            ("Concepcion", -36.82, -73.05, false),
            ("Antofagasta", -23.65, -70.40, false),
            ("Punta Arenas", -53.16, -70.92, false),
        ],
        "604" => &[
            ("Lima", -12.05, -77.04, true),
            ("Arequipa", -16.41, -71.54, false),
            ("Trujillo", -8.11, -79.03, false),
            ("Cusco", -13.53, -71.97, false),
            ("Iquitos", -3.75, -73.25, false),
        ],
        // Asia e Oceania
        "156" => &[
            ("Pechino", 39.90, 116.41, true),
            ("Shanghai", 31.23, 121.47, false),
            ("Shenzhen", 22.54, 114.06, false),
            ("Chengdu", 30.57, 104.07, false),
            ("Canton", 23.13, 113.26, false),
        ],
        "392" => &[
            ("Tokyo", 35.68, 139.65, true),
            ("Osaka", 34.69, 135.50, false),
            ("Nagoya", 35.18, 136.91, false),
            ("Sapporo", 43.06, 141.35, false),
            ("Fukuoka", 33.59, 130.40, false),
        ],
        "410" => &[
            ("Seul", 37.57, 126.98, true),
            ("Busan", 35.18, 129.08, false),
            ("Incheon", 37.46, 126.71, false),
            ("Daegu", 35.87, 128.60, false),
            ("Daejeon", 36.35, 127.38, false),
        ],
        "356" => &[
            ("Nuova Delhi", 28.61, 77.21, true),
            ("Mumbai", 19.08, 72.88, false),
            ("Bangalore", 12.97, 77.59, false),
            ("Calcutta", 22.57, 88.36, false),
            ("Chennai", 13.08, 80.27, false),
        ],
        "360" => &[
            ("Giacarta", -6.21, 106.85, true),
            ("Surabaya", -7.25, 112.75, false),
            ("Bandung", -6.91, 107.62, false),
            ("Medan", 3.59, 98.67, false),
            ("Makassar", -5.14, 119.43, false),
        ],
        "036" => &[
            ("Canberra", -35.28, 149.13, true),
            ("Sydney", -33.87, 151.21, false),
            ("Melbourne", -37.81, 144.96, false),
            ("Brisbane", -27.47, 153.03, false),
            ("Perth", -31.95, 115.86, false),
        ],
        "554" => &[
            ("Wellington", -41.29, 174.78, true),
            ("Auckland", -36.85, 174.76, false),
            ("Christchurch", -43.53, 172.64, false),
            ("Hamilton", -37.79, 175.28, false),
            ("Dunedin", -45.87, 170.50, false),
        ],
        "586" => &[
            ("Islamabad", 33.69, 73.04, true),
            ("Karachi", 24.86, 67.01, false),
            ("Lahore", 31.55, 74.36, false),
            ("Faisalabad", 31.42, 73.08, false),
            ("Peshawar", 34.02, 71.52, false),
        ],
        "704" => &[
            ("Hanoi", 21.03, 105.85, true),
            ("Ho Chi Minh", 10.82, 106.63, false),
            ("Da Nang", 16.05, 108.20, false),
            ("Hai Phong", 20.84, 106.69, false),
            ("Can Tho", 10.04, 105.75, false),
        ],
        "764" => &[
            ("Bangkok", 13.76, 100.50, true),
            ("Chiang Mai", 18.79, 98.99, false),
            ("Phuket", 7.88, 98.39, false),
            ("Pattaya", 12.93, 100.88, false),
            ("Khon Kaen", 16.44, 102.83, false),
        ],
        "608" => &[
            ("Manila", 14.60, 120.98, true),
            ("Cebu", 10.32, 123.89, false),
            ("Davao", 7.19, 125.46, false),
            ("Iloilo", 10.72, 122.56, false),
            ("Zamboanga", 6.92, 122.08, false),
        ],
        "398" => &[
            ("Astana", 51.17, 71.45, true),
            ("Almaty", 43.24, 76.89, false),
            ("Shymkent", 42.34, 69.59, false),
            ("Karaganda", 49.80, 73.11, false),
            ("Aktobe", 50.28, 57.17, false),
        ],
        // Medio Oriente e Africa
        "682" => &[
            ("Riad", 24.71, 46.68, true),
            ("Gedda", 21.49, 39.19, false),
            ("Dammam", 26.42, 50.09, false),
            ("La Mecca", 21.39, 39.86, false),
            ("Medina", 24.52, 39.57, false),
        ],
        "364" => &[
            ("Teheran", 35.69, 51.39, true),
            ("Mashhad", 36.30, 59.61, false),
            ("Esfahan", 32.65, 51.67, false),
            ("Shiraz", 29.59, 52.58, false),
            ("Tabriz", 38.08, 46.29, false),
        ],
        "376" => &[
            ("Gerusalemme", 31.77, 35.21, true),
            ("Tel Aviv", 32.09, 34.78, false),
            ("Haifa", 32.79, 34.99, false),
            ("Be'er Sheva", 31.25, 34.79, false),
            ("Eilat", 29.56, 34.95, false),
        ],
        "784" => &[
            ("Abu Dhabi", 24.45, 54.38, true),
            ("Dubai", 25.20, 55.27, false),
            ("Sharjah", 25.35, 55.42, false),
            ("Al Ain", 24.21, 55.74, false),
        ],
        "818" => &[
            ("Il Cairo", 30.04, 31.24, true),
            ("Alessandria", 31.20, 29.92, false),
            ("Luxor", 25.69, 32.64, false),
            ("Assuan", 24.09, 32.90, false),
            ("Porto Said", 31.26, 32.30, false),
        ],
        "504" => &[
            ("Rabat", 34.02, -6.84, true),
            ("Casablanca", 33.57, -7.59, false),
            ("Marrakech", 31.63, -7.98, false),
            ("Fes", 34.02, -5.01, false),
            ("Tangeri", 35.76, -5.83, false),
        ],
        "012" => &[
            ("Algeri", 36.75, 3.06, true),
            ("Orano", 35.70, -0.63, false),
            ("Costantina", 36.37, 6.61, false),
            ("Annaba", 36.90, 7.77, false),
            ("Tamanrasset", 22.79, 5.52, false),
        ],
        "710" => &[
            ("Pretoria", -25.75, 28.19, true),
            ("Johannesburg", -26.20, 28.05, false),
            ("Città del Capo", -33.92, 18.42, false),
            ("Durban", -29.86, 31.02, false),
            ("Port Elizabeth", -33.96, 25.60, false),
        ],
        "566" => &[
            ("Abuja", 9.08, 7.40, true),
            ("Lagos", 6.52, 3.38, false),
            ("Kano", 12.00, 8.59, false),
            ("Ibadan", 7.38, 3.95, false),
            ("Port Harcourt", 4.82, 7.05, false),
        ],
        "231" => &[
            ("Addis Abeba", 9.03, 38.74, true),
            ("Dire Daua", 9.60, 41.86, false),
            ("Macallè", 13.50, 39.47, false),
            ("Gondar", 12.60, 37.47, false),
            ("Bahir Dar", 11.57, 37.36, false),
        ],
        "404" => &[
            ("Nairobi", -1.29, 36.82, true),
            ("Mombasa", -4.04, 39.67, false),
            ("Kisumu", -0.09, 34.77, false),
            ("Nakuru", -0.30, 36.08, false),
            ("Eldoret", 0.51, 35.27, false),
        ],
        _ => return None,
    })
}

/// ISO-3166 numeric (3-digit) to alpha-2 mapping used to match `admin1.json`
/// regional anchors for nations without a curated city list.
pub(crate) fn iso_num_to_iso2(iso_num: &str) -> Option<&'static str> {
    Some(match iso_num {
        "004" => "AF",
        "008" => "AL",
        "012" => "DZ",
        "024" => "AO",
        "031" => "AZ",
        "032" => "AR",
        "036" => "AU",
        "040" => "AT",
        "044" => "BS",
        "050" => "BD",
        "051" => "AM",
        "056" => "BE",
        "064" => "BT",
        "068" => "BO",
        "070" => "BA",
        "072" => "BW",
        "076" => "BR",
        "084" => "BZ",
        "090" => "SB",
        "096" => "BN",
        "100" => "BG",
        "104" => "MM",
        "108" => "BI",
        "112" => "BY",
        "116" => "KH",
        "120" => "CM",
        "124" => "CA",
        "140" => "CF",
        "144" => "LK",
        "148" => "TD",
        "152" => "CL",
        "156" => "CN",
        "158" => "TW",
        "170" => "CO",
        "178" => "CG",
        "180" => "CD",
        "188" => "CR",
        "191" => "HR",
        "192" => "CU",
        "196" => "CY",
        "203" => "CZ",
        "204" => "BJ",
        "208" => "DK",
        "214" => "DO",
        "218" => "EC",
        "222" => "SV",
        "226" => "GQ",
        "231" => "ET",
        "232" => "ER",
        "233" => "EE",
        "238" => "FK",
        "242" => "FJ",
        "246" => "FI",
        "250" => "FR",
        "260" => "TF",
        "262" => "DJ",
        "266" => "GA",
        "268" => "GE",
        "270" => "GM",
        "275" => "PS",
        "276" => "DE",
        "288" => "GH",
        "300" => "GR",
        "304" => "GL",
        "320" => "GT",
        "324" => "GN",
        "328" => "GY",
        "332" => "HT",
        "340" => "HN",
        "348" => "HU",
        "352" => "IS",
        "356" => "IN",
        "360" => "ID",
        "364" => "IR",
        "368" => "IQ",
        "372" => "IE",
        "376" => "IL",
        "380" => "IT",
        "384" => "CI",
        "388" => "JM",
        "392" => "JP",
        "398" => "KZ",
        "400" => "JO",
        "404" => "KE",
        "408" => "KP",
        "410" => "KR",
        "414" => "KW",
        "417" => "KG",
        "418" => "LA",
        "422" => "LB",
        "426" => "LS",
        "428" => "LV",
        "430" => "LR",
        "434" => "LY",
        "440" => "LT",
        "442" => "LU",
        "450" => "MG",
        "454" => "MW",
        "458" => "MY",
        "466" => "ML",
        "478" => "MR",
        "484" => "MX",
        "496" => "MN",
        "498" => "MD",
        "499" => "ME",
        "504" => "MA",
        "508" => "MZ",
        "512" => "OM",
        "516" => "NA",
        "524" => "NP",
        "528" => "NL",
        "540" => "NC",
        "548" => "VU",
        "554" => "NZ",
        "558" => "NI",
        "562" => "NE",
        "566" => "NG",
        "578" => "NO",
        "586" => "PK",
        "591" => "PA",
        "598" => "PG",
        "600" => "PY",
        "604" => "PE",
        "608" => "PH",
        "616" => "PL",
        "620" => "PT",
        "624" => "GW",
        "626" => "TL",
        "630" => "PR",
        "634" => "QA",
        "642" => "RO",
        "643" => "RU",
        "646" => "RW",
        "682" => "SA",
        "686" => "SN",
        "688" => "RS",
        "694" => "SL",
        "703" => "SK",
        "704" => "VN",
        "705" => "SI",
        "706" => "SO",
        "710" => "ZA",
        "716" => "ZW",
        "724" => "ES",
        "728" => "SS",
        "729" => "SD",
        "732" => "EH",
        "740" => "SR",
        "748" => "SZ",
        "752" => "SE",
        "756" => "CH",
        "760" => "SY",
        "762" => "TJ",
        "764" => "TH",
        "768" => "TG",
        "780" => "TT",
        "784" => "AE",
        "788" => "TN",
        "792" => "TR",
        "795" => "TM",
        "800" => "UG",
        "804" => "UA",
        "807" => "MK",
        "818" => "EG",
        "826" => "GB",
        "834" => "TZ",
        "840" => "US",
        "854" => "BF",
        "858" => "UY",
        "860" => "UZ",
        "862" => "VE",
        "887" => "YE",
        "894" => "ZM",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{economy_for, Hub, HubKind};

    #[test]
    fn a_growth_cycle_makes_a_new_town_appear() {
        let provinces = crate::map::load_provinces().expect("admin1");
        let world = WorldCities::build(&provinces);
        let mut italy = economy_for("380").expect("Italy");
        assert!(world.grown_towns(&italy, None).is_empty());
        italy.sector_boost[1] = 0.18;
        let after_a_plan = world.grown_towns(&italy, None).len();
        assert!(after_a_plan >= 1);
        italy.sector_boost = [0.6; 3];
        let rich = world.grown_towns(&italy, None);
        assert!(world.cities.iter().filter(|c| c.iso_num == "380").count() + rich.len() > 5);
        assert!(rich.len() > after_a_plan && rich.len() <= MAX_NEW_TOWNS);
        for level in [TownLevel::Village, TownLevel::Town, TownLevel::City] {
            assert!(rich.iter().any(|(_, l)| *l == level), "{level:?}");
        }
    }

    #[test]
    fn an_open_hub_grows_the_closest_site() {
        let provinces = crate::map::load_provinces().expect("admin1");
        let world = WorldCities::build(&provinces);
        let mut italy = economy_for("380").expect("Italy");
        italy.hubs.push(Hub {
            kind: HubKind::Port,
            lat: 41.1,
            lon: 16.8,
            build_days_left: 1,
            partner_iso: None,
        });
        assert!(world.grown_towns(&italy, None).is_empty(), "still building");
        italy.hubs[0].build_days_left = 0;
        assert_eq!(world.grown_towns(&italy, None).len(), 1);
    }

    #[test]
    fn towns_stand_on_their_own_land() {
        let provinces = crate::map::load_provinces().expect("admin1");
        let shapes = crate::countries::load_countries().expect("countries");
        let land = crate::countries::CountryLandIndex::from_shapes(&shapes);
        let world = WorldCities::build(&provinces);
        let mut nations_with_towns = 0;
        for iso in crate::economy::world_isos() {
            let mut nation = economy_for(iso).expect(iso);
            nation.sector_boost = [0.6; 3];
            let towns = world.grown_towns(&nation, Some(&land));
            nations_with_towns += usize::from(!towns.is_empty());
            for (town, _) in towns {
                let (lon, lat) = (f64::from(town.lon), f64::from(town.lat));
                assert!(land.contains_point(iso, lon, lat), "{iso} {}", town.name);
            }
        }
        println!("{nations_with_towns} nations can grow towns");
        assert!(nations_with_towns > 100);
    }

    #[test]
    fn every_nation_has_at_least_one_and_at_most_five_cities() {
        let provinces = crate::map::load_provinces().expect("admin1");
        let world = WorldCities::build(&provinces);
        let mut counts: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for city in &world.cities {
            counts
                .entry(city.iso_num.clone())
                .or_default()
                .push(city.name.clone());
        }
        for iso in crate::economy::world_isos() {
            let list = counts
                .get(iso)
                .unwrap_or_else(|| panic!("missing cities for ISO {iso}"));
            assert!(
                !list.is_empty() && list.len() <= MAX_CITIES_PER_NATION,
                "ISO {iso} has {} cities (must be 1..={MAX_CITIES_PER_NATION}): {list:?}",
                list.len()
            );
        }
        // Check explicit requested capoluoghi for Italy, France, Spain.
        let italy = &counts["380"];
        for name in ["Roma", "Milano", "Torino", "Napoli"] {
            assert!(
                italy.iter().any(|c| c == name),
                "Italy missing {name}: {italy:?}"
            );
        }
        let france = &counts["250"];
        for name in ["Parigi", "Lione", "Lille"] {
            assert!(
                france.iter().any(|c| c == name),
                "France missing {name}: {france:?}"
            );
        }
        let spain = &counts["724"];
        for name in ["Madrid", "Barcellona", "Valencia"] {
            assert!(
                spain.iter().any(|c| c == name),
                "Spain missing {name}: {spain:?}"
            );
        }
    }
}
