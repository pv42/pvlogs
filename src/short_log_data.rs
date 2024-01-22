use std::{collections::HashMap, vec};

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use elite_insight_json::gw2_data;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Deserialize, Serialize)]
pub struct ShortLogPlayer {
    pub target_cc: f64,
    pub target_dps: i32,
    pub build_hash: u64,
    pub buff_uptime: HashMap<i32, f64>,
    pub group_buff_generation: HashMap<i32, f64>,
    pub off_group_buff_generation: HashMap<i32, f64>,
    pub sub_group: i32,
    pub name: String,
    pub roles: Option<Vec<String>>,
}

impl ShortLogPlayer {
    pub fn combined_uptime_mqa(&self) -> f64 {
        (self
            .buff_uptime
            .get(&(gw2_data::GW2SkillID::MightBuff as i32))
            .unwrap_or(&0.0)
            * 4.0
            + self
                .buff_uptime
                .get(&(gw2_data::GW2SkillID::QuicknessBuff as i32))
                .unwrap_or(&0.0)
            + self
                .buff_uptime
                .get(&(gw2_data::GW2SkillID::AlacrityBuff as i32))
                .unwrap_or(&0.0))
            / 3.0
    }
}

#[derive(Clone, Deserialize, Serialize, PartialEq)]
pub struct ShortLogData {
    pub duration: i64,
    pub is_cm: bool,
    pub start_time: i64,
    pub boss_id: String,
    pub players: Vec<ShortLogPlayer>,
}

impl ShortLogData {
    pub fn date(&self) -> NaiveDate {
        DateTime::<Utc>::from_utc(
            NaiveDateTime::from_timestamp_opt(self.start_time / 1000, 0).unwrap(),
            Utc,
        )
        .date_naive()
    }

    pub fn get_group_uptime(&self, skill_id: i32, sub_group: i32) -> f64 {
        let mut sum = 0.0;
        let mut count = 0;
        for player in &self.players {
            if player.sub_group == sub_group {
                count += 1;
                sum += player.buff_uptime.get(&skill_id).unwrap_or(&0.0);
            }
        }
        return sum / count as f64;
    }
    pub fn get_sub_uptimes(&self, skill_id: i32) -> Vec<(i32, f64)> {
        let mut data = HashMap::<i32, (i32, f64)>::new();
        for player in &self.players {
            let uptime = player.buff_uptime.get(&skill_id).unwrap_or(&0.0);
            data.entry(player.sub_group)
                .and_modify(|(count, sum)| {
                    *count += 1;
                    *sum += uptime
                })
                .or_insert((1, *uptime));
        }
        data.into_iter()
            .map(|(sub, (count, sum))| (sub, sum / count as f64))
            .collect::<Vec<_>>()
    }

    pub fn get_squad_uptime(&self, skill_id: i32) -> f64 {
        let mut sum = 0.0;
        let mut count = 0;
        for player in &self.players {
            // todo if player.build.name != "NPC" {
            count += 1;
            sum += player.buff_uptime.get(&skill_id).unwrap();
            //}
        }
        return sum / count as f64;
    }

    pub fn get_player(&self, account_name: &str) -> Option<&ShortLogPlayer> {
        let player_names = match account_name {
            "PVzweiundvierzig.7381" => vec![
                "Carina Caslin",
                "Clyhx",
                "Clyx Caslin",
                "Flame Jet Farming",
                "Lihra Caslin",
                "Lilith Caslin",
                "Maya Caslin",
                "Rayna Caslin",
                "The Nörn",
                "The Silvarii",
                "Lihra Caslin",
                "Ninlil Caslin"
            ],
            "Kerchu.1906" => vec![
                "Tsunamika",
                "Richard Durex",
                "Debodda",
                "Part Time Healer",
                "Buucheg",
                "Sticky Claws",
                "Keepitreel",
                "Nekomplèkt",
                "Grand Reverend",
                "Schrottattilerie",
                "Nrrw",
                "Tsunamike",
                "Rebound Was On Cd",
                "Jintoniq",
                "Goldless Kaiji"
            ],
            "Aegas.1069" => vec![
                "Uriel Evaniscus", 
                "Sariel Evaniscus", 
                "Rei Evaniscus",
                "Amsiael Evaniscus",
                "Abdiel Evaniscus",
                "Suriel Evaniscus",
                "Iofiel Evaniscus",
                "Historia Evaniscus",
                "Artillery Barage",
                "Maria Evaniscus",
                // MoreEwayne.1732
                "Rarely Distorts",
                "Loot At That Aegis",
                "Boons With Benefits",
                "Alacrity Dealer"
            ],
            "CaptainBloodloss.5732" => vec![
                "Binna Brakardottir",
                "Doe Snowforge",
                "Anura Bloodveil",
                "Shirin Weir",
                "Big Women Big Fun",
                "Hexa Ruestmane",
                "Dandylion Mindwreck",
                "Kalrova Steelswipe",
                "Era Gearcrown",
            ],
            "NotOverlyCheesy.9427" => vec![
                "Reythina",
                "Mistar Fist",
                "Techo Feline",
                "Fernais",
                "Io Mimoki",
                "Mentis Dividi",
                "Kaikukaarna",
                "Enthum"
            ],
            "RDEF.8513" => vec![
                "Shalis Ironhealer",
                "Spirit Of Podaltur",
                "Arabidopsis Thalia",
            ],
            "RisayaKinan.9876" => vec![
                "Risaya Kinan",
                "Ilyana Kinan",
                "Isandri Kinan",
                "Sarya Kinan",
                "Kiyra Kinan",
                "Ilira Kinan",
                "ELena Kinan",
                "Dari Kinan",
                "Sora Kinan"
            ],
            "Bobby.5261" => vec![
                "Stübby I",
                "I Stubbie I",
                "Stubby Ill",
                "Stúbby",
                "Bomboozled",
                "Stubbíe",
                "Stübby",
                "Stubbié"
            ],
            "oingo boingo.7095" => vec![
                "Oingo Or Boingo",
                "Oingo And Boingos",
                "Oingo And Boingo",
                "Oingonant",
                "Oîngoboîngo",
                "Oingomancer",
                // boingo oingo from here on
                "Boingo Oingo",
                "Boingos And Oingos",
                "Boigonant",
                "Boingomancer",
                "Boingoingo"
            ],
            "flare.8627" => vec![
                "Shlendelzare",
                "Ah Yes One Button",
                "Katheleen Stormborn",
                "Asure Holo Dancer",
                // from flare.3584
                "Shlendelzáre"
            ],
            _ => todo!("unknown acc: {}", account_name),
        };
        self.players
            .iter()
            .find(|p| player_names.contains(&p.name.as_str()))
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub struct ShortLogInfo {
    pub url: String,
    pub data: ShortLogData,
}

impl PartialEq for ShortLogInfo {
    fn eq(&self, other: &Self) -> bool {
        self.url == other.url
    }
}
