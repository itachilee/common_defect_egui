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




fn main() {
    run_app();
}
