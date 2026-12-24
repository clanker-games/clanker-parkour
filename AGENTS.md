# Clanker Parkour

A game on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. A co-op 3D parkour game: a city to hang out in with friends and try things together. So far it is its ledges, `docs/ledges.md`, its other moves, `docs/moves.md`, and an island of places to do them in, `docs/places.md`: each has the design, what is checked and what is open. The name is a working title.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine` and `serde`.

## The project

- The canvas is 640×360, `CANVAS_SIZE`, and the frame is a scene in 3D ("Scenes" in the engine's guide) with a HUD in 2D over it. In the scene x is right and y is down seen from above, as in 2D, and z is up. Units are the scene's, 8 to a meter, and seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is `World`, `Tuning`, `Event` and the `impl Game`, whose `NAME` is `parkour` and `TITLE` `Clanker Parkour`. `NAME` never changes: matches are found by it. The modules:
  - `src/geom.rs`: `Solids`, what stands still as triangles, and what is asked of it: a ray, a floor, inside or not, whether a body fits, what pushes it out.
  - `src/ledge.rs`: `Ledges::find`, every edge a hand can hold, from the triangles alone. Never mark a ledge by hand: change the shape or the rule.
  - `src/runner.rs`: a runner and every move, by a `Want`, a way to go and three buttons. It knows no camera, and no other runner. `RUNNER` is how a body is built: a change to it changes which ledges are found.
  - `src/vault.rs`, `src/slide.rs`, `src/wall.rs` and `src/bar.rs` are the runner's moves over low things, under them, on walls and under bars, and `docs/moves.md` which of them it is where two could be. `bar.rs` also finds the bars, from the ledges: never mark one by hand either.
  - `src/fall.rs` is what a landing costs, the roll, and the body that goes limp: thirteen points stepped with the runner, in the state while one is down. One who slides or rolls has another body, `LOW` in `src/slide.rs`: ask `Runner::body`, not `RUNNER.body`, where it could be either.
  - `src/town.rs`: the street and its buildings made by code, the parts all is made of, and `town()`, the one island, worked out once in a `OnceLock` and in no state. A part with `hard` false is only seen. `face_of` there says which paint and which mesh has which pattern of `assets/surfaces.txt`. `src/shapes.rs` is its shapes that are no box: `cargo run -q --example shapes` writes `assets/town.mesh`, and a test fails when the file is not what the code gives.
  - `src/areas/`: the ten areas round the street, a file each, set by a `Build` in a frame of its own. An area names its `mark`s, places to get to, its `line`s, one leap each, and its `trick`s, one vault, wall run or swing each, by how hard they are, and `tests/areas.rs` holds it to them: a change to an area is not done until that passes. `mod.rs` has the land, the sea, the ways over between areas and the sizes a runner's moves allow.
  - `src/dress.rs` is what the island is dressed with once it stands, `Town::dress`: plants, doors, shop fronts, washing, foam, and `draw_far`, the clouds, boats and gulls that go by `World::tick`. None of it is in `Town::parts`, so it changes no route and no ledge: add what is only to be looked at there, and never what looks solid where feet go, which `tests/dress.rs` holds it to. Its shapes are `src/details.rs`, written to `assets/details.mesh` by the same example. A town is drawn mesh by mesh, `looks` in `src/town.rs`, since a graphics card draws each run of one mesh at once.
  - The body that is seen is three modules, and no move reads any of them. `src/pose.rs` is how it is held in each move, a `Pose` by `target`, with an arm for each `Mode`: a new move gives back a pose there, or calls a file of its own that does, as `src/pose_low.rs` for slides, rolls and falls. `src/gait.rs` is `Gait`, in the state beside the runner, one step after it each step: it goes from pose to pose, so a new pose needs no blending of its own, and keeps a foot that is down where it is on the ground. `src/figure.rs` makes the pose shown into `Joints`, places in the scene with every bone as long as it is, and `figure::body` draws those: bodies that fall can fill `Joints` themselves.
  - `src/people.rs` is the four bodies as shapes, a part for each bone, and what each of the four wears, by its colors at the top. `cargo run -q --example shapes` writes `assets/people.mesh` from it, and `assets/town.mesh`, and a test fails when either is not what the code gives.
  - `src/marks.rs` draws the ledges found. It holds no state.
- `tuning.toml` says what each of its numbers does. `start` is where runners start: `street`, `wall`, `roof`, `tower` or `bridge` in the street, or an area by its name, `hill` say, and `cargo sim run --set start=wall --input "up:30 up+a:4 wait:40 a"` jumps at a facade and hops.
- Four seats play one `World` by rollback, `Netcode::Rollback`. A step must be the same for the same state on every machine, and no runner's step reads another's.
- The mouse turns the view, `Game::LOOK`: scripts write a move as `~dx,dy`. The game's own actions are `drop`, `ledges`, `view` and `sprint`; a new one goes at the end of `World::ACTIONS`.
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys. Name a button in the game's text as `{a}`, `{b}` or `{start}`, never as a key, so a player on a gamepad reads its own buttons; a line of what the buttons do is the engine's `HintBar` ("Teaching the controls" in the engine's docs/guide.md). A tutorial is the engine's `Lesson` steps and `Lessons` in the state ("Lessons" there), never hand-made flags.
- Any other key, a letter say, and a gamepad's shoulders, triggers and right stick reach the game only as actions of its own, `Game::ACTIONS`: `Action::new("ult", "Ultimate").key(Bind::Q).pad(Bind::PadRB)`, read with `input.held(ULT)` and named in text as `{ult}`. The player rebinds them in the menu's `Controls`, so never write a key's name in the game's text. Scripts hold one by its name, `ult:10`. "Actions" in the guide has the rest.
- `tests/ledges.rs` is what is a ledge, `tests/moves.rs` every move on a ledge, `tests/flow.rs` vaults, wall runs, swings and how they join up, in the yard of `tests/yard/`, `tests/falls.rs` slides, landings, rolls and limp bodies, `tests/sprint.rs` the sprint and the keys it and drop begin on, which are not the same in a browser, `tests/figure.rs` that a foot that is down does not slide, that bones keep their length and that no part of a body jumps from pose to pose, `tests/town.rs` that each building is climbed, `tests/dress.rs` that what is only seen stands in nobody's way, `tests/areas.rs` that all of every area is climbed and left again, which takes most of a minute, `tests/together.rs` a rollback match over a late link in memory, `tests/regressions.rs` the failures `sim fuzz` found, kept in `scripts/regressions/`, `tests/world.rs` the game as the engine runs it, and `tests/dependencies.rs` the dependencies.
- `cargo run -q --release --example film -- NAME START "SCRIPT" FROM EVERY [SIDE FAR UP]` draws a run from beside the runner, from a start or from any `X,Y,Z,DEGREES`, as strips to `out/film/`: look at it after a change to a move or to the figure. `cargo run -q --release --example time` times the finder, a step and a frame. `--example look -- NAME AREA` draws an area from the air, `all` the island, or any view, `--example explore -- AREA` says what runners reach there and where they stick, `--example lines` how often each line and trick is made and how far each move goes, or `-- named` for the lines and tricks alone, and `--example bars` the bars found in each area.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux, macOS and the browser from it, on a tag, by hand, and on a push to `main` that changes what is compiled, whose cache a tag's run then finds. It needs the secret `ENGINE_TOKEN`, which is the owner's to set. A tag is the owner's too.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Ground drawn by `ground` lines starts from one main tone that covers about three quarters of each kind, as the guide's "Ground" shows: `JOO` or `JOa`, not `JO`, which splits it half and half and reads as camouflage.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.
- Stage files by name and never throw away changes that are not yours: another session may be working here. `.claude/settings.json` denies the commands that would, `git add -A` and `git reset --hard` among them, and the reads of the owner's sign-in tokens.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- Saving: when the game first saves, set `const SLOTS: u32 = 3;` and give `fn summary`, so the shipped player opens on a title screen with `Continue`, `New game`, `Load` and `Delete` (the engine's A147, "Save slots and the title screen" in its guide); a signed-in player's slots 1 to 3 are then kept in the cloud too, with no code of the game's (A188, "Saves in the cloud").
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture and `cargo sim sound --page` a page for the owner to hear and judge every sound on, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
