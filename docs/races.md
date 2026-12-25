# Races from flag to flag

The owner's idea, 2026-12-25: "allowing someone to put a flag in 1 spot and then a second flag and it lets you time yourself getting from one to another, then a friend would be able to see it and "compete" against it", with replays of each other's runs. He picked flags first and then a shared world that keeps them. What was built, what was decided on the way and what no one has checked.

## How it goes

- **Plant.** `flag`, F or a gamepad's right stick pressed in, puts a flag where one stands. Go anywhere, by any way, and `flag` again puts the second. That is a race, and all who play see its flags and are told of it.
- **The way there is the first time.** One who set off from the first flag at rest has a time to beat at once, and a pale runner that shows it.
- **Race.** `use`, E or a gamepad's X, at the first flag puts one on the mark. The clock begins with the first button that moves one, so no one has a run-up and waiting costs nothing. The race ends in the ring round the second flag, on foot or in the air: any route counts.
- **Another go** is `use`, at any time in a race, and after it for as long as one is within 11 m of its end. It is there at once, with nothing between.
- **Beside whoever tries** go the best run and the run just ahead of their own, as pale runners. They touch nothing and are in no one's way.
- `flag` in a race leaves it. `flag` twice at one's own flags takes them up. `home` leaves a race too.
- **The phone** has a second page, `ledges`, Tab, with every race and its best time. A button on one goes to its mark, from anywhere.
- **The twelve long lines** that are painted on the island, `b.flow` in its areas, are races from the start, yellow, easiest first. No one has a time in them until someone runs one.

## What was chosen

Defaults, none of them the owner's word. Each is a number at the top of `src/race.rs`.

| | |
|---|---|
| Two flags are at least | 5 m apart |
| A race takes at most | 3 minutes |
| One player has at most | 4 races out, and all together 32 |
| A race keeps | the best time of each of 8 players |
| Runs kept whole, to play back | the best 3 of a race, and 200 KB in all |
| Pale runners beside one | 2 |

- One's own new best takes the place of one's old one. A time as good as another's goes under it.
- A race belongs to who planted it: no one else takes it up. It stays when they leave the match.
- A flag stands on what one stands on, never in the air or on a wall, nor at a thing one uses at home. A press in the air waits a second for the ground. A training place has none.
- Races are planned to be one thing to do and not the game: nothing pops up for one who does not plant or press, but the line that tells of a friend's race.

## How it is made

- `src/race.rs` is the rules. `Races` is in `World`, one for all, and `Racing`, one player's go, in their `Seat`.
- `src/track.rs` is a run written small: where the runner was every 6 steps and at each change of move, 12 bytes each, and a curve between. What a hand holds is looked up again on the island. **A replay is what was seen and not the buttons**, so a change to the moves does not make an old one run into a wall. A run of 7 seconds is about 1 KB, and the longest there can be 22 KB or so.
- `src/pale.rs` makes a runner that plays one back walk and hang as a real one does, from the same poses. `src/flags.rs` draws it all: the flags, the pale runners, the clock, the line at the near flag, the phone's page.
- The time is in steps, 60 a second, and shown in hundredths.

## What is checked

- `tests/races.rs`: planting and what is refused, the first time, the clock and the mark, another go, leaving, taking up, whose best is kept, the phone, and that **every one of the twelve trials is run and played back**, never more than 1.4 units, 18 cm, from where the runner was.
- `tests/together.rs`, `four_friends_plant_flags_and_race_on_one_world`: four simulated players over a late link plant, race and beat each other's times, and all four end on the same world.
- `sim fuzz` from four starts, and `cargo run -q --release --example races`, which draws each part of it to `out/races/`.

## What no one has checked

- **No person has played it.** Whether F is where a hand finds it in the middle of a run, whether the pale runners help or are in the way of the view, and whether 5 meters and 3 minutes are right, only playing says.
- It was not seen in a window, in a browser or on a graphics card, and not tried on a gamepad. Its seven sounds were made and not heard.
- Two real computers have not raced each other.
