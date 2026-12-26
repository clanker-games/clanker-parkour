# Races from flag to flag

The owner's idea, 2026-12-25: "allowing someone to put a flag in 1 spot and then a second flag and it lets you time yourself getting from one to another, then a friend would be able to see it and "compete" against it", with replays of each other's runs. He picked flags first and then a shared world that keeps them, which is the second part here. What was built, what was decided on the way and what no one has checked.

## How it goes

- **Plant.** `flag`, F or a gamepad's right stick pressed in, puts a flag where one stands. Go anywhere, by any way, and `flag` again puts the second. That is a race, and all who play see its flags and are told of it.
- **The way there is the first time.** One who set off from the first flag at rest has a time to beat at once, and a pale runner that shows it.
- **Race.** `use`, E or a gamepad's X, at the first flag puts one on the mark. The clock begins with the first button that moves one, so no one has a run-up and waiting costs nothing. The race ends in the ring round the second flag, on foot or in the air: any route counts.
- **Another go** is `use`, at any time in a race, and after it for as long as one is within 11 m of its end. It is there at once, with nothing between.
- **Beside whoever tries** go the best run and the run just ahead of their own, as pale runners. They touch nothing and are in no one's way.
- `flag` in a race leaves it. `flag` twice at one's own flags takes them up. `home` leaves a race too.
- **The phone** has a second page, `ledges`, Tab, with every race and its best time. A button on one goes to its mark, from anywhere.
- **The fourteen long lines** that are painted on the island, `b.flow` in its areas, are races from the start, yellow, easiest first. No one has a time in them until someone runs one.

## What was chosen

Defaults, none of them the owner's word. Each is a number at the top of `src/race.rs`.

| | |
|---|---|
| Two flags are at least | 5 m apart |
| A race takes at most | 3 minutes |
| One player has at most | 4 races out, and all together 64, which is four for each of sixteen |
| A race keeps | the best time of each of 16 players |
| Runs kept whole, to play back | the best 3 of a race, and 200 KB in all |
| Pale runners beside one | 2 |

- One's own new best takes the place of one's old one. A time as good as another's goes under it.
- A race belongs to who planted it: no one else takes it up. It stays when they leave the match.
- Whoever it is goes by the color of the top they have on now, all their flags and times too, since the game is told no names. Of two in one list who are the same color, as one may be off line, the second is Blue 2.
- A flag stands on what one stands on, never in the air or on a wall, nor at a thing one uses at home. A press in the air waits a second for the ground. A training place has none.
- Races are planned to be one thing to do and not the game: nothing pops up for one who does not plant or press, but the line that tells of a friend's race.

## A shared world

A group of friends may keep a world: `Shared worlds` on the first screen, up to three that one player makes, each with up to sixteen friends, eight of them in at once (the engine's A191). It keeps the flags, the times and the best runs, so one races another's run on an evening when they are not there. All else is as in a match: what a player has on and has learnt is their own save (A204) and goes with them. A match with friends without a world works as before, and its flags go with it. So do those of one who plays alone: a world with nobody else in it keeps theirs.

- **Whose is whose** is a member's number in the world and never the seat, so a time is still Ann's when she sits in another place.
- It is saved when a race is planted, run or taken up, at most once a minute, every five minutes, and when someone leaves.
- The list of worlds says `4 races, 12 times`.

**A time of an older version** is marked `old version`, stands behind every time of this one, and gives way to its player's next run whatever that is. It can still be raced against as a pale runner until there is a new one. `src/older.rs` finds this out by itself when a world is opened: each run has a number made of what stands within some meters of where it went, and of how a body moves, which is every number of `[moves]` in `tuning.toml` and where ten runs in a yard of boxes get to. So a wall moved by the harbor leaves the times in the wood as they are, and a faster sprint makes all of them old. It is careful rather than exact: a change of a move's number that no run felt marks them too.

- Flags whose ground is gone, where a house is now say, stay for their owner to take up, and say so. No one can run them.
- A line of the island's own that is renamed or gone takes its times with it.
- A world is made with the tuning of its day and is opened with it, but played by that of the game as it is.

## How it is made

- `src/race.rs` is the rules. `Races` is in `World`, one for all, and `Racing`, one player's go, in their `Seat`. `KeptRaces` is what a shared world keeps, `World::world_save`.
- `src/track.rs` is a run written small: where the runner was every 6 steps and at each change of move, 12 bytes each, and a curve between. What a hand holds is looked up again on the island. **A replay is what was seen and not the buttons**, so a change to the moves does not make an old one run into a wall. A run of 7 seconds is about 1 KB, and the longest there can be 22 KB or so.
- `src/pale.rs` makes a runner that plays one back walk and hang as a real one does, from the same poses. `src/flags.rs` draws it all: the flags, the pale runners, the clock, the line at the near flag, the phone's page.
- The time is in steps, 60 a second, and shown in hundredths.

## What is checked

- `tests/races.rs`: planting and what is refused, the first time, the clock and the mark, another go, leaving, taking up, whose best is kept, the phone, and that **every one of the fourteen trials is run and played back**, never more than 1.4 units, 18 cm, from where the runner was.
- `tests/together.rs`, `four_and_eight_friends_plant_flags_and_race_on_one_world`: four and eight simulated players over a late link plant, race and beat each other's times, and all end on the same world.
- `tests/worlds.rs`: three evenings of one world over a late link, with friends who are not all in at once and never in the same seats: Cat beats Ann's time while Ann is away. Times of an older version, flags whose ground is gone, a world as full as can be, 420 KB, whose step takes as long as an empty one's and whose copy takes 0.06 ms, eight in at once with two who go and two who come in on their seats, and that every world in `tests/worlds/` still opens.
- `tests/older.rs`: every number of the moves and a wall half a unit aside are noticed, and a wall far off is not.
- By hand, once: the shipped player with its menus, on a hub in memory. Two players over three evenings of one world, with the plant, the join, the times and the runs beside them right in each.
- `sim fuzz` from four starts, and `cargo run -q --release --example races`, which draws each part of it to `out/races/`.

## What no one has checked

- **No person has played it.** Whether F is where a hand finds it in the middle of a run, whether the pale runners help or are in the way of the view, and whether 5 meters and 3 minutes are right, only playing says.
- It was not seen in a window, in a browser or on a graphics card, and not tried on a gamepad. Its seven sounds were made and not heard.
- Two real computers have not raced each other, and no world has been kept by the real hub.
- Whether `old version` is marked too readily, once the island changes often.
