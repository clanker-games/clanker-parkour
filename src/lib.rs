//! The game. So far it is its moves and places to do them in: an island made by code
//! whose ledges and bars are found from its shape, and up to eight runners who climb,
//! vault, run on walls and swing over it together. `docs/ledges.md` and
//! `docs/moves.md` are the design.
//!
//! Its tuning is `tuning.toml`, its asset files go in `assets/`, and its tests are
//! in `tests/`. `cargo sim` runs it headless; `cargo play` opens its window.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use areas::{Area, taghouse, underground};
use camera::Eye;
use drill::{Run as Drill, place_of, town_of};
use gait::Gait;
use guide::Guide;
use hints::{Needs, Practice, Skill, Trying, Was};
use home::Used;
use look::Look;
use menu::Menu;
use phone::{Page, Phone, Sees};
use race::{Hand, KeptRaces, Races, Racing};
use radio::{KeptRadio, Radio};
use runner::{Did, Mode, Moves, Runner, Want, wrapped};
use sound::Ground;
use tag::Round;
use town::{Town, town};

pub mod areas;
pub mod bar;
pub mod build;
pub mod camera;
pub mod details;
pub mod dive;
pub mod dress;
pub mod drill;
pub mod drills;
pub mod esc_menu;
pub mod fall;
pub mod figure;
pub mod flags;
pub mod gait;
pub mod geom;
pub mod guide;
pub mod hints;
pub mod home;
pub mod ledge;
pub mod look;
pub mod marks;
pub mod menu;
pub mod net;
pub mod older;
pub mod pale;
pub mod people;
pub mod phone;
pub mod pose;
pub mod pose_dive;
pub mod pose_low;
pub mod race;
pub mod radio;
pub mod runner;
pub mod shapes;
pub mod slide;
pub mod sound;
pub mod tag;
pub mod tag_seen;
pub mod town;
pub mod track;
pub mod under;
pub mod vault;
pub mod wall;
pub mod way;

/// The canvas, in pixels.
pub const CANVAS_SIZE: (u32, u32) = (640, 360);

/// The most players of a match.
pub const SEATS: usize = 8;
/// How many of them start side by side: the others stand in a second row.
pub const ABREAST: usize = 4;

/// The way toward the sun, its length the steps it lifts what faces it.
pub const LIGHT: Vec3 = vec3(-0.55, 0.75, 0.95);
/// The color of the light and of the shade.
pub const TINT: (Color, Color) = (Color::rgba(255, 214, 150, 44), Color::rgba(70, 84, 160, 64));
/// Where the haze begins and where it hides all, in units.
const HAZE: (f32, f32) = (320.0, town::SEEN);
/// How far up and down the view tilts, in radians.
const TILT: (f32, f32) = (-1.2, 1.2);
/// A runner this far down has left the town.
const FALLEN: f32 = -120.0;

/// Steps the picture is white after one is somewhere else at once.
pub(crate) const FLASH: u32 = 18;

const HUD_INK: Color = Color::hex(0xff_f4_d8);
const BAR: HintBar = HintBar { actions: World::ACTIONS, ..HintBar::new(Rect::new(0.0, 349.0, 640.0, 11.0)) };

pub const DROP: Act = Act::of(World::ACTIONS, "drop");
pub const LEDGES: Act = Act::of(World::ACTIONS, "ledges");
pub const VIEW: Act = Act::of(World::ACTIONS, "view");
pub const SPRINT: Act = Act::of(World::ACTIONS, "sprint");
pub const USE: Act = Act::of(World::ACTIONS, "use");
pub const HOME: Act = Act::of(World::ACTIONS, "home");
pub const PHONE: Act = Act::of(World::ACTIONS, "phone");
pub const FLAG: Act = Act::of(World::ACTIONS, "flag");

/// The keys that drop begins on, the first the one a hint names. In a browser Ctrl with
/// W, which is the way ahead, shuts the page, and a page is not asked: there it is C
/// alone.
pub const fn drop_action(browser: bool) -> Action {
    let action = Action::new("drop", "Slide, roll, drop or hang from an edge").pad(Bind::PadEast);
    if browser { action.key(Bind::C) } else { action.key(Bind::Ctrl).key(Bind::C) }
}

/// How a runner is seen. The game is the same in both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum View {
    Behind,
    Eyes,
}

/// Where runners start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Start {
    Home,
    Street,
    Wall,
    Roof,
    Tower,
    Bridge,
    Hill,
    Medina,
    Roofs,
    Site,
    Harbor,
    Concrete,
    Park,
    Cliffs,
    Wood,
    Canyon,
    Garage,
    Underground,
    Taghouse,
}

impl Start {
    /// Every start, by its name in `tuning.toml`.
    pub const ALL: [(&'static str, Start); 19] = [
        ("home", Start::Home),
        ("street", Start::Street),
        ("wall", Start::Wall),
        ("roof", Start::Roof),
        ("tower", Start::Tower),
        ("bridge", Start::Bridge),
        ("hill", Start::Hill),
        ("medina", Start::Medina),
        ("roofs", Start::Roofs),
        ("site", Start::Site),
        ("harbor", Start::Harbor),
        ("concrete", Start::Concrete),
        ("park", Start::Park),
        ("cliffs", Start::Cliffs),
        ("wood", Start::Wood),
        ("canyon", Start::Canyon),
        ("garage", Start::Garage),
        ("underground", Start::Underground),
        ("taghouse", Start::Taghouse),
    ];

    /// The area it is in, or none for the street's.
    pub fn area(self) -> Option<Area> {
        Some(match self {
            Start::Home | Start::Street | Start::Wall | Start::Roof | Start::Tower | Start::Bridge => return None,
            Start::Hill => Area::Hill,
            Start::Medina => Area::Medina,
            Start::Roofs => Area::Roofs,
            Start::Site => Area::Site,
            Start::Harbor => Area::Harbor,
            Start::Concrete => Area::Concrete,
            Start::Park => Area::Park,
            Start::Cliffs => Area::Cliffs,
            Start::Wood => Area::Wood,
            Start::Canyon => Area::Canyon,
            Start::Garage => Area::Garage,
            Start::Underground => Area::Underground,
            Start::Taghouse => Area::Taghouse,
        })
    }

    /// A seat's place: on the ground or a roof, and the way it faces.
    pub fn slot(self, seat: usize) -> (Vec3, f32) {
        if self == Start::Home {
            return home::slot(seat);
        }
        let (front, heading) = self.front(seat % ABREAST);
        if seat < ABREAST {
            return (front, heading);
        }
        // The second row is behind the first or before it, wherever there is room.
        let solids = &town().solids;
        let way = Vec2::from_angle(heading);
        let under = |at: Vec3| solids.floor(at + vec3(0.0, 0.0, 3.0), 6.0).map(|hit| hit.at);
        let stands = |at: &Vec3| {
            let wide = [way, way * -1.0, way.perpendicular(), way.perpendicular() * -1.0].into_iter().all(|to| under(*at + (to * 3.0).at_height(0.0)).is_some());
            wide && solids.fits(&runner::RUNNER.body, *at) && Area::of(at.ground()) == Area::of(front.ground())
        };
        let row = |by: f32| under(front + (way * by).at_height(0.0)).filter(stands);
        let at = [-10.0, 10.0, -16.0, 16.0, -24.0, 24.0].into_iter().find_map(row);
        (at.unwrap_or(front), heading)
    }

    /// A place in the first row, by its place from the left.
    fn front(self, seat: usize) -> (Vec3, f32) {
        let town = town();
        let aside = (seat as f32 - 1.5) * 9.0;
        if let Some(area) = self.area() {
            // Side by side, and all looking the same way.
            let (from, to) = area.start();
            let way = (to - from).normalized();
            let at = area.at() + from + way.perpendicular() * aside;
            let floor = town.solids.floor(at.at_height(area.ground() + 20.0), 40.0).expect("an area's start is on the ground");
            return (floor.at, way.angle());
        }
        let building = |kind: town::Kind| {
            (town.buildings.iter().find(|building| building.kind == kind)).expect("the street has one of each kind")
        };
        let facing = |building: &town::Building| wrapped(building.turn - std::f32::consts::FRAC_PI_2);
        let (at, heading) = match self {
            Start::Street => (vec2(-300.0, aside).at_height(1.0), 0.0),
            Start::Wall => {
                let block = building(town::Kind::Block);
                (block.front(aside * 2.0, 16.0).at_height(1.0), facing(block))
            }
            Start::Roof => {
                let block = building(town::Kind::Block);
                (block.front(aside, -8.0).at_height(block.roof() + 1.0), wrapped(facing(block) + std::f32::consts::PI))
            }
            Start::Tower => {
                let tower = building(town::Kind::Tower);
                (tower.front(aside, 14.0).at_height(1.0), facing(tower))
            }
            // The rest are the areas', given above.
            _ => (vec3(20.0, aside, 49.0), 0.0),
        };
        let floor = town.solids.floor(at, 40.0).map_or(at, |hit| hit.at);
        (floor, heading)
    }
}

/// Who finds the computer at home open as they come in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Welcome {
    /// Whoever has nothing kept from before.
    New,
    Always,
    Never,
}

/// The numbers a person tunes while watching. `tuning.toml` is the only place the
/// values live, and says what each does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub bg_color: Color,
    pub start: Start,
    #[serde(default = "no_welcome")]
    pub welcome: Welcome,
    pub view: View,
    pub show_ledges: bool,
    pub camera_back: f32,
    pub camera_up: f32,
    pub camera_angle: f32,
    pub camera_rush: f32,
    #[serde(default = "camera_vault")]
    pub camera_vault: f32,
    #[serde(default = "camera_swing")]
    pub camera_swing: f32,
    #[serde(default = "camera_ease")]
    pub camera_ease: f32,
    pub look_speed: f32,
    pub moves: Moves,
    #[serde(default = "light_usual")]
    pub light: LightTuning,
    #[serde(default = "hints_usual")]
    pub hints: Needs,
}

/// The engine's soft light (its A227). With all but `shadow_reach` at 0 the shadows have
/// sharp edges and there are no dark corners.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LightTuning {
    /// How far round the view the shadows reach, in units.
    pub shadow_reach: f32,
    /// How far a shadow's edge goes to each side for each unit it falls.
    pub shadow_spread: f32,
    /// How dark the most closed in corner is, of 255, outside and under a roof, and how
    /// near what closes one in stands, in units.
    pub corner: u8,
    pub corner_within: u8,
    pub corner_reach: f32,
    /// How much of its light a thing throws on what is by it.
    pub bounce: f32,
}

// What a world has that was made before there were these.
fn no_welcome() -> Welcome {
    Welcome::Never
}

fn light_usual() -> LightTuning {
    Tuning::default().light
}

fn hints_usual() -> Needs {
    Tuning::default().hints
}

fn camera_vault() -> f32 {
    0.4
}

fn camera_swing() -> f32 {
    0.4
}

fn camera_ease() -> f32 {
    0.08
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// A fact the game emits during a step. `seat` is whose it is, and `ledge` the
/// number of one of the town's. `at` is where it is heard from, which is where it was but
/// that a training place is far over the town, for the ear alone.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// A foot came down, of one who runs on the ground or on a wall.
    Stepped { seat: u32, at: Vec3, on: Ground },
    Jumped { seat: u32, at: Vec3 },
    Landed { seat: u32, at: Vec3, speed: f32, on: Ground },
    Caught { seat: u32, at: Vec3, ledge: u32 },
    Climbed { seat: u32, at: Vec3, ledge: u32 },
    Hopped { seat: u32, at: Vec3 },
    Leapt { seat: u32, at: Vec3 },
    Dropped { seat: u32, at: Vec3 },
    Vaulted { seat: u32, at: Vec3 },
    WallRan { seat: u32, at: Vec3, up: bool },
    Kicked { seat: u32, at: Vec3 },
    Swung { seat: u32, at: Vec3, bar: u32 },
    Flew { seat: u32, at: Vec3 },
    Slid { seat: u32, at: Vec3 },
    Rolled { seat: u32, at: Vec3 },
    /// Too hard a fall: they are down.
    Fell { seat: u32, at: Vec3 },
    GotUp { seat: u32, at: Vec3 },
    Dived { seat: u32, at: Vec3 },
    WentUnder { seat: u32, at: Vec3 },
    /// They fell out of the town and are back at the start, or of a training place and are
    /// back where they began.
    Returned { seat: u32 },
    Joined { seat: u32 },
    Left { seat: u32 },
    /// The mirror or the computer is on, for the `first` time since they began to play, or not.
    Opened { seat: u32, first: bool },
    /// One who is new has closed the computer that was open as they came in.
    Welcomed { seat: u32 },
    /// What they have on is not what it was.
    Dressed { seat: u32 },
    WentTo { seat: u32, drill: u32 },
    /// One step of a training place is done, and there is another.
    Passed { seat: u32, drill: u32 },
    /// All of a training place is done.
    Learned { seat: u32, drill: u32 },
    WentHome { seat: u32 },
    PhoneOut { seat: u32 },
    PhoneAway { seat: u32 },
    /// Another station is on, or it is louder or softer.
    Dialed { seat: u32, station: u32 },
    /// The phone is put away with the radio other than it was.
    Tuned { seat: u32, station: u32 },
    /// They did something once more that they still have a hint for, for the `times`th time.
    Practised { seat: u32, skill: Skill, times: u32 },
    /// Every hint is there again, as they asked.
    HintsBack { seat: u32 },
    /// A first flag is in the ground, and a second, so there is a race.
    FlagPlanted { seat: u32, at: Vec3 },
    RacePlanted { seat: u32 },
    FlagsUp { seat: u32 },
    OnTheMark { seat: u32 },
    /// The clock goes.
    SetOff { seat: u32 },
    RaceLeft { seat: u32 },
    /// They went by a middle flag, or are at the second and have not been by all.
    WentBy { seat: u32 },
    Missed { seat: u32 },
    /// Dots lead to a race from here on, and no more: they are there, or took them up.
    WayAsked { seat: u32 },
    WayEnded { seat: u32, there: bool },
    /// They touched the ground in a race that forbids it.
    Grounded { seat: u32 },
    /// Whoever planted a race forbids the ground in it, or allows it again.
    GroundRuled { seat: u32 },
    /// They are at the second flag, `steps` after the first, and it is the best there is or not.
    Raced { seat: u32, steps: u32, best: bool },
    /// A round of tag is on, which `seat` started. In `players` each who is in it has the bit
    /// of their seat.
    TagBegan { seat: u32, it: u32, players: u32 },
    /// From here on a touch counts. `seat` is it.
    TagOn { seat: u32, players: u32 },
    /// `seat` is it now, touched by who was it, or by no one where that one left.
    Tagged { seat: u32, by: Option<u32>, players: u32 },
    TagJoined { seat: u32, players: u32 },
    TagLeft { seat: u32, players: u32 },
    TagOver { players: u32 },
}

/// A player in the match.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seat {
    pub runner: Runner,
    /// How its body is held, which is only seen.
    pub gait: Gait,
    pub look: Look,
    /// What they put on themself, which is kept for them: `look` but for a top of a friend's
    /// color, in whose place they have the next one on.
    pub chosen: Look,
    /// The way the view faces, and how far it tilts down.
    pub heading: f32,
    pub tilt: f32,
    pub view: View,
    /// Where they see from: their runner's head, with what is sudden taken up.
    #[serde(default)]
    pub eye: Option<Eye>,
    pub shows: bool,
    /// Whether they have touched a button: until then friends do not see them.
    pub here: bool,
    /// What they are choosing at home, if anything.
    pub menu: Option<Menu>,
    /// Their phone, while it is out, and what is on its radio, which plays on when it is not.
    pub phone: Option<Phone>,
    pub radio: Radio,
    /// Whether buttons held since a menu closed are still to be let go of.
    pub hush: bool,
    /// The training place they are at, and how they get on there.
    pub run: Option<Drill>,
    /// The training places they have been through, a bit for each.
    pub learnt: u16,
    /// Steps since they came in with nothing kept for them that says they have played, until they
    /// are shown the computer: none for one who is not new here, `src/menu.rs`.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub fresh: Option<u32>,
    /// What at home they have used, whose signs are gone.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub used: Used,
    /// Whether what they have on was ever chosen, and is not what their place begins in.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub dressed: bool,
    /// Whether they have been shown the computer and closed it, or found things here by themselves.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub met: bool,
    /// How many times they have done each thing there is a hint for, and what counts soon.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub practice: Practice,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub trying: Trying,
    /// What they kept from before, as it comes into the match.
    #[serde(default)]
    pub own: OwnIn,
    /// Who they are as far as flags and times go, 0 until their first step.
    #[serde(default)]
    pub who: u32,
    /// The race they are in, or the way they mark out for one, and what else they are at
    /// with flags.
    #[serde(default)]
    pub racing: Option<Racing>,
    #[serde(default)]
    pub hand: Hand,
    /// The dots that lead them to a race, if they asked for the way.
    #[serde(default)]
    pub guide: Option<Guide>,
    /// Steps the picture is still white for, and steps a second press still goes home for.
    pub flash: u32,
    pub asks: u32,
}

/// What stays from one evening to the next, each player's own, alone or with friends.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub look: Look,
    /// By their names, as a later game may have more of them.
    #[serde(default)]
    pub learnt: Vec<String>,
    #[serde(default)]
    pub radio: KeptRadio,
    #[serde(default)]
    pub used: Used,
    /// Whether `look` is one they chose. All that was kept before this was asked counts as chosen.
    #[serde(default = "yes")]
    pub dressed: bool,
    /// Whether they have closed the computer that is open for one who is new.
    #[serde(default)]
    pub met: bool,
    /// By which hints are gone. One who played before it was counted begins at none.
    #[serde(default, skip_serializing_if = "is_usual")]
    pub practice: Practice,
}

impl Kept {
    /// Whether it is of one who has found something here, so that they are not new. What a friend
    /// does in a match keeps something for all who are in it, so there may be nothing in it.
    fn is_of_one_who_played(&self) -> bool {
        let dressed = self.dressed && !look::FIRST.contains(&self.look);
        self.met || self.used != Used::default() || dressed || !self.learnt.is_empty() || self.radio != KeptRadio::default()
    }
}

fn yes() -> bool {
    true
}

/// Whether a field is as in a state with nothing in it, and is left out of one that is sent.
pub(crate) fn is_usual<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// The whole state of the game. The town is no part of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    /// Each seat's player, and `None` where no one plays.
    pub seats: Vec<Option<Seat>>,
    /// Each seat's input of the last step.
    pub prev_inputs: Vec<Input>,
    /// The flags that are planted, and the times of every race.
    #[serde(default)]
    pub races: Races,
    /// The round of tag that is on, if one is.
    #[serde(default)]
    pub tag: Option<Round>,
    /// The steps so far, by which clouds, boats and the sea go.
    pub tick: u32,
}

impl Seat {
    fn new(seat: usize, tuning: &Tuning) -> Seat {
        let (pos, heading) = tuning.start.slot(seat);
        let runner = Runner::new(pos, heading);
        Seat {
            gait: Gait::new(&runner, town().place()),
            runner,
            look: look::FIRST[seat % SEATS],
            chosen: look::FIRST[seat % SEATS],
            heading,
            tilt: 0.15,
            view: tuning.view,
            eye: None,
            shows: tuning.show_ledges,
            here: false,
            menu: None,
            phone: None,
            radio: Radio::default(),
            hush: false,
            run: None,
            learnt: 0,
            fresh: (tuning.start == Start::Home && tuning.welcome != Welcome::Never).then_some(0),
            used: Used::default(),
            dressed: false,
            met: false,
            practice: Practice::default(),
            trying: Trying::default(),
            own: OwnIn::default(),
            who: 0,
            racing: None,
            hand: Hand::default(),
            guide: None,
            flash: 0,
            asks: 0,
        }
    }

    /// What is kept for them.
    fn kept(&self) -> Kept {
        let kept = Kept {
            // What a place begins in is not theirs, and is not to be on them in another.
            look: if self.dressed { self.chosen } else { look::FIRST[0] },
            learnt: drill::names(self.learnt),
            radio: self.radio.into(),
            used: self.used,
            dressed: self.dressed,
            met: self.met,
            practice: self.practice,
        };
        Kept { met: kept.is_of_one_who_played(), ..kept }
    }

    /// Has on and knows what was kept for them, with nothing a friend's client made up and no
    /// top of one of `others`' colors.
    fn has(&mut self, kept: &Kept, others: &[Look], welcome: Welcome) {
        if kept.dressed {
            self.chosen = kept.look.mended();
            self.look = self.chosen.apart(others);
            self.dressed = true;
        }
        // What they learnt in the moment before it came stays.
        self.learnt |= drill::learnt(&kept.learnt);
        self.radio = Radio::from(&kept.radio);
        self.used = self.used.or(kept.used);
        self.practice = self.practice.or(kept.practice);
        self.met |= kept.is_of_one_who_played();
        if self.met && welcome == Welcome::New {
            self.is_known();
        }
    }

    /// Is somewhere else at once, facing and looking a way.
    pub fn put(&mut self, at: Vec3, heading: f32) {
        self.runner = Runner::new(at, heading);
        self.gait = Gait::new(&self.runner, self.place());
        (self.heading, self.tilt, self.eye) = (heading, 0.15, None);
    }

    /// What stands round them: the town, or a training place.
    pub fn town(&self) -> &'static Town {
        town_of(self.drill())
    }

    pub fn place(&self) -> runner::Place<'static> {
        place_of(self.drill())
    }

    fn want(&self, input: &Input) -> Want {
        let ahead = Vec2::from_angle(self.heading);
        let go = ahead * -input.axis_y() + ahead.perpendicular() * input.axis_x();
        Want { go: go.normalized(), jump: input.a, drop: input.held(DROP), sprint: input.held(SPRINT) }
    }

    /// The way the view looks, of length 1.
    fn looks(&self) -> Vec3 {
        let (sin, cos) = trig::sin_cos(self.tilt);
        (Vec2::from_angle(self.heading) * cos).at_height(-sin)
    }

    /// Where they see from through their eyes, and look at from behind.
    fn head(&self) -> Vec3 {
        let head = camera::head(&self.runner);
        self.eye.map_or(head, |eye| camera::clear(&self.town().solids, head, eye.at))
    }

    pub fn camera(&self, tuning: &Tuning) -> Camera3 {
        if let Some((camera, _)) = menu::before_the_mirror(self) {
            return camera;
        }
        let (head, looks) = (self.head(), self.looks());
        let eye = match self.view {
            View::Eyes => head,
            View::Behind => {
                let wanted = head - looks * tuning.camera_back + vec3(0.0, 0.0, tuning.camera_up);
                geom::lerp(head, wanted, camera::behind(self.place(), head, wanted))
            }
        };
        Camera3::look(eye, eye + looks * 100.0).angle(tuning.camera_angle + tuning.camera_rush * self.runner.rush)
    }
}

/// Whether one with their feet at `feet` stands between an eye behind a runner and that one's
/// `head`, near enough to the eye to hide what is ahead.
pub fn blocks(camera: &Camera3, head: Vec3, feet: Vec3) -> bool {
    let way = head - camera.from;
    let long = way.length();
    let body = feet + vec3(0.0, 0.0, 9.0) - camera.from;
    let along = body.dot(way) / long;
    // As long as they are not beside the runner, who is seen past them then.
    (-4.0..(long - 5.0).min(24.0)).contains(&along) && (body.ground() - way.ground() * (along / long)).length() < 7.0 && (body - way * (along / long)).length() < 13.0
}

impl World {
    pub fn seat(&self, seat: usize) -> Option<&Seat> {
        self.seats.get(seat)?.as_ref()
    }

    fn comings_and_goings(&mut self, inputs: &[Input; SEATS], events: &mut Vec<Event>) {
        for (seat, input) in inputs.iter().enumerate() {
            let id = seat as u32;
            if input.away && self.seats[seat].is_some() {
                self.seats[seat] = None;
                events.push(Event::Left { seat: id });
            } else if !input.away && self.seats[seat].is_none() {
                self.seats[seat] = Some(Seat::new(seat, &self.tuning));
                // What they hold as they come is not pressed anew.
                self.prev_inputs[seat] = Input { own: None, ..*input };
                events.push(Event::Joined { seat: id });
            }
        }
    }

    /// Opens the scene as an eye at `camera` sees it, for seat `index`, who does not
    /// see their own body in a view through their eyes. It is left open.
    pub fn draw_scene(&self, camera: &Camera3, index: usize, d: &mut DrawList) {
        let own = self.seat(index);
        let drill = own.and_then(Seat::drill);
        let town = town_of(drill);
        let deep = if drill.is_none() { underground::depth(camera.from) } else { 0.0 };
        underground::light(d, camera, self.tuning.bg_color, deep, &self.tuning.light);
        town.draw(d, camera.from, self.tick);
        match drill {
            Some(at) => drill::draw(d, at, own.and_then(|own| own.run.as_ref()), self.tick),
            None => {
                if deep < 1.0 {
                    dress::draw_far(d, self.tick);
                    home::draw(d, camera.from, self.tick);
                    taghouse::draw(d, camera.from);
                }
                underground::draw(d, camera.from, (camera.at - camera.from).ground().normalized());
                flags::draw(d, self, index, camera.from);
                guide::draw(d, self, index, camera.from);
                tag_seen::draw(d, self, index, camera.from);
            }
        }
        for (other, player) in self.seats.iter().enumerate() {
            let Some(player) = player else {
                continue;
            };
            if other != index && !player.here || player.drill() != drill {
                continue;
            }
            // One at the mirror turns before their own eyes, and stands still for all others.
            if let Some((_, turn)) = menu::before_the_mirror(player).filter(|_| other == index) {
                let (mut runner, mut gait) = (player.runner.clone(), player.gait.clone());
                (runner.heading, gait.facing) = (turn, turn);
                gait.shown = menu::held_before_the_mirror(player, &gait.shown);
                figure::draw(d, &runner, &gait, &player.look, other);
                continue;
            }
            // Nor does a friend stand between them and the eye that looks out of it.
            let near = (player.runner.pos + vec3(0.0, 0.0, 8.0) - camera.from).length() < 17.0;
            if near && other != index && own.is_some_and(|own| menu::before_the_mirror(own).is_some()) {
                continue;
            }
            // Nor one who runs right behind them, whose back would be all that they see.
            if other != index && own.is_some_and(|own| own.view == View::Behind && blocks(camera, own.head(), player.runner.pos)) {
                continue;
            }
            if other == index && player.view == View::Eyes {
                figure::arms(d, &player.runner, &player.gait, &player.look, other, (camera::head(&player.runner), player.head()));
            } else {
                figure::draw(d, &player.runner, &player.gait, &player.look, other);
            }
        }
    }
}

impl Game for World {
    const NAME: &'static str = "parkour";
    const TITLE: &'static str = "Parkour";
    const ICON: Option<&'static [u8]> = Some(include_bytes!("../icon.png"));

    /// Its own phone, with best times beside it.
    const MENU: MenuLook = esc_menu::LOOK;

    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;
    /// The window draws the scene on the GPU, at its own size (the engine's A192).
    const GPU_SCENE: bool = true;
    /// Soft shadows, dark corners and thrown light, `[light]` (its A227).
    const SOFT_LIGHT: bool = true;
    /// The mouse turns the view.
    const LOOK: bool = true;
    /// Not by touch, on the owner's word: `docs/touch.md`.
    const TOUCH: Touch = Touch::KeysOrPad;

    const PLAYERS: u32 = SEATS as u32;
    /// Each player's own moves answer at once (the engine's A128).
    const NETCODE: Netcode = Netcode::Rollback;
    /// A friend may come into a match that is on.
    const JOIN_RUNNING: Joining = Joining::Friends;
    /// A sound in the island carries 35 meters.
    const HEARING: f32 = sound::HEARING;
    /// What one has on and has learnt is each player's own, and goes with them into every match
    /// (the engine's A204).
    const OWN_SAVES: bool = true;
    /// And a group of friends may have worlds that keep the flags they plant, their times and
    /// their best runs (the engine's A191 and A209). A match without one is as it was.
    const SHARED_WORLDS: u32 = 3;

    /// New ones go at the end: a replay has them by their place.
    const ACTIONS: &'static [Action] = &[
        drop_action(cfg!(target_arch = "wasm32")),
        Action::new("ledges", "Show ledges").key(Bind::Tab).pad(Bind::PadNorth),
        Action::new("view", "Change the view").key(Bind::V).pad(Bind::PadRB),
        Action::new("sprint", "Sprint").key(Bind::Shift).pad(Bind::PadRT),
        Action::new("use", "Use what is here, or race").key(Bind::E).pad(Bind::PadWest),
        Action::new("home", "Go home").key(Bind::H).pad(Bind::PadLB),
        Action::new("phone", "Phone: radio, races and tag").key(Bind::I).pad(Bind::PadLT),
        Action::new("flag", "Plant a flag").key(Bind::F).pad(Bind::PadRightStick),
    ];

    /// Every file in `assets/`, by its path from that folder. A test fails on a
    /// file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile { name: "bird_song_1.wav", bytes: include_bytes!("../assets/bird_song_1.wav") },
        AssetFile { name: "bird_song_2.wav", bytes: include_bytes!("../assets/bird_song_2.wav") },
        AssetFile { name: "bird_song_3.wav", bytes: include_bytes!("../assets/bird_song_3.wav") },
        AssetFile { name: "bird_song_4.wav", bytes: include_bytes!("../assets/bird_song_4.wav") },
        AssetFile { name: "catch.wav", bytes: include_bytes!("../assets/catch.wav") },
        AssetFile { name: "details.mesh", bytes: include_bytes!("../assets/details.mesh") },
        AssetFile { name: "gull.wav", bytes: include_bytes!("../assets/gull.wav") },
        AssetFile { name: "palette.txt", bytes: include_bytes!("../assets/palette.txt") },
        AssetFile { name: "people.mesh", bytes: include_bytes!("../assets/people.mesh") },
        AssetFile { name: "leap.wav", bytes: include_bytes!("../assets/leap.wav") },
        AssetFile { name: "radio_ambient.wav", bytes: include_bytes!("../assets/radio_ambient.wav") },
        AssetFile { name: "radio_cafe.wav", bytes: include_bytes!("../assets/radio_cafe.wav") },
        AssetFile { name: "radio_chip.wav", bytes: include_bytes!("../assets/radio_chip.wav") },
        AssetFile { name: "radio_funk.wav", bytes: include_bytes!("../assets/radio_funk.wav") },
        AssetFile { name: "radio_jungle.wav", bytes: include_bytes!("../assets/radio_jungle.wav") },
        AssetFile { name: "radio_lofi.wav", bytes: include_bytes!("../assets/radio_lofi.wav") },
        AssetFile { name: "radio_night.wav", bytes: include_bytes!("../assets/radio_night.wav") },
        AssetFile { name: "get_up.wav", bytes: include_bytes!("../assets/get_up.wav") },
        AssetFile { name: "jump_1.wav", bytes: include_bytes!("../assets/jump_1.wav") },
        AssetFile { name: "jump_2.wav", bytes: include_bytes!("../assets/jump_2.wav") },
        AssetFile { name: "jump_3.wav", bytes: include_bytes!("../assets/jump_3.wav") },
        AssetFile { name: "kick.wav", bytes: include_bytes!("../assets/kick.wav") },
        AssetFile { name: "land_1.wav", bytes: include_bytes!("../assets/land_1.wav") },
        AssetFile { name: "land_2.wav", bytes: include_bytes!("../assets/land_2.wav") },
        AssetFile { name: "land_deep_1.wav", bytes: include_bytes!("../assets/land_deep_1.wav") },
        AssetFile { name: "land_deep_2.wav", bytes: include_bytes!("../assets/land_deep_2.wav") },
        AssetFile { name: "land_heavy.wav", bytes: include_bytes!("../assets/land_heavy.wav") },
        AssetFile { name: "on_wall.wav", bytes: include_bytes!("../assets/on_wall.wav") },
        AssetFile { name: "tumble.wav", bytes: include_bytes!("../assets/tumble.wav") },
        AssetFile { name: "roll.wav", bytes: include_bytes!("../assets/roll.wav") },
        AssetFile { name: "sea.wav", bytes: include_bytes!("../assets/sea.wav") },
        AssetFile { name: "slide_in.wav", bytes: include_bytes!("../assets/slide_in.wav") },
        AssetFile { name: "splash.wav", bytes: include_bytes!("../assets/splash.wav") },
        AssetFile { name: "step_soft_1.wav", bytes: include_bytes!("../assets/step_soft_1.wav") },
        AssetFile { name: "step_soft_2.wav", bytes: include_bytes!("../assets/step_soft_2.wav") },
        AssetFile { name: "step_soft_3.wav", bytes: include_bytes!("../assets/step_soft_3.wav") },
        AssetFile { name: "step_soft_4.wav", bytes: include_bytes!("../assets/step_soft_4.wav") },
        AssetFile { name: "step_deep_1.wav", bytes: include_bytes!("../assets/step_deep_1.wav") },
        AssetFile { name: "step_deep_2.wav", bytes: include_bytes!("../assets/step_deep_2.wav") },
        AssetFile { name: "step_deep_3.wav", bytes: include_bytes!("../assets/step_deep_3.wav") },
        AssetFile { name: "step_deep_4.wav", bytes: include_bytes!("../assets/step_deep_4.wav") },
        AssetFile { name: "step_water_1.wav", bytes: include_bytes!("../assets/step_water_1.wav") },
        AssetFile { name: "step_water_2.wav", bytes: include_bytes!("../assets/step_water_2.wav") },
        AssetFile { name: "step_water_3.wav", bytes: include_bytes!("../assets/step_water_3.wav") },
        AssetFile { name: "step_water_4.wav", bytes: include_bytes!("../assets/step_water_4.wav") },
        AssetFile { name: "under_bar.wav", bytes: include_bytes!("../assets/under_bar.wav") },
        AssetFile { name: "vault.wav", bytes: include_bytes!("../assets/vault.wav") },
        AssetFile { name: "wind.wav", bytes: include_bytes!("../assets/wind.wav") },
        AssetFile { name: "sounds.toml", bytes: include_bytes!("../assets/sounds.toml") },
        AssetFile { name: "surfaces.txt", bytes: include_bytes!("../assets/surfaces.txt") },
        AssetFile { name: "town.mesh", bytes: include_bytes!("../assets/town.mesh") },
        AssetFile { name: "tunnels.mesh", bytes: include_bytes!("../assets/tunnels.mesh") },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        older::usual();
        World {
            rng: Rng::new(seed),
            seats: (0..SEATS).map(|seat| Some(Seat::new(seat, &tuning))).collect(),
            prev_inputs: vec![Input::NONE; SEATS],
            races: Races::default(),
            tag: None,
            tick: 0,
            tuning,
        }
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        let mut inputs = [Input::NONE; SEATS];
        inputs[0] = *input;
        self.step_players(&inputs, events);
    }

    /// Every seat alike. No runner's step reads another's, so their order does not
    /// matter. Who touches whom in a round of tag is asked after all of them.
    fn step_players(&mut self, inputs: &[Input], events: &mut Vec<Event>) {
        let inputs: [Input; SEATS] =
            std::array::from_fn(|seat| inputs.get(seat).copied().unwrap_or(Input::AWAY));
        self.tick = self.tick.wrapping_add(1);
        let (before, mut asked) = (events.len(), Vec::new());
        self.comings_and_goings(&inputs, events);
        self.who_is_who(&inputs);
        self.races.step(self.tick);
        let mut did = Vec::new();
        for (index, input) in inputs.iter().enumerate() {
            let pressed = input.newly_pressed(&self.prev_inputs[index]);
            self.prev_inputs[index] = Input { own: None, ..*input };
            let others = self.others(index);
            let has_phone = self.seat(index).is_some_and(|seat| seat.phone.is_some());
            let friends = if has_phone { self.would_play(index).len().saturating_sub(1) } else { 0 };
            let Some(seat) = &mut self.seats[index] else {
                continue;
            };
            let (id, from) = (index as u32, events.len());
            seat.flash = seat.flash.saturating_sub(1);
            if let Some(Ok(kept)) = seat.own.take(input).map(|save| save.read::<Kept>()) {
                seat.has(&kept, &others, self.tuning.welcome);
            }
            let phone = seat.phones(index, input, &pressed, &Sees { races: &self.races, tag: self.tag.as_ref(), friends }, &mut asked, events);
            if seat.menu.is_none() && !phone {
                let speed = self.tuning.look_speed;
                seat.heading = wrapped(seat.heading + f32::from(input.look.0) * speed);
                seat.tilt = (seat.tilt + f32::from(input.look.1) * speed).clamp(TILT.0, TILT.1);
                if pressed.held(LEDGES) && seat.may_forbid(&self.races).is_none() {
                    seat.shows = !seat.shows;
                    seat.practises(id, Skill::Ledges, &self.tuning.hints, events);
                }
                if pressed.held(VIEW) {
                    seat.practises(id, Skill::View, &self.tuning.hints, events);
                    seat.view = if seat.view == View::Eyes { View::Behind } else { View::Eyes };
                }
            }
            if !phone {
                if seat.menu.is_none() {
                    seat.flags(index, &pressed, &self.tuning.moves, &mut self.races, self.tick, events);
                }
                seat.chooses(index, input, &pressed, &others, &self.tuning.hints, events);
            }
            for skill in hints::used(&events[from..]) {
                seat.practises(id, skill, &self.tuning.hints, events);
            }
            // One in a menu, or with the phone out, stands, and what is held as it closes is no press for a move.
            let mut want = if seat.menu.is_some() || seat.phone.is_some() { Want::default() } else { seat.want(input) };
            seat.hush &= want.jump || want.drop || want.sprint;
            if seat.hush {
                want = Want { go: want.go, ..Want::default() };
            }
            want = seat.on_hold(want);
            // The one who is it in a round of tag stands at first, and is faster then, but not in a
            // race they left it for.
            let round = self.tag.as_ref().filter(|_| seat.racing.is_none() && seat.run.is_none());
            if round.is_some_and(|round| round.holds(index)) {
                want = Want::default();
            }
            let faster = round.and_then(|round| round.moves(index, &self.tuning.moves));
            if !seat.here && want != Want::default() {
                // Friends see them from here on, and no two of them in tops of one color.
                seat.here = true;
                seat.look = seat.look.apart(&others);
            }
            let (place, was) = (seat.place(), Was::of(&seat.runner));
            seat.runner.step(place, faster.as_ref().unwrap_or(&self.tuning.moves), want, &mut did);
            let went = did.clone();
            seat.counts(id, &was, want, &went, &self.tuning.hints, events);
            let at = seat.sounds_from();
            events.extend(did.drain(..).map(|did| match did {
                Did::Jumped => Event::Jumped { seat: id, at },
                Did::Landed { speed } => Event::Landed { seat: id, at, speed, on: seat.treads() },
                Did::Caught { ledge } => Event::Caught { seat: id, at, ledge },
                Did::Climbed { ledge } => Event::Climbed { seat: id, at, ledge },
                Did::Hopped => Event::Hopped { seat: id, at },
                Did::Leapt => Event::Leapt { seat: id, at },
                Did::Dropped => Event::Dropped { seat: id, at },
                Did::Vaulted => Event::Vaulted { seat: id, at },
                Did::WallRan { up } => Event::WallRan { seat: id, at, up },
                Did::Kicked => Event::Kicked { seat: id, at },
                Did::Swung { bar } => Event::Swung { seat: id, at, bar },
                Did::Flew => Event::Flew { seat: id, at },
                Did::Slid => Event::Slid { seat: id, at },
                Did::Rolled => Event::Rolled { seat: id, at },
                Did::Fell => Event::Fell { seat: id, at },
                Did::GotUp => Event::GotUp { seat: id, at },
                Did::Dived => Event::Dived { seat: id, at },
                Did::WentUnder => Event::WentUnder { seat: id, at },
            }));
            if seat.run.is_none() && underground::is_lost(seat.runner.pos, FALLEN) {
                let (pos, heading) = self.tuning.start.slot(index);
                seat.put(pos, heading);
                seat.no_race();
                events.push(Event::Returned { seat: id });
            }
            seat.races(index, want, &self.tuning.moves, &mut self.races, self.tick, events);
            seat.follows(index, &self.races, events);
            seat.drills(index, &went, events);
            let foot = seat.gait.foot();
            seat.gait.style = seat.look.style();
            seat.gait.step(&seat.runner, seat.place());
            seat.eye = Some(Eye::step(seat.eye, &seat.runner, seat.place(), &self.tuning));
            // Friends hear no one they do not see, and a landing is heard as one.
            let landed = went.iter().any(|did| matches!(did, Did::Landed { .. }));
            if seat.here && !landed && seat.gait.foot() != foot && seat.gait.runs() {
                let on = if seat.runner.mode == Mode::Ground { seat.treads() } else { Ground::Hard };
                events.push(Event::Stepped { seat: id, at: seat.sounds_from(), on });
            }
        }
        let home: Vec<usize> = events[before..].iter().filter_map(|event| if let Event::WentHome { seat } = event { Some(*seat as usize) } else { None }).collect();
        self.tags(&asked, &home, events);
    }

    fn sound(event: &Event) -> Option<&'static str> {
        sound::of(event, 0)
    }

    fn sound_seat(event: &Event, seat: u32) -> Option<&'static str> {
        sound::of(event, seat)
    }

    fn sound_place(event: &Event) -> Option<[f32; 3]> {
        sound::place(event)
    }

    fn listener(&self, seat: u32) -> Option<Listener> {
        self.hears(seat)
    }

    fn voices(&self, seat: u32, voices: &mut Voices) {
        self.sounds_on(seat, voices);
    }

    fn draw(&self, d: &mut DrawList) {
        self.draw_seat(0, d);
    }

    fn draw_seat(&self, seat: u32, d: &mut DrawList) {
        let index = seat as usize;
        let (camera, own) = match self.seat(index) {
            Some(own) => (own.camera(&self.tuning), Some(own)),
            None => (Seat::new(index, &self.tuning).camera(&self.tuning), None),
        };
        self.draw_scene(&camera, index, d);
        if let Some(own) = own.filter(|own| own.shows && own.menu.is_none()) {
            marks::draw(d, own.town(), own.runner.pos, own.runner.ledge());
        }
        d.end_scene();

        if let Some(own) = own {
            if own.flash > 0 {
                let white = 255 * own.flash / FLASH;
                d.rect(canvas_rect(CANVAS_SIZE), Color::rgba(255, 250, 238, white.min(255) as u8)).tag("flash", 0);
            }
            match own.menu {
                Some(_) => menu::draw(self, index, d),
                None => {
                    menu::told(own, &camera, self.tick, d);
                    if own.phone.is_none() {
                        flags::told(self, index, &camera, d);
                        guide::told(self, index, &camera, d);
                        tag_seen::told(self, index, &camera, d);
                    }
                }
            }
            phone::draw(self, index, d);
            BAR.draw(&self.hints(index), d);
            if own.shows && own.menu.is_none() {
                let town = own.town();
                marks::key(d);
                let said = format!("{} LEDGES FOUND", town.ledges.len());
                d.text(vec2(8.0, 8.0), &said, HUD_INK).tag("hud", 0);
            }
        }
    }

    fn draw_menu(&self, seat: u32, menu: &MenuView, d: &mut DrawList) {
        esc_menu::draw(self, seat as usize, menu, d);
    }

    /// The launcher's time played leaves out a menu of one's own, the computer or the mirror, and
    /// goes on for the others. The phone is play. `docs/home.md`, "The menus".
    fn in_play(&self, seat: u32) -> bool {
        self.seat(seat as usize).is_some_and(|own| own.menu.is_none())
    }

    fn saves(event: &Event) -> bool {
        let own = matches!(event, Event::Dressed { .. } | Event::Learned { .. } | Event::Tuned { .. } | Event::Welcomed { .. } | Event::Opened { first: true, .. } | Event::Practised { .. } | Event::HintsBack { .. });
        own || matches!(event, Event::RacePlanted { .. } | Event::GroundRuled { .. } | Event::FlagsUp { .. } | Event::Raced { .. })
    }

    /// The first player's, who is the one who plays alone.
    fn save(&self) -> Option<Save> {
        self.own_save(0)
    }

    fn own_save(&self, seat: u32) -> Option<Save> {
        self.seat(seat as usize).map(|seat| Save::of(&seat.kept()))
    }

    /// The races, which are the world's: what its players have on goes with them.
    fn world_save(&self) -> Option<Save> {
        Some(Save::of(&self.races.kept()))
    }

    fn summary(&self) -> Option<String> {
        Some(self.races.summary())
    }

    /// Of two devices' the newer look and radio, and what was learnt, used and practised on either.
    fn own_of_two(newer: &Save, older: &Save) -> Save {
        let (Ok(newer), Ok(older)) = (newer.read::<Kept>(), older.read::<Kept>()) else {
            return newer.clone();
        };
        let learnt = drill::learnt(&newer.learnt) | drill::learnt(&older.learnt);
        // What no one chose on a new device is not in place of what they did on the other.
        let look = if newer.dressed { newer.look } else { older.look };
        let radio = if newer.radio == KeptRadio::default() { older.radio } else { newer.radio };
        Save::of(&Kept { look, learnt: drill::names(learnt), radio, used: newer.used.or(older.used), dressed: newer.dressed || older.dressed, met: newer.met || older.met, practice: newer.practice.or(older.practice) })
    }

    /// From a shared world's save or a player's own. A world was made with the tuning of its
    /// day, and is played by the moves and the view of the game as it is now.
    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        if let Ok(kept) = save.read::<KeptRaces>() {
            let mut world = World::new(seed, Tuning::default());
            world.races = Races::from_kept(kept, &world.tuning.moves);
            world.races.check()?;
            return Ok(world);
        }
        let kept: Kept = save.read()?;
        let mut world = World::new(seed, tuning);
        if let Some(seat) = &mut world.seats[0] {
            seat.has(&kept, &[], world.tuning.welcome);
        }
        Ok(world)
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    /// Every runner is somewhere, holds a ledge the town has and hangs right under
    /// it, and has their body in nothing.
    fn check_invariants(&self) -> Result<(), String> {
        self.races.check()?;
        if let Some(round) = &self.tag {
            round.check(&self.seats)?;
        }
        for (index, seat) in self.seats.iter().enumerate() {
            let Some(seat) = seat else {
                continue;
            };
            let town = seat.town();
            if !(seat.look.is_whole() && seat.chosen.is_whole()) {
                return Err(format!("player {index} has something on that there is not: {:?}", seat.look));
            }
            if seat.here && seat.look.is_as(&self.others(index)) {
                return Err(format!("player {index} has a top of a friend's color: {:?}", seat.look));
            }
            if let Some(run) = &seat.run {
                run.lessons.check(run.lesson())?;
            }
            if seat.menu.as_ref().is_some_and(|menu| seat.run.is_some() || menu.row > 64) {
                return Err(format!("player {index} is in a menu they cannot be in: {:?}", seat.menu));
            }
            if !seat.radio.is_whole() || seat.phone.is_some() && seat.menu.is_some() {
                return Err(format!("player {index} has a radio there is not, {:?}, or a phone out in a menu", seat.radio));
            }
            if seat.guide.as_ref().is_some_and(|guide| guide.at as usize >= guide.dots.len()) {
                return Err(format!("player {index} is past the last of the dots"));
            }
            let runner = &seat.runner;
            let (pos, vel) = (runner.pos, runner.vel);
            if !(pos.is_finite() && vel.is_finite()) {
                return Err(format!("runner {index} is at {pos:?} going {vel:?}"));
            }
            if let Some(ledge) = runner.ledge()
                && town.ledges.get(ledge).is_none()
            {
                return Err(format!("runner {index} holds ledge {ledge} of {}", town.ledges.len()));
            }
            if let Mode::Swing { bar, along, angle, speed, .. } = runner.mode {
                let bar = (town.ledges.bars().get(bar as usize)).ok_or_else(|| format!("runner {index} holds no bar"))?;
                if !(0.0..=bar.length).contains(&along) || angle.abs() > 1.6 || !speed.is_finite() {
                    return Err(format!("runner {index} swings from no place of a bar: {:?}", runner.mode));
                }
            }
            if let Mode::Hang { ledge, along, round } = runner.mode {
                let (p, out) = runner::hold(&town.ledges, ledge, along, round)
                    .ok_or_else(|| format!("runner {index} hangs from no place of ledge {ledge}"))?;
                let apart = (runner::RUNNER.feet(p, out) - pos).length();
                if apart > 0.05 {
                    return Err(format!("runner {index} hangs {apart} units from where ledge {ledge} has them"));
                }
            }
            // A way over an edge passes nearer to it than a body stands.
            if !matches!(runner.mode, Mode::Way { .. } | Mode::Vault { .. } | Mode::Down { .. }) {
                let mut slim = *runner.body();
                slim.radius *= 0.6;
                if !town.solids.fits(&slim, pos) {
                    return Err(format!("runner {index} is in something at {pos:?}, {:?}", runner.mode));
                }
            }
        }
        Ok(())
    }

    /// Hanging, on a roof, round a corner of a ledge, over something, on a wall and
    /// under a bar.
    fn goals(&self, goals: &mut Goals) {
        let Some(seat) = self.seat(0) else {
            return;
        };
        let runner = &seat.runner;
        goals.reach("hanging", matches!(runner.mode, Mode::Hang { .. }));
        goals.reach("round_a_corner", matches!(runner.mode, Mode::Hang { round, .. } if round != 0.0));
        goals.reach("over_something_low", matches!(runner.mode, Mode::Vault { .. }));
        goals.reach("along_a_wall", matches!(runner.mode, Mode::Wall { side, .. } if side != 0.0));
        goals.reach("up_a_wall", matches!(runner.mode, Mode::Wall { side: 0.0, .. }));
        goals.reach("under_a_bar", matches!(runner.mode, Mode::Swing { .. }));
        goals.reach("at_a_sprint", runner.mode == Mode::Ground && runner.rush > 0.9);
        goals.reach("in_a_slide", matches!(runner.mode, Mode::Slide { .. }));
        goals.reach("in_a_roll", matches!(runner.mode, Mode::Roll { .. }));
        goals.reach("in_a_dive", matches!(runner.mode, Mode::Dive { .. }));
        goals.reach("on_their_front", matches!(runner.mode, Mode::Crawl { .. }));
        goals.reach("under_and_through", matches!(runner.mode, Mode::Under { .. }));
        goals.reach("down", matches!(runner.mode, Mode::Down { .. }));
        goals.reach("on_a_roof", seat.run.is_none() && runner.mode == Mode::Ground && runner.pos.z > 60.0);
        let at = |thing| seat.menu.as_ref().is_some_and(|menu| menu.thing == thing);
        goals.reach("at_the_mirror", at(home::Thing::Mirror));
        goals.reach("at_the_computer", at(home::Thing::Computer));
        goals.reach("met_as_one_who_is_new", seat.menu.as_ref().is_some_and(|menu| menu.greets));
        goals.reach("with_the_phone_out", seat.phone.is_some());
        goals.reach("in_a_race", seat.racing.as_ref().is_some_and(|racing| racing.course.is_some() && racing.since.is_some()));
        goals.reach("led_to_a_race", seat.guide.as_ref().is_some_and(|guide| guide.at > 0));
        goals.reach("with_a_race_planted", !self.races.planted.is_empty());
        goals.reach("by_a_middle_flag", seat.racing.as_ref().is_some_and(|racing| racing.been != 0));
        goals.reach("with_a_middle_flag_planted", self.races.planted.iter().any(|race| !race.rules.by.is_empty()));
        goals.reach("with_a_time", !self.races.boards.is_empty() || self.races.planted.iter().any(|race| !race.runs.is_empty()));
        let tag = self.tag.as_ref();
        goals.reach("in_a_round_of_tag", tag.is_some_and(|round| round.on() && round.plays(0)));
        goals.reach("it", tag.is_some_and(|round| round.is_it(0) && round.counts()));
        goals.reach("a_touch_passed_it_on", tag.is_some_and(|round| round.news.iter().any(|news| news.what == tag::What::Tagged)));
        goals.reach("a_round_of_tag_over", tag.is_some_and(|round| !round.on()));
        goals.reach("with_the_radio_on", seat.radio.station().is_some());
        goals.reach("in_a_training_place", seat.run.is_some());
        goals.reach("further_in_a_training_place", seat.run.as_ref().is_some_and(|run| run.at() > 0));
    }

    /// A stretch of running at things, with a jump, a drop and a look round, or a step in a
    /// menu that is open.
    fn next_move(&self, rng: &mut Rng) -> Option<Move> {
        let seat = self.seat(0)?;
        let is_script = |script: &str| {
            let script = Script::parse_for::<World>(script).unwrap_or_else(|error| panic!("a move is a script: {error:?}"));
            Some(Move::new(script))
        };
        if seat.menu.is_some() {
            let press = ["up", "down", "down", "left", "right", "right", "a", "use"];
            return is_script(&format!("{}:{} wait:2", press[rng.index(press.len())], rng.range_i32(1, 30)));
        }
        if let Some(phone) = &seat.phone {
            // A round of tag, or into one, or out of it now and then.
            let plays = self.tag.as_ref().is_some_and(|round| round.on() && round.plays(0));
            if phone.page == Page::Tag && rng.chance(if plays { 0.1 } else { 0.5 }) {
                return is_script(if plays { "a:2 wait:2 a:2 wait:2" } else { "a:2 wait:2" });
            }
            let press = ["up", "down", "down", "left", "right", "phone", "a", "ledges"];
            return is_script(&format!("{}:{} wait:2", press[rng.index(press.len())], rng.range_i32(1, 30)));
        }
        if rng.chance(0.02) {
            return is_script("phone:2 wait:2");
        }
        if self.tag.is_none() && rng.chance(0.02) {
            return is_script("phone:2 wait:2 ledges:2 wait:2 ledges:2 wait:2 a:2 wait:2");
        }
        // In a round of tag, at whoever is to be touched or touches, more often than out of it.
        if let Some(way) = self.tag.as_ref().and_then(|round| round.toward(0, &self.seats)).filter(|_| rng.chance(0.85)) {
            let turn = (wrapped(way.angle() - seat.heading) / self.tuning.look_speed.max(0.001)) as i32;
            let press = ["up", "up+sprint"][rng.index(2)];
            return is_script(&format!("~{turn},0 {press}:{} up+a:3 {press}:{}", rng.range_i32(4, 30), rng.range_i32(2, 30)));
        }
        if seat.near().is_some() && rng.chance(0.5) {
            return is_script("use:2 wait:2");
        }
        if rng.chance(0.06) || seat.racing.is_some() && rng.chance(0.06) {
            return is_script("flag:2 wait:2");
        }
        if seat.racing.as_ref().is_some_and(|racing| racing.course.is_none()) && rng.chance(0.08) {
            return is_script("use:2 wait:2");
        }
        if seat.may_forbid(&self.races).is_some() && rng.chance(0.2) {
            return is_script("ledges:2 wait:2");
        }
        if seat.race_here(&self.races).is_some() && rng.chance(0.15) {
            return is_script("use:2 wait:2");
        }
        if rng.chance(0.02) {
            return is_script("home:2 wait:6 home:2 wait:2");
        }
        let held = [
            "up", "up", "up", "up+a", "up+a", "up+left", "up+right", "left", "right", "down", "a", "left+a",
            "right+a", "down+a", "drop", "up+drop", "up+sprint", "up+sprint", "up+sprint+a", "up+sprint+drop",
        ];
        let turn = if rng.chance(0.4) { format!("~{},0 ", rng.range_i32(-900, 900)) } else { String::new() };
        let script = if rng.chance(0.2) {
            // A jump, and head first or feet first out of it, and a roll in time or not.
            let press = ["sprint", "sprint", "drop"][rng.index(3)];
            let (after, roll) = (rng.range_i32(6, 24), rng.range_i32(2, 40));
            format!("{turn}up:{} up+a:3 up:{after} up+{press}:3 up:{roll} up+drop:3 up:20 wait", rng.range_i32(10, 40))
        } else {
            format!("{turn}{}:{} wait", held[rng.index(held.len())], rng.range_i32(2, 70))
        };
        is_script(&script)
    }
}
