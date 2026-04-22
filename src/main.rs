pub mod audio;
pub mod config;
pub mod db;
pub mod db_entity;
pub mod ui;

use eframe::egui;

use crate::audio::{AudioPlayer, check_and_play_sound, create_player};
use crate::ui::run_app;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tokio::time::{Duration, sleep};


#[derive(Debug, Deserialize, Serialize)]
pub struct DetectResult {
    slot_id: i32,
    gls_id: String,
    pnl_id: String,
    aoi_coor_x: f64,
    aoi_coor_y: f64,
    count: usize,
}

fn query_defects(lot_id: &str) -> Option<Vec<DetectResult>> {


    Some(vec![
        DetectResult {
            slot_id: 1,
            gls_id: "GLS001".into(),
            pnl_id: "PNL001".into(),
            aoi_coor_x: 120.0,
            aoi_coor_y: 300.0,
            count: 3,
        },
        DetectResult {
            slot_id: 1,
            gls_id: "GLS002".into(),
            pnl_id: "PNL002".into(),
            aoi_coor_x: 200.0,
            aoi_coor_y: 150.0,
            count: 5,
        },
    ])
}

fn main() {
    run_app();
}
