//! The game. So far it is its moves and places to do them in: an island made by code
//! whose ledges and bars are found from its shape, and up to four runners who climb,
//! vault, run on walls and swing over it together. `docs/ledges.md` and
//! `docs/moves.md` are the design.
//!
//! Its tuning is `tuning.toml`, its asset files go in `assets/`, and its tests are
//! in `tests/`. `cargo sim` runs it headless; `cargo play` opens its window.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use areas::Area;
use gait::Gait;
use runner::{Did, Mode, Moves, Runner, Want, wrapped};
use town::{Town, town};

pub mod areas;
pub mod bar;
pub mod build;
pub mod details;
pub mod dive;
pub mod dress;
pub mod fall;
pub mod figure;
pub mod gait;
pub mod geom;
pub mod home;
pub mod ledge;
pub mod marks;
pub mod people;
pub mod pose;
pub mod pose_dive;
pub mod pose_low;
pub mod runner;
pub mod shapes;
pub mod slide;
pub mod town;
pub mod under;
pub mod vault;
pub mod wall;

/// The canvas, in pixels.
pub const CANVAS_SIZE: (u32, u32) = (640, 360);

/// The most players of a match.
pub const SEATS: usize = 4;

/// The way toward the sun, its length the steps it lifts what faces it.
pub const LIGHT: Vec3 = vec3(-0.55, 0.75, 0.95);
/// The color of the light and of the shade.
pub const TINT: (Color, Color) = (Color::rgba(255, 214, 150, 44), Color::rgba(70, 84, 160, 64));
/// Where the haze begins and where it hides all, in units.
const HAZE: (f32, f32) = (320.0, town::SEEN);
/// How far round the view the shadows reach, in units.
const SHADOW_REACH: f32 = 200.0;
/// How far up and down the view tilts, in radians.
const TILT: (f32, f32) = (-1.2, 1.2);
/// A runner this far down has left the town.
const FALLEN: f32 = -120.0;

const HUD_INK: Color = Color::hex(0xff_f4_d8);
const BAR: HintBar = HintBar { actions: World::ACTIONS, ..HintBar::new(Rect::new(0.0, 349.0, 640.0, 11.0)) };

pub const DROP: Act = Act::of(World::ACTIONS, "drop");
pub const LEDGES: Act = Act::of(World::ACTIONS, "ledges");
pub const VIEW: Act = Act::of(World::ACTIONS, "view");
pub const SPRINT: Act = Act::of(World::ACTIONS, "sprint");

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
}

impl Start {
    /// Every start, by its name in `tuning.toml`.
    pub const ALL: [(&'static str, Start); 16] = [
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
        })
    }

    /// A seat's place: on the ground or a roof, and the way it faces.
    pub fn slot(self, seat: usize) -> (Vec3, f32) {
        let town = town();
        if self == Start::Home {
            return home::slot(seat);
        }
        let aside = (seat as f32 - 1.5) * 9.0;
        if let Some(area) = self.area() {
            // Side by side, and all looking the same way.
            let (from, to) = area.start();
            let way = (to - from).normalized();
            let at = area.at() + from + way.perpendicular() * aside;
            let floor = town.solids.floor(at.at_height(20.0), 40.0).expect("an area's start is on the ground");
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

/// The numbers a person tunes while watching. `tuning.toml` is the only place the
/// values live, and says what each does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub bg_color: Color,
    pub start: Start,
    pub view: View,
    pub show_ledges: bool,
    pub camera_back: f32,
    pub camera_up: f32,
    pub camera_angle: f32,
    pub camera_rush: f32,
    pub look_speed: f32,
    pub moves: Moves,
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
/// number of one of the town's.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Jumped { seat: u32 },
    Landed { seat: u32, speed: f32 },
    Caught { seat: u32, ledge: u32 },
    Climbed { seat: u32, ledge: u32 },
    Hopped { seat: u32 },
    Leapt { seat: u32 },
    Dropped { seat: u32 },
    Vaulted { seat: u32 },
    WallRan { seat: u32, up: bool },
    Kicked { seat: u32 },
    Swung { seat: u32, bar: u32 },
    Flew { seat: u32 },
    Slid { seat: u32 },
    Rolled { seat: u32 },
    /// Too hard a fall: they are down.
    Fell { seat: u32 },
    GotUp { seat: u32 },
    Dived { seat: u32 },
    WentUnder { seat: u32 },
    /// They fell out of the town and are back at the start.
    Returned { seat: u32 },
    Joined { seat: u32 },
    Left { seat: u32 },
}

/// A player in the match.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seat {
    pub runner: Runner,
    /// How its body is held, which is only seen.
    pub gait: Gait,
    /// The way the view faces, and how far it tilts down.
    pub heading: f32,
    pub tilt: f32,
    pub view: View,
    pub shows: bool,
    /// Whether they have touched a button: until then friends do not see them.
    pub here: bool,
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
            heading,
            tilt: 0.15,
            view: tuning.view,
            shows: tuning.show_ledges,
            here: false,
        }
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

    fn head(&self) -> Vec3 {
        self.runner.shown() + vec3(0.0, 0.0, 13.0 - 6.5 * self.runner.low)
    }

    pub fn camera(&self, town: &Town, tuning: &Tuning) -> Camera3 {
        let (head, looks) = (self.head(), self.looks());
        let eye = match self.view {
            View::Eyes => head,
            View::Behind => {
                let wanted = head - looks * tuning.camera_back + vec3(0.0, 0.0, tuning.camera_up);
                let share = (town.solids.ray(head, wanted)).map_or(1.0, |hit| (hit.share * 0.88).max(0.08));
                geom::lerp(head, wanted, share)
            }
        };
        Camera3::look(eye, eye + looks * 100.0).angle(tuning.camera_angle + tuning.camera_rush * self.runner.rush)
    }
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
                self.prev_inputs[seat] = *input;
                events.push(Event::Joined { seat: id });
            }
        }
    }

    /// Opens the scene as an eye at `camera` sees it, for seat `index`, who does not
    /// see their own body in a view through their eyes. It is left open.
    pub fn draw_scene(&self, camera: &Camera3, index: usize, d: &mut DrawList) {
        let town = town();
        let horizon = self.tuning.bg_color;
        d.clear(horizon);
        d.scene(*camera)
            .light(LIGHT)
            .soft()
            .tint(TINT.0, TINT.1)
            .haze(horizon, HAZE.0, HAZE.1)
            .sky(Color::hex(0x6f_a8_dc), horizon)
            .shadows(SHADOW_REACH);
        town.draw(d, camera.from, self.tick);
        dress::draw_far(d, self.tick);
        home::draw(d, camera.from, self.tick);
        for (other, player) in self.seats.iter().enumerate() {
            let Some(player) = player else {
                continue;
            };
            if other != index && !player.here {
                continue;
            }
            let whole = other != index || player.view == View::Behind;
            figure::draw(d, &player.runner, &player.gait, other, whole);
        }
    }

    fn hints(&self, seat: &Seat) -> Vec<Hint> {
        let town = town();
        let mut hints = Vec::new();
        match seat.runner.mode {
            Mode::Hang { ledge, .. } => {
                let up = town.ledges.get(ledge).is_some_and(|ledge| ledge.stand);
                hints.push(Hint::key(buttons::A, if up { "climb" } else { "hop up" }));
                hints.push(Hint::key("<>", "along"));
                hints.push(Hint::key("{drop}", "drop"));
            }
            Mode::Swing { .. } => {
                hints.push(Hint::key("<>", "swing and go along"));
                hints.push(Hint::key(buttons::A, "let go, or climb up when still"));
                hints.push(Hint::key("{drop}", "drop"));
            }
            Mode::Wall { .. } => {
                hints.push(Hint::key(buttons::A, "jump off"));
                hints.push(Hint::key("{drop}", "let go"));
            }
            Mode::Slide { .. } => {
                hints.push(Hint::key(buttons::A, "jump"));
                hints.push(Hint::key("{drop}", "let go to stand up"));
            }
            Mode::Down { .. } | Mode::Rise { .. } => hints.push(Hint::key(buttons::A, "get up")),
            Mode::Dive { .. } => hints.push(Hint::key("{drop}", "just before you land: roll")),
            Mode::Under { .. } => {}
            Mode::Crawl { .. } => hints.push(Hint::key("<>", "crawl out")),
            Mode::Air if seat.runner.falls_hard(&self.tuning.moves) => {
                hints.push(Hint::key("{drop}", "just before you land: roll"));
                hints.push(Hint::key("{sprint}", "dive"));
            }
            Mode::Air => {
                hints.push(Hint::key("{sprint}", "dive, then roll"));
                hints.push(Hint::key("{drop}", "at a bar: under it"));
                hints.push(Hint::key(buttons::A, "hold to run on a wall"));
            }
            _ => {
                hints.push(Hint::key(buttons::A, "jump, hold to run on a wall"));
                hints.push(Hint::key("{sprint}", "sprint"));
                let slides = seat.runner.vel.ground().length() >= self.tuning.moves.slide_speed;
                hints.push(Hint::key("{drop}", if slides { "slide" } else { "hang from an edge" }));
            }
        }
        hints.push(Hint::key("{ledges}", "show ledges"));
        hints.push(Hint::key("{view}", "view"));
        BAR.fit(hints)
    }
}

impl Game for World {
    const NAME: &'static str = "parkour";
    const TITLE: &'static str = "Clanker Parkour";
    const ICON: Option<&'static [u8]> = Some(include_bytes!("../icon.png"));

    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;
    /// The window draws the scene on the GPU, at its own size (the engine's A192).
    const GPU_SCENE: bool = true;
    /// The mouse turns the view.
    const LOOK: bool = true;

    const PLAYERS: u32 = SEATS as u32;
    /// Each player's own moves answer at once (the engine's A128).
    const NETCODE: Netcode = Netcode::Rollback;
    /// A friend may come into a match that is on.
    const JOIN_RUNNING: Joining = Joining::Friends;

    /// New ones go at the end: a replay has them by their place.
    const ACTIONS: &'static [Action] = &[
        drop_action(cfg!(target_arch = "wasm32")),
        Action::new("ledges", "Show ledges").key(Bind::Tab).pad(Bind::PadNorth),
        Action::new("view", "Change the view").key(Bind::V).pad(Bind::PadRB),
        Action::new("sprint", "Sprint").key(Bind::Shift).pad(Bind::PadRT),
    ];

    /// Every file in `assets/`, by its path from that folder. A test fails on a
    /// file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile { name: "details.mesh", bytes: include_bytes!("../assets/details.mesh") },
        AssetFile { name: "palette.txt", bytes: include_bytes!("../assets/palette.txt") },
        AssetFile { name: "people.mesh", bytes: include_bytes!("../assets/people.mesh") },
        AssetFile { name: "surfaces.txt", bytes: include_bytes!("../assets/surfaces.txt") },
        AssetFile { name: "town.mesh", bytes: include_bytes!("../assets/town.mesh") },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        World {
            rng: Rng::new(seed),
            seats: (0..SEATS).map(|seat| Some(Seat::new(seat, &tuning))).collect(),
            prev_inputs: vec![Input::NONE; SEATS],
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
    /// matter.
    fn step_players(&mut self, inputs: &[Input], events: &mut Vec<Event>) {
        let inputs: [Input; SEATS] =
            std::array::from_fn(|seat| inputs.get(seat).copied().unwrap_or(Input::AWAY));
        self.tick = self.tick.wrapping_add(1);
        self.comings_and_goings(&inputs, events);
        let place = town().place();
        let mut did = Vec::new();
        for (index, input) in inputs.iter().enumerate() {
            let pressed = input.newly_pressed(&self.prev_inputs[index]);
            self.prev_inputs[index] = *input;
            let Some(seat) = &mut self.seats[index] else {
                continue;
            };
            let id = index as u32;
            let speed = self.tuning.look_speed;
            seat.heading = wrapped(seat.heading + f32::from(input.look.0) * speed);
            seat.tilt = (seat.tilt + f32::from(input.look.1) * speed).clamp(TILT.0, TILT.1);
            seat.shows ^= pressed.held(LEDGES);
            if pressed.held(VIEW) {
                seat.view = if seat.view == View::Eyes { View::Behind } else { View::Eyes };
            }
            let want = seat.want(input);
            seat.here |= want != Want::default();
            seat.runner.step(place, &self.tuning.moves, want, &mut did);
            events.extend(did.drain(..).map(|did| match did {
                Did::Jumped => Event::Jumped { seat: id },
                Did::Landed { speed } => Event::Landed { seat: id, speed },
                Did::Caught { ledge } => Event::Caught { seat: id, ledge },
                Did::Climbed { ledge } => Event::Climbed { seat: id, ledge },
                Did::Hopped => Event::Hopped { seat: id },
                Did::Leapt => Event::Leapt { seat: id },
                Did::Dropped => Event::Dropped { seat: id },
                Did::Vaulted => Event::Vaulted { seat: id },
                Did::WallRan { up } => Event::WallRan { seat: id, up },
                Did::Kicked => Event::Kicked { seat: id },
                Did::Swung { bar } => Event::Swung { seat: id, bar },
                Did::Flew => Event::Flew { seat: id },
                Did::Slid => Event::Slid { seat: id },
                Did::Rolled => Event::Rolled { seat: id },
                Did::Fell => Event::Fell { seat: id },
                Did::GotUp => Event::GotUp { seat: id },
                Did::Dived => Event::Dived { seat: id },
                Did::WentUnder => Event::WentUnder { seat: id },
            }));
            if seat.runner.pos.z < FALLEN {
                let (pos, heading) = self.tuning.start.slot(index);
                seat.runner = Runner::new(pos, heading);
                seat.gait = Gait::new(&seat.runner, place);
                events.push(Event::Returned { seat: id });
            }
            seat.gait.step(&seat.runner, place);
        }
    }

    fn draw(&self, d: &mut DrawList) {
        self.draw_seat(0, d);
    }

    fn draw_seat(&self, seat: u32, d: &mut DrawList) {
        let town = town();
        let index = seat as usize;
        let (camera, own) = match self.seat(index) {
            Some(own) => (own.camera(town, &self.tuning), Some(own)),
            None => (Seat::new(index, &self.tuning).camera(town, &self.tuning), None),
        };
        self.draw_scene(&camera, index, d);
        if let Some(own) = own.filter(|own| own.shows) {
            marks::draw(d, town, own.runner.pos, own.runner.ledge());
        }
        d.end_scene();

        if let Some(own) = own {
            BAR.draw(&self.hints(own), d);
            if own.shows {
                marks::key(d);
                let said = format!("{} LEDGES FOUND", town.ledges.len());
                d.text(vec2(8.0, 8.0), &said, HUD_INK).tag("hud", 0);
            }
        }
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    /// Every runner is somewhere, holds a ledge the town has and hangs right under
    /// it, and has their body in nothing.
    fn check_invariants(&self) -> Result<(), String> {
        let town = town();
        for (index, seat) in self.seats.iter().enumerate() {
            let Some(seat) = seat else {
                continue;
            };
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
        goals.reach("on_a_roof", runner.mode == Mode::Ground && runner.pos.z > 60.0);
    }

    /// A stretch of running at things, with a jump, a drop and a look round.
    fn next_move(&self, rng: &mut Rng) -> Option<Move> {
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
        let script = Script::parse_for::<World>(&script)
            .unwrap_or_else(|error| panic!("a stretch of running is a script: {error:?}"));
        Some(Move::new(script))
    }
}
