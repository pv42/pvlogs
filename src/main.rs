extern crate core;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::sync::{Arc, Mutex};

use chrono::{Datelike, Duration};
//use num_traits::clamp;
/*
use opencv::{
    imgproc,
    prelude::*,
};
use opencv::core::{CV_8UC1, CV_8UC3, CV_8UC4, Point, randn, Scalar, Size};
use opencv::videoio::VideoWriter;*/
//use rayon::prelude::*;
use strum::IntoEnumIterator;

#[cfg(not(target_family = "wasm"))]
use elite_insight_json::dps_report_api::get_ei_data_cached;


use anyhow;
#[cfg(not(target_family = "wasm"))]
use elite_insight_json::dps_report_api::{DpsReportApi, EliteInsightDataResult};
use elite_insight_json::ei_dto::ei_actor::EIActor;
use elite_insight_json::ei_dto::ei_data_types::EliteInsightData;
use elite_insight_json::log_manager::{LMEncounter, LMEncounterResult, LogManagerCache};

mod builds;
mod components;
mod indexed_db_binding;
mod short_log_data;
mod views;
mod yew_main;
//mod dhuum_stats;

/*
fn overlay_transparent(frame: &mut Mat, overlay: Mat, x: i32, y: i32) -> Option<&mut Mat> {
    let bg_width = frame.size().unwrap().width;
    let bg_height = frame.size().unwrap().height;
    if x >= bg_width || y >= bg_height {
        return None;
    }
    let mut h = overlay.size().unwrap().height;
    let mut w = overlay.size().unwrap().width;
    if x + w > bg_width {
        w = bg_width - x;
    }
    if y + h > bg_height {
        h = bg_height - y;
    }
    //overlay_image = overlay[..., :3]
    //mask = overlay[..., 3:] / 255.0
    //background[y:y + h, x:x + w] = (1.0 - mask) * background[y:y + h, x:x + w] + mask * overlay_image
    //let mask = Mat::zeros_size(overlay.size().unwrap(), CV_8UC1).unwrap();

    /*

    match frame.set_to(&(overlay.clone()), &mask) {
        Ok(overlay_result) => {
            return Some(overlay_result);
        }
        Err(err) => {
            println!("{}", err);
            return None;
        }
    }*/
    for x_ in x..x + h {
        for y_ in y..y + w {
            let v4 = *overlay.at_2d::<opencv::core::Vec4b>(x_, y_).unwrap();
            let a = v4.0[3];
            let b = v4.0[2];
            let g = v4.0[1];
            let r = v4.0[0];
            if a > 0 {
                let col = Scalar::from((r as f64, g as f64, b as f64, a as f64));
                imgproc::line(frame, Point::new(x_, y_), Point::new(x_, y_), col, 1, imgproc::LINE_4, 0).unwrap();
            }
        }
    }
    return Some(frame);
}*/
/*
fn get_player_color(player: &EIPlayer) -> Scalar {
    if player.profession == "Guardian" || player.profession == "Dragonhunter" ||
        player.profession == "Firebrand" || player.profession == "Willbender" {
        return Scalar::new(255.0, 222.0, 10.0, 255.0);
    } else if player.profession == "Thief" || player.profession == "Daredevil" ||
        player.profession == "Deadeye" || player.profession == "Specter" {
        return Scalar::new(115.0, 97.0, 224.0, 255.0);
    } else if player.profession == "Ranger" || player.profession == "Druid" ||
        player.profession == "Soulbeast" || player.profession == "Untamed" {
        return Scalar::new(10.0, 222.0, 135.0, 255.0);
    } else if player.profession == "Revenant" || player.profession == "Herald" ||
        player.profession == "Renegade" || player.profession == "Vindicator" {
        return Scalar::new(41.0, 41.0, 161.0, 255.0);
    } else if player.profession == "__ele" || player.profession == "Tempest" ||
        player.profession == "Weaver" || player.profession == "Catalyst" {
        return Scalar::new(56.0, 56.0, 247.0, 255.0);
    } else if player.profession == "Warrior" || player.profession == "Berserker" ||
        player.profession == "Spellbreaker" || player.profession == "Bladesworn" {
        return Scalar::new(61.0, 212.0, 222.0, 255.0);
    } else if player.profession == "Engineer" || player.profession == "Scrapper" ||
        player.profession == "Holosmith" || player.profession == "Mechanist" {
        return Scalar::new(41.0, 115.0, 227.0, 255.0);
    } else if player.profession == "__necro" || player.profession == "Reaper" ||
        player.profession == "Scourge" || player.profession == "Harbinger" {
        return Scalar::new(125.0, 227.0, 5.0, 255.0);
    } else if player.profession == "Mesmer" || player.profession == "Chronomancer" ||
        player.profession == "Mirage" || player.profession == "Virtuoso" {
        return Scalar::new(209.0, 59.0, 204.0, 255.0);
    }
    println!("Unknown profession: {}", player.profession);
    return Scalar::new(0.0, 0.0, 0.0, 255.0);
}*/

/*
fn draw_player(frame: &mut Mat, player: &EIPlayer, time_ms: i64, target_count: i32,
               minx: u32, maxx: u32, miny: u32, maxy: u32, height: u32, width: u32, last_frame_time_ms: i64) -> i32 {
    let pos: Pos2D;
    match player.get_position_at_time(time_ms, 150) {
        None => { return 0; }
        Some(v) => { pos = v }
    };
    let x = clamp(pos.x, minx as f32, maxx as f32);
    let y = clamp(pos.y, miny as f32, maxy as f32);
    let mut dps = 0;
    for i in 0..target_count {
        dps += player.get_dps_at_time_t(time_ms, i as usize);
    }
    let left_offset = 0;
    let pxl_x = (x * width as f32 / maxx as f32) as i32 + left_offset;
    let pxl_y = (y * height as f32 / maxy as f32) as i32;
    let old_pos = player.get_position_at_time(last_frame_time_ms, 150).unwrap();

    let old_x = clamp(old_pos.x, minx as f32, maxx as f32);
    let old_y = clamp(old_pos.y, miny as f32, maxy as f32);
    let old_pxl_x = (old_x * width as f32 / maxx as f32) as i32 + left_offset;
    let old_pxl_y = (old_y * height as f32 / maxy as f32) as i32;
    imgproc::line(frame, Point::new(pxl_x, pxl_y), Point::new(old_pxl_x, old_pxl_y), get_player_color(player), 1, imgproc::LINE_AA, 0).unwrap();
    return dps;
}*/

/*
#[cfg(not(target_family = "wasm"))]
unsafe fn render_movement_video(data: Vec<EliteInsightData>) {
    let size = Size::new(1080 * 16 / 9, 1080);
    let num_frames = 1500;
    let fps = 60.0;
    let mspf = 250;
    let bg = opencv::imgcodecs::imread("https---i.imgur.com-3IBkNM6.png", opencv::imgcodecs::IMREAD_UNCHANGED).unwrap();
    //println!("{} {} {}", bg.size().unwrap().width, bg.size().unwrap().width, bg.typ());
    //println!("{}", bg.at::<VecN<u8, 4>>(0).unwrap().get(0).unwrap());
    let fourcc = VideoWriter::fourcc('M', 'J', 'P', 'G').unwrap();
    let mut video = VideoWriter::new("example_100.avi", fourcc, fps, size, true).unwrap();
    let log0 = data.get(0).unwrap();
    let maxx = log0.combat_replay_meta_data.as_ref().unwrap().sizes[0] as u32;
    let maxy = log0.combat_replay_meta_data.as_ref().unwrap().sizes[1] as u32;
    println!("{}", maxy);
    let encounter_name = &log0.fight_name;
    for frame_index in 0..num_frames {
        if frame_index % 10 == 9 {
            println!("Frame {}/{}", frame_index + 1, num_frames);
        }
        let mut frame = Mat::new_size_with_default(size, CV_8UC3, Scalar::new(60.0, 60.0, 60.0, 0.0)).unwrap();
        let text_color = Scalar::new(255.0, 255.0, 255.0, 255.0);
        imgproc::put_text(&mut frame, &encounter_name, Point::new(0, (size.height / 18) as i32),
                          imgproc::FONT_HERSHEY_SIMPLEX, size.height as f64 / 400 as f64,
                          text_color, 1 + (size.height / 800) as i32, imgproc::LINE_AA,
                          false).unwrap();

        //overlay_transparent(&mut frame, bg.clone(), 0, 0);
        let mut active_logs_num = 0;
        for ei_data in &data {
            let time_ms = (frame_index + 1) * mspf;
            if time_ms + 150 < ei_data.duration.num_milliseconds() {
                active_logs_num += 1;
                for player in &ei_data.players {
                    draw_player(&mut frame, player, time_ms, 1,
                                0, maxx, 0, maxy, size.height as u32,
                                size.width as u32, frame_index * mspf);
                }
            }
        }
        imgproc::put_text(&mut frame, &*format!("n={}", active_logs_num),
                          Point::new(0, (size.height as f32 * 0.99) as i32),
                          imgproc::FONT_HERSHEY_SIMPLEX, (size.height / 800) as f64,
                          text_color, 1, imgproc::LINE_AA, false).unwrap();

        video.write(&frame).unwrap();
    }
    video.release().unwrap();
}*/

#[cfg(not(target_family = "wasm"))]
fn load_boss_logs(encounter: LMEncounter) -> Vec<EliteInsightData> {
    let success_only = false;
    let lmc = LogManagerCache::get_system_cache().unwrap();
    let logs_data = Arc::new(Mutex::new(Vec::<EliteInsightData>::new()));
    let num_of_logs = lmc.logs_by_filename.len();
    let logs_processed = Arc::new(Mutex::new(0));
    lmc.logs_by_filename.iter().for_each(|(_, lml)| {
        //lmc.logs_by_filename.par_iter().for_each(|(_, lml)| {
        if lml.encounter == encounter
            && lml.dps_report_ei_upload.url.is_some()
            && (lml.encounter_result == LMEncounterResult::Success || !success_only)
        {
            match get_ei_data_cached(&lml.dps_report_ei_upload.url.as_ref().unwrap()) {
                None => {
                    eprintln!(
                        "Failed getting {}",
                        &lml.dps_report_ei_upload.url.as_ref().unwrap()
                    )
                }
                Some(ei_data) => {
                    if ei_data.combat_replay_meta_data.is_some() {
                        logs_data.lock().unwrap().push(ei_data);
                    }
                }
            }
        }
        let mut logs_processed_value = logs_processed.lock().unwrap();
        *logs_processed_value += 1;
        if *logs_processed_value % 500 == 0 {
            println!("Log {} of {} processed.", logs_processed_value, num_of_logs)
        }
    });
    let data = logs_data.lock().unwrap();
    return data.to_vec();
}

#[cfg(not(target_family = "wasm"))]
fn load_boss_logs_by_year(
    encounter: LMEncounter,
    year: i32,
    success_only: bool,
) -> Vec<(String, EliteInsightData)> {
    let lmc = LogManagerCache::get_system_cache().unwrap();
    let logs_data = Arc::new(Mutex::new(vec![]));
    let num_of_logs = lmc.logs_by_filename.len();
    let logs_processed = Arc::new(Mutex::new(0));
    lmc.logs_by_filename.iter().for_each(|(_, lml)| {
        //lmc.logs_by_filename.par_iter().for_each(|(_, lml)| {
        if lml.encounter == encounter
            && lml.dps_report_ei_upload.url.is_some()
            && (lml.encounter_result == LMEncounterResult::Success || !success_only)
            && lml.encounter_start_time.year() == year
        {
            match get_ei_data_cached(&lml.dps_report_ei_upload.url.as_ref().unwrap()) {
                None => {
                    eprintln!(
                        "Failed getting {}",
                        &lml.dps_report_ei_upload.url.as_ref().unwrap()
                    )
                }
                Some(ei_data) => {
                    if ei_data.combat_replay_meta_data.is_some() {
                        logs_data
                            .lock()
                            .unwrap()
                            .push((lml.dps_report_ei_upload.url.clone().unwrap(), ei_data));
                    }
                }
            }
        }
        let mut logs_processed_value = logs_processed.lock().unwrap();
        *logs_processed_value += 1;
        if *logs_processed_value % 500 == 0 {
            println!("Log {} of {} processed.", logs_processed_value, num_of_logs)
        }
    });
    let data = logs_data.lock().unwrap();
    return data.to_vec();
}

#[cfg(not(target_family = "wasm"))]
unsafe fn create_movement_video(encounter: LMEncounter) {
    let t_start = std::time::SystemTime::now();
    let logs_data = load_boss_logs(encounter);
    println!(
        "Loaded {} logs in {:.2}s",
        logs_data.len(),
        t_start.elapsed().unwrap().as_secs_f64()
    );
    //render_movement_video(logs_data);
}

#[allow(dead_code)]
fn test_all_logs() {
    for encounter in LMEncounter::iter() {
        println!("testing all {:?} logs ...", encounter);
        //load_boss_logs(encounter);
    }
}

#[allow(dead_code)]
fn test() {
    /*let eid = get_ei_data_cached(&"https://dps.report/p0n1-20221003-203453_qadim".to_string());
    println!("{}", &eid.as_ref().unwrap().get_skill_by_id(23285).unwrap().name);
    println!("{}", &eid.as_ref().unwrap().get_buff_by_id(52040).unwrap().name);
    println!("{}", &eid.as_ref().unwrap().get_damage_mod_by_id(-2079830864).unwrap().name);
    for player in eid.unwrap().players {
        print!("{:?},", player.get_weapon_type(LandWeapon, WeaponSet1, MainHandSlot));
        print!("{:?},", player.get_weapon_type(LandWeapon, WeaponSet1, OffHandSlot));
        print!("{:?},", player.get_weapon_type(LandWeapon, WeaponSet2, MainHandSlot));
        print!("{:?},", player.get_weapon_type(LandWeapon, WeaponSet2, OffHandSlot));
        print!("{:?},", player.get_weapon_type(UnderwaterWeapon, WeaponSet1, MainHandSlot));
        print!("{:?},", player.get_weapon_type(UnderwaterWeapon, WeaponSet2, MainHandSlot));
    }*/
}

/*
fn reupload_old_logs() {
    let db_filename = "C:/Users/pv42/AppData/Local/ArcdpsLogManager/LogDataCache.json";
    let data = std::fs::read_to_string(db_filename).unwrap();
    let api = DpsReportApi::default();
    let mut lmd: LogManagerCache = serde_json::from_str(&data[0..]).expect("JSON was not well-formatted"); // strip a weird unicode char
    let mut lbf = lmd.logs_by_filename.clone();
    for (file_name, log) in &mut lbf {
        if log.dps_report_ei_upload.url.is_some() && log.encounter.is_raid_boss() {
            match get_ei_data_cached(&(log).dps_report_ei_upload.url.as_ref().unwrap()) {
                None => {}
                Some(eid) => {
                    let player_has_data = false;
                    //println!("{:?}, {}", eid.elite_insights_version, eid.combat_replay_meta_data.is_some());
                    if !eid.combat_replay_meta_data.is_some() {
                        println!("reuploading {} from {}", file_name, log.dps_report_ei_upload.url.as_ref().unwrap());
                        match api.upload_file(file_name) {
                            None => { println!("Upload failed") }
                            Some(r) => {
                                match r {
                                    EliteInsightDataResult::Data(api_result) => {
                                        println!("uplaoded {} as {}", &file_name, api_result.permalink);
                                        let mut newlog = (*log).clone();
                                        //(*log).dps_report_ei_upload.url = Some(api_result.permalink);
                                        newlog.dps_report_ei_upload.url = Some(api_result.permalink);
                                        lmd.logs_by_filename.insert(String::from(file_name), newlog);
                                        //println!("{}", lmd.logs_by_filename.get(file_name).as_ref().unwrap().dps_report_ei_upload.url.unwrap());
                                        let mut file = File::create(db_filename).unwrap();
                                        file.write_all(serde_json::to_string(&lmd).unwrap().as_bytes()).unwrap();
                                        println!("updated file");
                                    }
                                    EliteInsightDataResult::Error(err) => { println!("Upload error: {}", err.error) }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}*/
#[allow(dead_code)]
fn test_upload() {
    /*let api = DpsReportApi::default();
    let file_name = "C:\\Users\\pv42\\Documents\\Guild Wars 2\\addons\\arcdps\\arcdps.cbtlogs\\Dhuum\\Lilith Caslin\\20210523-210204.zevtc";
    println!("{:?}", api.upload_file(&String::from(file_name)));*/
}

fn load_kerchu_sab_bombs_cache(cache_fn: &str) -> anyhow::Result<HashMap<String, String>> {
    let file = File::open(cache_fn)?;
    let reader = BufReader::new(file);
    let result = serde_json::from_reader(reader)?;
    Ok(result)
}

#[cfg(not(target_family = "wasm"))]
fn load_ker_sab_logs() -> HashMap<String, String> {
    let cache_fn = "E:\\GW2LogsData\\kerchu_sab23\\cache_file.json";
    let path = "E:\\GW2LogsData\\kerchu_sab23\\log_files\\";
    let mut logs_cache = load_kerchu_sab_bombs_cache(cache_fn).unwrap_or_default();
    println!("looking at {path}");
    let mut skip = 25;
    for entry in fs::read_dir(path).unwrap() {
        skip -= 1;
        if skip > 0 {
            continue;
        }
        let entry = entry.unwrap();
        if entry.path().is_file() {
            let path_str = entry.path().to_str().unwrap().to_string();
            if !logs_cache.contains_key(&path_str) {
                println!("uploading {path_str}");
                match DpsReportApi::default().upload_file(&path_str) {
                    Some(EliteInsightDataResult::Data(result)) => {
                        logs_cache.insert(path_str, result.permalink);
                        let file = File::create(cache_fn).unwrap();
                        serde_json::to_writer(BufWriter::new(file), &logs_cache).unwrap();
                    }
                    None => {
                        println!("failed (None): {path_str}");
                    }
                    Some(EliteInsightDataResult::Error(err)) => {
                        println!("failed (E:{err:?}) : {path_str}");
                    }
                }
            }
        }
    }
    logs_cache
}

#[cfg(not(target_family = "wasm"))]
fn kerchu_sab_bombs() {
    let player_match = vec![
        "Rickzter.6859",
        "Kerchu.1906",
        "Demolition Dieter.6952",
        "SyNyxthete.2104",
        "KarlFranzOtto.7863",
        "dYssy.2475",
        "Shauwny.5184",
        "Vivve.3049",
        "Zebrada.9852",
        "Polly.2695",
    ];
    /*let player_match = vec![
        "Bobby.5261",
        "NotOverlyCheesy.9427",
        "Vivve.3049",
        "CaptainBloodloss.5732 	",
        "RDEF.8513",
        "infurion.5967",
        "PVzweiundvierzig.7381",
        "RisayaKinan.9876",
        "flare.3584",
        "Kerchu.1906",
        "Aegas.1069",
        "Warotrix.9124",
        "rivvyn.6257",
    ];*/
    /*let mut logs = load_boss_logs_by_year(LMEncounter::Sabetha, 2023, true);
    logs.append(&mut load_boss_logs_by_year(LMEncounter::Sabetha, 2022, true));
    logs.append(&mut load_boss_logs_by_year(LMEncounter::Sabetha, 2021, true));
    let logs_cache: Vec<(String,String)> = logs.into_iter().map(|(url, _ei)| ("".to_string(), url)).collect();*/
    let logs_cache = load_ker_sab_logs();
    let total_logs = logs_cache.len();

    let mut player_tot_bombs = HashMap::new();
    let mut player_own_bomb = HashMap::new();
    let mut player_bombed = HashMap::new();
    let mut i = 0;
    for (_path, url) in logs_cache {
        let bomb_timer = Duration::seconds(3);
        let bomb_r = 240.0; // todo
        let ei_json = get_ei_data_cached(&url);
        if let Some(ei_json) = ei_json {
            let mut p_count = 0;
            for player in ei_json.players.iter() {
                if player_match
                    .iter()
                    .find(|s| s.to_string() == player.account())
                    .is_some()
                {
                    p_count += 1;
                }
            }
            if p_count < 4 {
                continue;
            }
            let inch_to_pixel = &ei_json
                .combat_replay_meta_data
                .as_ref()
                .unwrap()
                .inch_to_pixel
                .clone();
            for event in ei_json
                .get_mechanic_by_name("Timed Bomb")
                .unwrap()
                .mechanics_data
                .iter()
            {
                if event.get_time().num_seconds() < 5 {
                    continue; // skip 1st bomb
                }
                // get bomb player
                let bomb_player = ei_json
                    .players
                    .iter()
                    .find(|p| p.name() == event.actor.clone())
                    .unwrap()
                    .clone();
                // if anyone is dead ignore
                let mut skip = false;
                for player in ei_json.players.iter() {
                    if player.is_dead_at_time(
                        bomb_timer + event.get_time() - Duration::milliseconds(500),
                    ) == Some(true)
                    {
                        skip = true;
                    }
                }
                if skip {
                    continue;
                }
                *player_own_bomb
                    .entry(bomb_player.account().to_string())
                    .or_insert(0) += 1;
                let exp_pos = bomb_player
                    .get_position_at_time(bomb_timer + event.get_time(), 150)
                    .unwrap();

                for player in ei_json.players.iter() {
                    *player_tot_bombs
                        .entry(player.account().to_string())
                        .or_insert(0) += 1;
                    if player.name() == bomb_player.name() {
                        continue;
                    }
                    let pos = player
                        .get_position_at_time(bomb_timer + event.get_time(), 150)
                        .unwrap();
                    let dist =
                        exp_pos.dist(&pos) / inch_to_pixel + player.hitbox_width() as f32 / 2.0;
                    //println!("{url} {:6.3} {:4.1},  {:?}<->{:?}, {ac}", event.time as f32 / 1000.0, dist, pos, exp_pos);
                    if dist < bomb_r {
                        *player_bombed
                            .entry(bomb_player.account().to_string())
                            .or_insert(0) += 1;
                    }
                }
            }
        }
        i += 1;
        println!("{i} / {}", total_logs);
    }
    println!(
        "{:22}| Bombs (% of total) | others Bombed (avg per bomb)",
        "Player"
    );
    for (player, total) in player_tot_bombs {
        if total < 20 {
            continue;
        }
        let own = player_own_bomb.get(&player).unwrap_or(&0);
        let bombed = player_bombed.get(&player).unwrap_or(&0);
        let get_bomb_pc = *own as f32 / total as f32 * 100.0;
        let avg_per_bomb = *bombed as f32 / *own as f32;
        println!("{player:22}|         {own:4} ({get_bomb_pc:2.0}%) |      {bombed:4} ({avg_per_bomb:3.1})")
    }
}

/*
fn ines() {
    let logs = load_boss_logs_by_year(LMEncounter::Xera, 2023, true);
    let mut no_tps = HashMap::new();
    let mut present_counts = HashMap::<String, u32>::new();
    for (url, log) in logs {
        let counts = log.get_mechanic_counts("TP Out", None);
        for player in log.players {
            if player.toughness_rank() > 7 && !counts.contains_key(player.name()) {
                continue;
            }
            *present_counts
                .entry(player.account().to_string())
                .or_insert(0) += 1;
            if !counts.contains_key(player.name()) {
                no_tps
                    .entry(player.account().to_string())
                    .or_insert(vec![])
                    .push(url.clone());
            }
        }
    }
    println!("Expected value is 19.7%");
    for (acc, total) in present_counts {
        if total <= 2 {
            continue;
        }
        let urls = no_tps.remove(&acc).unwrap_or_default();
        let count = urls.len();
        let percent = count as f32 / total as f32 * 100.0;
        println!("{acc}: {count}/{total} ({percent:.1}%)");
        for url in urls {
            println!("{}", url)
        }
        println!()
    }
} */

#[cfg(not(target_family = "wasm"))]
fn print_profs() {
    let mut profs = HashSet::new();
    let lmc = LogManagerCache::get_system_cache().unwrap();
    for (_, lml) in lmc.logs_by_filename {
        if let Some(url) = lml.dps_report_ei_upload.url {
            if let Some(data) = get_ei_data_cached(&url) {
                for player in data.players.iter() {
                    if !profs.contains(&player.profession) {
                        profs.insert(player.profession.clone());
                        println!("{:?}", player.profession);
                    }
                }
            }
        }
    }
}

fn main() {
    //test_all_logs()
    //test()
    //reupload_old_logs();
    //unsafe { create_movement_video(LMEncounter::VG) }
    if cfg!(target_family = "wasm") {
        yew_main::yew_main();
    } else {
        //ines();
        //print_profs();
        //kerchu_sab_bombs()
    }

    //println!("{}",f64::NAN.to_string())
    //render_3d::main_3d();
    //test_upload();
    //crate::dhuum_stats::green_times()
}
