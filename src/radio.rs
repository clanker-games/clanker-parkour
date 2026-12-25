//! The radio: its stations, and which of them one has on and how loud. Each plays one song,
//! round and round, by the clock of the match and for everyone the same, whether anyone listens
//! or not. The songs are made by `cargo run --release --example music`, but for The Cafe, which is
//! Zakiro's and is cut by `scripts/song.py`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// A station. What is kept is its `name`: never change one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    pub name: &'static str,
    pub sound: &'static str,
    /// Where it is on the dial, what it is called, and what it plays.
    pub dial: &'static str,
    pub title: &'static str,
    pub plays: &'static str,
    pub color: Color,
}

/// Up the dial.
pub const STATIONS: [Station; 7] = [
    Station { name: "lofi", sound: "radio_lofi", dial: "88.1", title: "ROOFTOP", plays: "lo-fi beats", color: Color::hex(0xe0_a0_6a) },
    Station { name: "night", sound: "radio_night", dial: "92.4", title: "NIGHT DRIVE", plays: "synthwave", color: Color::hex(0xe8_5f_b0) },
    Station { name: "cafe", sound: "radio_cafe", dial: "94.1", title: "THE CAFE", plays: "mellow tunes", color: Color::hex(0xd8_8a_78) },
    Station { name: "jungle", sound: "radio_jungle", dial: "96.7", title: "FULL SPRINT", plays: "drum & bass", color: Color::hex(0x8f_d0_74) },
    Station { name: "funk", sound: "radio_funk", dial: "101.5", title: "THE STOOP", plays: "funk", color: Color::hex(0xf0_b8_30) },
    Station { name: "ambient", sound: "radio_ambient", dial: "104.3", title: "HIGH AIR", plays: "ambient", color: Color::hex(0x7f_c8_e0) },
    Station { name: "chip", sound: "radio_chip", dial: "107.9", title: "COIN-OP", plays: "chiptune", color: Color::hex(0x9a_8c_f0) },
];

/// How loud it goes.
pub const LOUDEST: u8 = 10;

/// What one has on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Radio {
    /// 0 is off, and the first station 1.
    pub on: u8,
    pub loud: u8,
}

impl Default for Radio {
    /// The first station, for one who has not turned the dial yet.
    fn default() -> Radio {
        Radio { on: 1, loud: 7 }
    }
}

impl Radio {
    pub fn station(&self) -> Option<&'static Station> {
        STATIONS.get(usize::from(self.on).checked_sub(1)?)
    }

    /// Times the song's own level: an ear hears even steps where each is a share of the last.
    pub fn level(&self) -> f32 {
        let share = f32::from(self.loud) / f32::from(LOUDEST);
        share * share
    }

    pub fn is_whole(&self) -> bool {
        usize::from(self.on) <= STATIONS.len() && self.loud <= LOUDEST
    }
}

/// A radio as it is kept, its station by its name, as a later game may have others.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptRadio {
    /// Empty when it is off.
    pub station: String,
    pub loud: u8,
}

impl Default for KeptRadio {
    fn default() -> KeptRadio {
        Radio::default().into()
    }
}

impl From<Radio> for KeptRadio {
    fn from(radio: Radio) -> KeptRadio {
        KeptRadio { station: radio.station().map_or_else(String::new, |station| station.name.into()), loud: radio.loud }
    }
}

impl From<&KeptRadio> for Radio {
    /// Off for a station there is not.
    fn from(kept: &KeptRadio) -> Radio {
        let on = STATIONS.iter().position(|station| station.name == kept.station).map_or(0, |k| k as u8 + 1);
        Radio { on, loud: kept.loud.min(LOUDEST) }
    }
}
