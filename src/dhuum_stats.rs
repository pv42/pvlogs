use std::cmp::min;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::ops::Index;

use rayon::prelude::*;

use crate::dps_report_api::get_ei_data_cached;
use crate::ei_data_types::{EIMechanic, EIMechanicInstance, EliteInsightData};
use crate::log_manager::{get_lm_cache, LMEncounter};

fn get_kerchu_dhumm_log_urls() -> Vec<String> {
    let file = File::open(r"E:\GW2LogsData\kerchuLogs\cache_file.json").unwrap();
    let reader = BufReader::new(file);
    let file_map: HashMap<String, String> = serde_json::from_reader(reader).unwrap();
    return file_map.into_values().collect();
}

fn get_explosion_time(bomb_time: i64, mechs: &Vec<EIMechanic>, next_ss_time: i64) -> Option<i64> {
    let bomb_mech = mechs.iter().find(|mech| mech.name == "Bomb").unwrap();
    let time = match mechs.iter().find(|mech| mech.name == "Bomb dmg") {
        None => None,
        Some(expl_mech) => {
            match expl_mech.mechanics_data.iter().find(|inst| inst.time > bomb_time && inst.time < bomb_time + 13200) {
                None => None,
                Some(inst) => Some(inst.time)
            }
        }
    };
    match time {
        None => {
            match bomb_mech.mechanics_data.iter().find(|inst| inst.time > bomb_time && inst.time < bomb_time + 16200) {
                None => {
                    if next_ss_time < bomb_time + 13000 {
                        None
                    } else {
                        Some(bomb_time + 13000)
                    }
                }
                Some(inst) => Some(inst.time - 3000)
            }
        }
        Some(time) => Some(time)
    }
}

fn print_boom_info(phase_index: i32, instances: Vec<&EIMechanicInstance>, log: &EliteInsightData, next_ss_time: i64) {
    print!("P{} @", phase_index);
    for i in 0..instances.len() {
        let inst = instances.get(i).unwrap();

        let et = get_explosion_time(inst.time, log.mechanics.as_ref().unwrap(), next_ss_time);
        match et {
            None => {
                print!(" TO");
            }
            Some(ex_time) => {
                if ex_time - inst.time < 12800 {
                    print!(" X");
                } else {
                    print!("  ")
                }
                print!("{:5.1}  ", (ex_time - inst.time) as f32 / 1000.0);
            }
        }
    }
    println!()
}

pub fn green_times() {
    let lmc = get_lm_cache();
    let mut dhumm_urls: Vec<String> = lmc.logs_by_filename.into_iter().filter(|(_, lml)| {
        lml.encounter == LMEncounter::Dhuum && lml.dps_report_ei_upload.url.is_some()
    }).map(|(_, lml)| lml.dps_report_ei_upload.url.unwrap()).collect();
    let mut dhuum_kerchu_logs = get_kerchu_dhumm_log_urls();
    dhumm_urls.append(&mut dhuum_kerchu_logs);
    println!("{}", dhumm_urls.len());
    dhumm_urls.iter().for_each(|log_url| {
        match get_ei_data_cached(&log_url) {
            None => {}
            Some(log) => {
                let mechs = log.mechanics.clone().unwrap();
                let bomb_mech_opt = mechs.iter().find(|mech| mech.name == "Bomb");
                let ss1 = log.phases.iter().find(|phase| phase.name == "Soulsplit 1");
                if bomb_mech_opt.is_none() || ss1.is_none() {
                    return;
                }
                let ss2 = log.phases.iter().find(|phase| phase.name == "Soulsplit 2");
                let bomb_mech = bomb_mech_opt.unwrap();
                let fight_start = log.phases.iter().find(|phase| phase.name == "Pre Event").unwrap().end;
                let phase2_start = ss1.unwrap().end;
                let p0_instances: Vec<&EIMechanicInstance> = bomb_mech.mechanics_data.iter().filter(|inst|
                    inst.time < fight_start
                ).collect();
                let p1_instances: Vec<&EIMechanicInstance> = bomb_mech.mechanics_data.iter().filter(|inst|
                    inst.time < phase2_start && inst.time > fight_start
                ).collect();
                let p2_instances: Vec<&EIMechanicInstance> = bomb_mech.mechanics_data.iter().filter(|inst|
                    inst.time > phase2_start && (ss2.is_none() || ss2.unwrap().start > inst.time)
                ).collect();
                let p2_count = p2_instances.len();
                let p1_count = p1_instances.len();
                if p1_count != 5 || p2_count == 0 {
                    return;
                }
                let x14_t = get_explosion_time(p1_instances[3].time, &mechs, 9999999).unwrap();
                let x14_a = p1_instances.get(3).unwrap().actor.clone();
                let x14_pos = log.players.iter().find(|p| p.name == x14_a).unwrap().get_position_at_time(x14_t, 150).unwrap();
                let b21_a = p2_instances.get(0).unwrap().actor.clone();
                let mut players_by_dist = log.players.clone();
                players_by_dist.sort_by(|p1, p2| {
                    p1.get_position_at_time(x14_t, 150).unwrap().dist(&x14_pos).total_cmp(
                        &p2.get_position_at_time(x14_t, 150).unwrap().dist(&x14_pos)
                    )
                });

                println!("{:?} - {}", players_by_dist.iter().position(|p| p.name == b21_a).unwrap(), log_url);
            }
        }
    });
}