use rodio::{Decoder, OutputStream, Sink};
use std::fs::File;
use std::io::BufReader;
use crate::db_entity::lot_alarm::LotAlarm;

pub struct AudioPlayer {
    _stream: OutputStream,
    sink: Sink,
}

pub fn create_player() -> AudioPlayer {
    let (_stream, handle) = OutputStream::try_default().unwrap();
    let sink = Sink::try_new(&handle).unwrap();

    AudioPlayer { _stream, sink }
}

fn play_alarm(player: &AudioPlayer) {
    if player.sink.empty() {
        let file = File::open("alarm.wav").unwrap();
        let source = Decoder::new(BufReader::new(file)).unwrap();

        player.sink.append(source);
    }
}
pub fn check_and_play_sound(alarms: &Vec<LotAlarm>, player: &AudioPlayer) {
        let has_unconfirmed = alarms.iter().any(|a| a.status.eq("0") );

        if has_unconfirmed {
            play_alarm(player);
        }
}
