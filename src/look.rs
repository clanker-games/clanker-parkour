//! What a runner looks like: who they are, and what they have on. A [`Look`] is a choice
//! in each [`Row`], any with any, and the mirror at home goes through them. The shapes
//! are `src/people.rs`, a solid for each piece in each of its colors, and [`Look::worn`]
//! says which of them a body is drawn with.
//!
//! No move reads any of it. Friends are told apart by their tops: no two who play have
//! one of the same color, which [`Look::apart`] sees to.

use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::pose::Style;

/// The colors of all that is cloth, by name and as the menu shows them. The first eight are
/// the tops the eight begin in, and `src/people.rs` has each as a color of the palette.
pub const COLORS: [(&str, Color); 12] = [
    ("Orange", Color::hex(0xe2_72_39)),
    ("Blue", Color::hex(0x55_84_cb)),
    ("Green", Color::hex(0x5c_af_74)),
    ("Violet", Color::hex(0xb8_55_cf)),
    ("Gold", Color::hex(0xe5_aa_22)),
    ("Teal", Color::hex(0x43_86_98)),
    ("Red", Color::hex(0xab_4a_3c)),
    ("White", Color::hex(0xee_ea_e0)),
    ("Charcoal", Color::hex(0x3f_44_50)),
    ("Navy", Color::hex(0x2a_36_58)),
    ("Khaki", Color::hex(0xc4_a5_68)),
    ("Slate", Color::hex(0x5f_65_70)),
];
pub const SKINS: [(&str, Color); 6] = [
    ("Fair", Color::hex(0xed_cf_ae)),
    ("Rose", Color::hex(0xe0_bd_9c)),
    ("Warm", Color::hex(0xd6_a5_80)),
    ("Tan", Color::hex(0xae_7e_60)),
    ("Brown", Color::hex(0x7c_55_3c)),
    ("Deep", Color::hex(0x5c_3d_2c)),
];
pub const DYES: [(&str, Color); 8] = [
    ("Black", Color::hex(0x20_24_2e)),
    ("Dark", Color::hex(0x49_1c_18)),
    ("Brown", Color::hex(0x8e_5a_3c)),
    ("Ginger", Color::hex(0xc4_58_28)),
    ("Blond", Color::hex(0xdc_b0_58)),
    ("Grey", Color::hex(0xb0_ad_aa)),
    ("Teal", Color::hex(0x3c_96_a4)),
    ("Violet", Color::hex(0x98_50_b8)),
];
pub const HAIRS: [&str; 6] = ["Short", "Cropped", "Tail", "Curls", "Bob", "Shaved"];
pub const HATS: [&str; 6] = ["None", "Band", "Cap", "Beanie", "Headphones", "Helmet"];
pub const TOPS: [&str; 6] = ["Tee and pack", "Striped shirt", "Vest", "Hoodie", "Puffer", "Jersey"];
pub const LEGS: [&str; 5] = ["Joggers", "Cargos", "Tights", "Shorts", "Track pants"];
/// How one runs, a [`Style`] each.
pub const RUNS: [&str; 2] = ["Athletic", "Light"];

/// The tops and legs that something is asked of.
pub const TEE: usize = 0;
pub const STRIPED: usize = 1;
pub const VEST: usize = 2;
pub const HOODIE: usize = 3;
pub const PUFFER: usize = 4;
pub const JERSEY: usize = 5;
pub const CARGOS: usize = 1;
pub const TIGHTS: usize = 2;
pub const SHORTS: usize = 3;
pub const TRACK: usize = 4;
pub const SHAVED: usize = 5;
pub const WHITE: usize = 7;
const CHARCOAL: usize = 8;

/// One thing there is to choose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Skin,
    Hair,
    Dye,
    Hat,
    HatColor,
    Top,
    TopColor,
    Legs,
    LegsColor,
    Shoes,
    Run,
}

impl Row {
    pub const ALL: [Row; 11] = [
        Row::Top, Row::TopColor, Row::Legs, Row::LegsColor, Row::Shoes, Row::Hat, Row::HatColor, Row::Hair, Row::Dye, Row::Skin, Row::Run,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Row::Skin => "SKIN",
            Row::Hair => "HAIR",
            Row::Hat => "HAT",
            Row::Top => "TOP",
            Row::Legs => "LEGS",
            Row::Shoes => "SHOES",
            Row::Run => "RUN",
            Row::Dye | Row::HatColor | Row::TopColor | Row::LegsColor => "",
        }
    }

    /// How many there are.
    pub fn count(self) -> usize {
        self.colors().map_or_else(|| self.names().len(), <[_]>::len)
    }

    /// What it is a choice between where that is not colors.
    pub fn names(self) -> &'static [&'static str] {
        match self {
            Row::Hair => &HAIRS,
            Row::Hat => &HATS,
            Row::Top => &TOPS,
            Row::Legs => &LEGS,
            Row::Run => &RUNS,
            _ => &[],
        }
    }

    pub fn colors(self) -> Option<&'static [(&'static str, Color)]> {
        match self {
            Row::Skin => Some(&SKINS),
            Row::Dye => Some(&DYES),
            Row::HatColor | Row::TopColor | Row::LegsColor | Row::Shoes => Some(&COLORS),
            _ => None,
        }
    }
}

/// What someone looks like: which of each [`Row`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    pub skin: u8,
    pub hair: u8,
    pub dye: u8,
    pub hat: u8,
    pub hat_color: u8,
    pub top: u8,
    pub top_color: u8,
    pub legs: u8,
    pub legs_color: u8,
    pub shoes: u8,
    /// How they run, which a look from before there was a choice does not say: that is the first.
    #[serde(default)]
    pub run: u8,
}

/// What each seat has on to begin with.
pub const FIRST: [Look; 8] = [
    Look { skin: 2, hair: 0, dye: 1, hat: 1, hat_color: 7, top: 0, top_color: 0, legs: 0, legs_color: 8, shoes: 7, run: 0 },
    Look { skin: 4, hair: 1, dye: 0, hat: 2, hat_color: 4, top: 1, top_color: 1, legs: 0, legs_color: 10, shoes: 0, run: 0 },
    Look { skin: 1, hair: 2, dye: 2, hat: 0, hat_color: 7, top: 2, top_color: 2, legs: 2, legs_color: 9, shoes: 4, run: 0 },
    Look { skin: 3, hair: 1, dye: 0, hat: 3, hat_color: 5, top: 3, top_color: 3, legs: 3, legs_color: 11, shoes: 7, run: 0 },
    Look { skin: 0, hair: 3, dye: 3, hat: 0, hat_color: 2, top: 4, top_color: 4, legs: 4, legs_color: 9, shoes: 7, run: 0 },
    Look { skin: 5, hair: 3, dye: 0, hat: 4, hat_color: 4, top: 5, top_color: 5, legs: 1, legs_color: 10, shoes: 0, run: 0 },
    Look { skin: 1, hair: 4, dye: 0, hat: 1, hat_color: 7, top: 1, top_color: 6, legs: 3, legs_color: 8, shoes: 4, run: 0 },
    Look { skin: 4, hair: 5, dye: 0, hat: 2, hat_color: 6, top: 0, top_color: 7, legs: 0, legs_color: 11, shoes: 6, run: 0 },
];

impl Look {
    pub fn get(&self, row: Row) -> usize {
        let mut own = *self;
        usize::from(*own.at(row))
    }

    fn at(&mut self, row: Row) -> &mut u8 {
        match row {
            Row::Skin => &mut self.skin,
            Row::Hair => &mut self.hair,
            Row::Dye => &mut self.dye,
            Row::Hat => &mut self.hat,
            Row::HatColor => &mut self.hat_color,
            Row::Top => &mut self.top,
            Row::TopColor => &mut self.top_color,
            Row::Legs => &mut self.legs,
            Row::LegsColor => &mut self.legs_color,
            Row::Shoes => &mut self.shoes,
            Row::Run => &mut self.run,
        }
    }

    pub fn set(&mut self, row: Row, to: usize) {
        *self.at(row) = (to % row.count()) as u8;
    }

    /// Goes `by` on in a row, round and round, past the tops of `others`.
    pub fn turn(&mut self, row: Row, by: i32, others: &[Look]) {
        let count = row.count() as i32;
        for _ in 0..count {
            let next = (self.get(row) as i32 + by).rem_euclid(count) as usize;
            self.set(row, next);
            if row != Row::TopColor || !self.is_as(others) {
                return;
            }
        }
    }

    /// Whether one of `others` has a top of this one's color.
    pub fn is_as(&self, others: &[Look]) -> bool {
        others.iter().any(|other| other.top_color == self.top_color)
    }

    /// The same look, with a top of the next color that none of `others` has where one has
    /// this one's.
    pub fn apart(mut self, others: &[Look]) -> Look {
        if self.is_as(others) {
            self.turn(Row::TopColor, 1, others);
        }
        self
    }

    /// The same with every choice one there is, for a look that an older or a newer game saved.
    pub fn mended(mut self) -> Look {
        for row in Row::ALL {
            let had = self.get(row);
            self.set(row, had);
        }
        self
    }

    pub fn is_whole(&self) -> bool {
        Row::ALL.into_iter().all(|row| self.get(row) < row.count())
    }

    pub fn style(&self) -> Style {
        if self.run == 1 { Style::Light } else { Style::Athletic }
    }

    /// The solids it is drawn with, by the bone each is on.
    pub fn worn(&self) -> Worn {
        let row = |row: Row| self.get(row).min(row.count() - 1);
        let (skin, top, cloth, legs, pants) = (row(Row::Skin), row(Row::Top), row(Row::TopColor), row(Row::Legs), row(Row::LegsColor));
        let (hair, dye, hat) = (row(Row::Hair), row(Row::Dye), row(Row::Hat));
        let bare = |piece: Piece| Some(name(piece, 0, skin));
        let (upper_arm, forearm, cuff) = match top {
            TEE | JERSEY => (name(Piece::Sleeve, 0, cloth), None, Some(if cloth == WHITE { CHARCOAL } else { WHITE })),
            VEST => ("", None, Some(cloth)),
            PUFFER => (name(Piece::Sleeve, 2, cloth), Some(name(Piece::Forearm, 1, cloth)), None),
            _ => (name(Piece::Sleeve, 1, cloth), Some(name(Piece::Forearm, 0, cloth)), None),
        };
        let covered = hat == 2 || hat == 3 || hat == 5;
        Worn {
            chest: name(Piece::Chest, top, cloth),
            hips: name(Piece::Hips, 0, pants),
            head: [
                bare(Piece::Head),
                (hair != SHAVED).then(|| name(if covered { Piece::HairUnder } else { Piece::Hair }, hair, dye)),
                (hat != 0).then(|| name(Piece::Hat, hat - 1, row(Row::HatColor))),
            ],
            // What a long sleeve hides is not drawn.
            upper_arm: [if forearm.is_some() { None } else { bare(Piece::BareUpper) }, (top != VEST).then_some(upper_arm)],
            forearm: [if forearm.is_some() { None } else { bare(Piece::BareFore) }, forearm],
            hand: [bare(Piece::Hand), cuff.map(|color| name(Piece::Cuff, 0, color))],
            thigh: name(Piece::Thigh, legs, pants),
            shin: [(legs == SHORTS).then(|| name(Piece::BareShin, 0, skin)), Some(name(Piece::Shin, legs, pants))],
            shoe: name(Piece::Shoe, 0, row(Row::Shoes)),
        }
    }
}

/// The solids of a body, by the bone each hangs from.
#[derive(Clone, Copy, Debug)]
pub struct Worn {
    pub chest: &'static str,
    pub hips: &'static str,
    pub head: [Option<&'static str>; 3],
    pub upper_arm: [Option<&'static str>; 2],
    pub forearm: [Option<&'static str>; 2],
    pub hand: [Option<&'static str>; 2],
    pub thigh: &'static str,
    pub shin: [Option<&'static str>; 2],
    pub shoe: &'static str,
}

/// The one that shows how a move goes, all of one pale color.
pub const GHOST: Worn = Worn {
    chest: "ghost_chest",
    hips: "ghost_hips",
    head: [Some("ghost_head"), None, None],
    upper_arm: [Some("ghost_upper"), None],
    forearm: [Some("ghost_fore"), None],
    hand: [Some("ghost_hand"), None],
    thigh: "ghost_thigh",
    shin: [Some("ghost_shin"), None],
    shoe: "ghost_shoe",
};

/// A kind of solid that comes in several shapes and several colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Head,
    BareUpper,
    BareFore,
    Hand,
    BareShin,
    Hair,
    /// The same hair as it is under a hat.
    HairUnder,
    Hat,
    Chest,
    /// Short, long and puffed.
    Sleeve,
    Forearm,
    Cuff,
    Hips,
    Thigh,
    Shin,
    Shoe,
}

impl Piece {
    pub const ALL: [Piece; 16] = [
        Piece::Head, Piece::BareUpper, Piece::BareFore, Piece::Hand, Piece::BareShin, Piece::Hair, Piece::HairUnder, Piece::Hat,
        Piece::Chest, Piece::Sleeve, Piece::Forearm, Piece::Cuff, Piece::Hips, Piece::Thigh, Piece::Shin, Piece::Shoe,
    ];

    /// How many shapes of it there are, how many colors, and what its solids are called.
    pub const fn kinds(self) -> (usize, usize, &'static str) {
        let (skins, dyes, colors) = (SKINS.len(), DYES.len(), COLORS.len());
        match self {
            Piece::Head => (1, skins, "head"),
            Piece::BareUpper => (1, skins, "bare_upper"),
            Piece::BareFore => (1, skins, "bare_fore"),
            Piece::Hand => (1, skins, "hand"),
            Piece::BareShin => (1, skins, "bare_shin"),
            Piece::Hair => (SHAVED, dyes, "hair"),
            Piece::HairUnder => (SHAVED, dyes, "hair_under"),
            Piece::Hat => (HATS.len() - 1, colors, "hat"),
            Piece::Chest => (TOPS.len(), colors, "chest"),
            Piece::Sleeve => (3, colors, "sleeve"),
            Piece::Forearm => (2, colors, "forearm"),
            Piece::Cuff => (1, colors, "cuff"),
            Piece::Hips => (1, colors, "hips"),
            Piece::Thigh => (LEGS.len(), colors, "thigh"),
            Piece::Shin => (LEGS.len(), colors, "shin"),
            Piece::Shoe => (1, colors, "shoe"),
        }
    }
}

/// The solid of a piece by its shape and its color.
pub fn name(piece: Piece, shape: usize, color: usize) -> &'static str {
    static NAMES: OnceLock<Vec<Vec<&'static str>>> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        let of = |piece: Piece| {
            let (shapes, colors, word) = piece.kinds();
            let each = (0..shapes).flat_map(|shape| (0..colors).map(move |color| (shape, color)));
            each.map(|(shape, color)| -> &'static str { format!("{word}_{shape}_{color}").leak() }).collect()
        };
        Piece::ALL.into_iter().map(of).collect()
    });
    names[piece as usize][shape * piece.kinds().1 + color]
}
