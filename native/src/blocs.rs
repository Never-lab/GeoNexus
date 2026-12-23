use crate::economy::NationEconomy;
use crate::intel::IntelState;
use crate::war::ActiveWars;

/// Monthly geopolitical alignment. shortcut: bloc news stays out until the news panel exists
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlocId {
    Western,
    Eastern,
    Nonaligned,
}

impl BlocId {
    pub fn label(self) -> &'static str {
        match self {
            Self::Western => "Occidentale",
            Self::Eastern => "Orientale",
            Self::Nonaligned => "Non allineato",
        }
    }
}

pub fn review(nations: &mut [NationEconomy], intel: &IntelState, wars: &ActiveWars) {
    let chosen: Vec<BlocId> = nations
        .iter()
        .map(|nation| choose(nation, nations, intel, wars))
        .collect();
    for (nation, bloc) in nations.iter_mut().zip(chosen) {
        nation.bloc = Some(bloc);
    }
}

fn choose(
    nation: &NationEconomy,
    nations: &[NationEconomy],
    intel: &IntelState,
    wars: &ActiveWars,
) -> BlocId {
    let western_bias = (if nation.has_alliance("NATO") {
        16.0
    } else {
        0.0
    }) + (if nation.has_alliance("UE") { 10.0 } else { 0.0 });
    let eastern_bias = if nation.has_alliance("BRICS+") {
        18.0
    } else {
        0.0
    };
    let western = score(nation, pole(nations, "840"), intel, wars, western_bias).max(score(
        nation,
        pole(nations, "276"),
        intel,
        wars,
        western_bias * 0.6,
    ));
    let eastern = score(nation, pole(nations, "156"), intel, wars, eastern_bias).max(score(
        nation,
        pole(nations, "643"),
        intel,
        wars,
        eastern_bias,
    ));
    if western < 18.0 && eastern < 18.0 {
        return BlocId::Nonaligned;
    }
    if (western - eastern).abs() < 6.0 {
        return BlocId::Nonaligned;
    }
    if western > eastern {
        BlocId::Western
    } else {
        BlocId::Eastern
    }
}

fn pole<'a>(nations: &'a [NationEconomy], iso: &str) -> Option<&'a NationEconomy> {
    nations.iter().find(|nation| nation.iso_num == iso)
}

fn score(
    nation: &NationEconomy,
    pole: Option<&NationEconomy>,
    intel: &IntelState,
    wars: &ActiveWars,
    alliance_bias: f64,
) -> f64 {
    let Some(pole) = pole else {
        return alliance_bias;
    };
    let relation = intel.relation(&nation.iso_num, &pole.iso_num);
    let trade = if nation.trades_with(&pole.iso_num) {
        12.0
    } else {
        0.0
    };
    let sanctioned = if intel.sanctions_against(&nation.iso_num, &pole.iso_num)
        || intel.sanctions_against(&pole.iso_num, &nation.iso_num)
    {
        -18.0
    } else {
        0.0
    };
    let war = if wars.at_war(&nation.iso_num, &pole.iso_num) {
        -40.0
    } else {
        0.0
    };
    relation * 0.45 + trade + sanctioned + war + alliance_bias
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{economy_for, world_isos};

    #[test]
    fn opening_blocs_match_typescript() {
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let intel = IntelState::default();
        let wars = ActiveWars::default();
        review(&mut nations, &intel, &wars);
        let bloc = |iso: &str| {
            nations
                .iter()
                .find(|nation| nation.iso_num == iso)
                .and_then(|nation| nation.bloc)
        };
        assert_eq!(bloc("380"), Some(BlocId::Western));
        assert_eq!(bloc("643"), Some(BlocId::Eastern));
        assert_eq!(bloc("156"), Some(BlocId::Eastern));
        assert_eq!(bloc("840"), Some(BlocId::Western));
        assert_eq!(bloc("356"), Some(BlocId::Eastern));
        assert_eq!(bloc("076"), Some(BlocId::Eastern));
        assert_eq!(bloc("792"), Some(BlocId::Western));
        let western = nations
            .iter()
            .filter(|nation| nation.bloc == Some(BlocId::Western))
            .count();
        let eastern = nations
            .iter()
            .filter(|nation| nation.bloc == Some(BlocId::Eastern))
            .count();
        let nonaligned = nations
            .iter()
            .filter(|nation| nation.bloc == Some(BlocId::Nonaligned))
            .count();
        assert_eq!((western, eastern, nonaligned), (44, 44, 85));
    }
}
