use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};

#[cfg(target_family = "wasm")]
use gloo_console::log;
use serde::{Deserialize, Serialize};

use crate::builds::DamageType::{Condi, Power};
use elite_insight_json::ei_dto::ei_actor::EIActor;
use elite_insight_json::ei_dto::ei_data_types::EIWeaponType;
use elite_insight_json::ei_dto::ei_data_types::EIWeaponType::{
    Axe, Dagger, Greatsword, Hammer, Rifle, Staff, Sword,
};
use elite_insight_json::ei_dto::ei_player::EIPlayer;
use elite_insight_json::gw2_data::GW2SkillID::{AlacrityBuff, QuicknessBuff};

#[derive(Clone, PartialEq, Deserialize, Serialize, Hash, Debug, PartialOrd)]
pub(crate) enum DamageType {
    Any,
    Condi,
    Power,
}

impl fmt::Display for DamageType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
pub(crate) struct PlayerBuildData {
    pub(crate) name: String,
    pub(crate) profession: String,
    pub(crate) alac: bool,
    pub(crate) quick: bool,
    pub(crate) heal: bool,
    pub(crate) damage_type: DamageType,
    pub(crate) weapons: Vec<EIWeaponType>,
    pub(crate) hash: u64,
}

impl PlayerBuildData {
    fn new(name: &str, profession: &str, damage_type: DamageType) -> PlayerBuildData {
        let mut data = PlayerBuildData {
            name: name.to_string(),
            profession: profession.to_string(),
            alac: false,
            quick: false,
            heal: false,
            damage_type,
            weapons: vec![],
            hash: 0,
        };
        data.set_own_hash_str();
        data
    }
    fn new_complex(
        name: &str,
        profession: &str,
        alac: bool,
        quick: bool,
        damage_type: DamageType,
        weapons: Vec<EIWeaponType>,
    ) -> PlayerBuildData {
        let mut data = PlayerBuildData {
            name: name.to_string(),
            profession: profession.to_string(),
            alac,
            quick,
            heal: false,
            damage_type,
            weapons,
            hash: 0,
        };
        data.set_own_hash_str();
        data
    }
    fn new_heal(name: &str, profession: &str, alac: bool, quick: bool) -> PlayerBuildData {
        let mut data = PlayerBuildData {
            name: name.to_string(),
            profession: profession.to_string(),
            alac,
            quick,
            heal: true,
            damage_type: DamageType::Any,
            weapons: vec![],
            hash: 0,
        };
        data.set_own_hash_str();
        data
    }
    fn set_own_hash_str(&mut self) {
        let mut hasher = DefaultHasher::new();
        self.profession.as_str().hash(&mut hasher);
        self.alac.hash(&mut hasher);
        self.quick.hash(&mut hasher);
        self.heal.hash(&mut hasher);
        self.damage_type.hash(&mut hasher);
        for weapon in &self.weapons {
            weapon.hash(&mut hasher);
        }
        let raw_hash = hasher.finish(); // only use 48bit hash to avoid issues with storage in f64
        self.hash = raw_hash & 0x0000ffffffffffff;
    }
}

#[derive(Clone)]
pub(crate) struct BuildGuesser {
    builds: Vec<PlayerBuildData>,
    fallback_build: PlayerBuildData,
}

impl BuildGuesser {
    pub(crate) fn new() -> BuildGuesser {
        let builds = vec![
            PlayerBuildData::new_heal("Heal Druid", "Druid", true, false),
            PlayerBuildData::new_heal("Pre Alac Heal Druid", "Druid", false, false),
            PlayerBuildData::new("Power Soulbeast", "Soulbeast", Power),
            PlayerBuildData::new("Condi Soulbeast", "Soulbeast", Condi),
            PlayerBuildData::new_complex(
                "Staxe Mirage",
                "Mirage",
                true,
                false,
                Condi,
                vec![Axe, Staff],
            ),
            PlayerBuildData::new_complex(
                "Staff Mirage",
                "Mirage",
                true,
                false,
                Condi,
                vec![Staff, Staff],
            ),
            PlayerBuildData::new_complex(
                "Axe Mirage",
                "Mirage",
                false,
                false,
                Condi,
                vec![Axe, Axe],
            ),
            PlayerBuildData::new_heal("Heal Quick Chrono", "Chronomancer", false, true),
            PlayerBuildData::new_heal("Heal Alac Chrono", "Chronomancer", true, false),
            PlayerBuildData::new_complex(
                "Power Alac Chrono",
                "Chronomancer",
                true,
                false,
                Power,
                vec![],
            ),
            PlayerBuildData::new_complex(
                "Quickness Chrono",
                "Chronomancer",
                false,
                true,
                Power,
                vec![],
            ),
            PlayerBuildData::new_complex(
                "Condi Quickness Chrono",
                "Chronomancer",
                false,
                true,
                Condi,
                vec![],
            ),
            PlayerBuildData::new("Power Chrono", "Chronomancer", Power),
            PlayerBuildData::new("Condi Chrono", "Chronomancer", Condi),
            PlayerBuildData::new("Power Virtuoso", "Virtuoso", Power),
            PlayerBuildData::new("Condi Virtuoso", "Virtuoso", Condi),
            PlayerBuildData::new_heal("Heal Scourge", "Scourge", false, false),
            PlayerBuildData::new("Condi Scourge", "Scourge", Condi),
            PlayerBuildData::new("Power Reaper", "Reaper", Power),
            PlayerBuildData::new_complex("Quickbringer", "Harbinger", false, true, Condi, vec![]),
            PlayerBuildData::new("Condi Harbinger", "Harbinger", Condi),
            PlayerBuildData::new_heal("Heal Scrapper", "Scrapper", false, true),
            PlayerBuildData::new_complex("Qrapper", "Scrapper", false, true, Power, vec![]),
            PlayerBuildData::new_complex(
                "DPS Scrapper",
                "Scrapper",
                false,
                false,
                Power,
                vec![Hammer],
            ),
            PlayerBuildData::new("Condi Holo", "Holosmith", Condi),
            PlayerBuildData::new_complex(
                "Sword Holo",
                "Holosmith",
                false,
                false,
                Power,
                vec![Sword],
            ),
            PlayerBuildData::new_complex(
                "Rifle Holo",
                "Holosmith",
                false,
                false,
                Power,
                vec![Rifle],
            ),
            PlayerBuildData::new_complex(
                "Hammer Holo",
                "Holosmith",
                false,
                false,
                Power,
                vec![Hammer],
            ),
            PlayerBuildData::new_heal("Heal Mechanist", "Mechanist", true, false),
            PlayerBuildData::new_complex("Alac Mechanist", "Mechanist", true, false, Power, vec![]),
            PlayerBuildData::new_complex(
                "Condi Alac Mechanist",
                "Mechanist",
                true,
                false,
                Condi,
                vec![],
            ),
            PlayerBuildData::new("Power Mechanist", "Mechanist", Power),
            PlayerBuildData::new("Condi Mechanist", "Mechanist", Condi),
            PlayerBuildData::new("Dragonhunter", "Dragonhunter", Power),
            PlayerBuildData::new_heal("Healbender", "Willbender", true, false),
            PlayerBuildData::new_complex(
                "Power Alac Willbender",
                "Willbender",
                true,
                false,
                Power,
                vec![],
            ),
            PlayerBuildData::new("Power Willbender", "Willbender", Power),
            PlayerBuildData::new("Condi Willbender", "Willbender", Condi),
            PlayerBuildData::new_heal("Heal Firebrand", "Firebrand", false, true),
            PlayerBuildData::new_complex(
                "Quickness Firebrand",
                "Firebrand",
                false,
                true,
                Condi,
                vec![],
            ),
            PlayerBuildData::new("Condi Firebrand", "Firebrand", Condi),
            PlayerBuildData::new_complex(
                "Power Quickness Berserker",
                "Berserker",
                false,
                true,
                Power,
                vec![],
            ),
            PlayerBuildData::new("Power Berserker", "Berserker", Power),
            PlayerBuildData::new("Condi Berserker", "Berserker", Condi),
            PlayerBuildData::new_complex(
                "Hammerbreaker",
                "Spellbreaker",
                false,
                false,
                Power,
                vec![Hammer],
            ),
            PlayerBuildData::new_complex(
                "Greatswordbreaker",
                "Spellbreaker",
                false,
                false,
                Power,
                vec![Greatsword],
            ),
            PlayerBuildData::new("Power Bladesworn", "Bladesworn", Power),
            PlayerBuildData::new_heal("Heal Renegade", "Renegade", true, false),
            PlayerBuildData::new_complex(
                "Power Alacrigade",
                "Renegade",
                true,
                false,
                Power,
                vec![],
            ),
            PlayerBuildData::new_complex(
                "Condi Alacrigade",
                "Renegade",
                true,
                false,
                Condi,
                vec![],
            ),
            PlayerBuildData::new("Condi Renegade", "Renegade", Condi),
            PlayerBuildData::new_complex("Quickherald", "Herald", false, true, Power, vec![]),
            PlayerBuildData::new("Power Herald", "Herald", Power),
            PlayerBuildData::new("Power Vindicator", "Vindicator", Power),
            PlayerBuildData::new_heal("Heal Tempest", "Tempest", true, false),
            PlayerBuildData::new_complex(
                "Condi Alac Tempest",
                "Tempest",
                true,
                false,
                DamageType::Any,
                vec![],
            ), // damage is 50/50
            PlayerBuildData::new("Power Weaver", "Weaver", Power),
            PlayerBuildData::new("Condi Weaver", "Weaver", Condi),
            PlayerBuildData::new_complex("Quick Catalyst", "Catalyst", false, true, Power, vec![]),
            PlayerBuildData::new("Power Catalyst", "Catalyst", Power),
            PlayerBuildData::new_complex("Boon Thief", "Thief", false, true, Power, vec![]),
            PlayerBuildData::new_complex("Boon DD", "Daredevil", false, true, Power, vec![Staff]),
            PlayerBuildData::new_complex("Condi Boon DD", "Daredevil", false, true, Condi, vec![]),
            PlayerBuildData::new_complex(
                "Power Staff DD",
                "Daredevil",
                false,
                false,
                Power,
                vec![Staff],
            ),
            PlayerBuildData::new_complex(
                "Condi Staff DD",
                "Daredevil",
                false,
                false,
                Condi,
                vec![Staff],
            ),
            PlayerBuildData::new_complex(
                "Condi Dagger DD",
                "Daredevil",
                false,
                false,
                Condi,
                vec![Dagger, Dagger],
            ),
            PlayerBuildData::new("Power Deadeye", "Deadeye", Power),
            PlayerBuildData::new("Condi Deadeye", "Deadeye", Condi),
            PlayerBuildData::new_complex("Alac Specter", "Specter", true, false, Condi, vec![]),
            PlayerBuildData::new_complex("Condi Specter", "Specter", false, false, Condi, vec![]),
        ];
        BuildGuesser {
            builds,
            fallback_build: PlayerBuildData {
                name: "Other build".to_string(),
                alac: false,
                quick: false,
                profession: "".to_string(),
                heal: false,
                damage_type: DamageType::Any,
                weapons: vec![],
                hash: 0,
            },
        }
    }

    pub(crate) fn guess_build(&self, ei_player: &EIPlayer) -> PlayerBuildData {
        let is_quick = ei_player.get_squad_buff_generation_total(QuicknessBuff as i64) > 15.0;
        let is_alac = ei_player.get_squad_buff_generation_total(AlacrityBuff as i64) > 15.0;
        let is_heal = ei_player.healing_rank() >= 5;
        let cdmg = ei_player.get_targets_condi_damage();
        let pdmg = ei_player.get_targets_power_damage();
        let damage_type = if cdmg > pdmg { Condi } else { Power };
        let matches: Vec<&PlayerBuildData> = self
            .builds
            .iter()
            .filter(|build| {
                true && (!build.quick || is_quick)
                    && (!build.alac || is_alac)
                    && (!build.heal || is_heal)
                    && (build.damage_type == damage_type || build.damage_type == DamageType::Any)
                    && format!("{:?}", ei_player.profession) == build.profession
            })
            .filter(|build| {
                let mut index = 0;
                for weapon in &build.weapons {
                    loop {
                        if &(ei_player.get_all_weapons()[index]) == weapon {
                            break;
                        }
                        index += 1;
                        if index == 8 {
                            return false;
                        }
                    }
                }
                true
            })
            .collect();
        let count = matches.len();
        return if count == 0 {
            self.fallback_build.clone()
        } else {
            if count > 1 {
                if cfg!(target_family = "wasm") {
                    //log!(format!("Found multiple build matches for {}", ei_player.name.clone()));
                }
                /*for build in &matches {
                    //log!(build.name.clone());
                }*/
            }
            matches[0].clone()
        };
    }

    pub(crate) fn get_builds(&self) -> Vec<PlayerBuildData> {
        let mut builds = self.builds.clone();
        builds.push(self.fallback_build.clone());
        return builds;
    }

    pub(crate) fn get_by_hash(&self, build_hash: u64) -> Option<PlayerBuildData> {
        for build in &self.builds {
            if build.hash == build_hash {
                return Some(build.clone());
            }
        }
        if self.fallback_build.hash == build_hash {
            return Some(self.fallback_build.clone());
        }
        None
    }
}
