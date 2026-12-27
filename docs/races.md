# Races from flag to flag

The owner's idea, 2026-12-25: "allowing someone to put a flag in 1 spot and then a second flag and it lets you time yourself getting from one to another, then a friend would be able to see it and "compete" against it", with replays of each other's runs. He picked flags first and then a shared world that keeps them, which is the second part here. What was built, what was decided on the way and what no one has checked.

## How it goes

- **Plant.** `flag`, F or a gamepad's right stick pressed in, puts a flag where one stands. Go anywhere, by any way, and `flag` again puts the second. That is a race, and all who play see its flags and are told of it.
- **The way there is the first time.** One who set off from the first flag at rest has a time to beat at once, and a pale runner that shows it.
- **Race.** `use`, E or a gamepad's X, at the first flag puts one on the mark. The clock begins with the first button that moves one, so no one has a run-up and waiting costs nothing. The race ends in the ring round the second flag, on foot or in the air: any route counts.
- **Another go** is `use`, at any time in a race, and after it for as long as one is within 11 m of its end. It is there at once, with nothing between.
- **Beside whoever tries** go the best run and the run just ahead of their own, as pale runners. They touch nothing and are in no one's way.
- `flag` in a race leaves it. `flag` twice at one's own flags takes them up. `home` leaves a race too.
- **The phone** has a second page, `ledges`, Tab, with every race and its best time. `Go there` goes to its mark, from anywhere, and `Directions` lays gold dots on the ground that lead there: `docs/directions.md`.
- **The twenty-two long lines** of the island, `b.flow` in its areas, fourteen that are painted on it and the eight of the underground, are races from the start, yellow, easiest first. No one has a time in them until someone runs one. What each asks beside its two flags is below.

## Middle flags, and no ground

The owner, 2026-12-25, of the trials: "some should have "don't" touch the ground or something. some easy to "beat" by just running on the ground. or just add 1 middle flag or something". He chose both, and both for friends' own races too.

- **A middle flag** has to be gone by, in any order, by any way between them. Its cloth is half white, and green once it is behind one. The mark that shows the way points at the first that is left, and the card counts them: `1 of 2 middle flags`.
- **One gone by is gone by at its height**: within 10 units of it and no more than 2.5 under it, so that a jump on the ground beside a box is not enough. In the air over it is.
- **At the second flag without all of them** the clock goes on, and one is told: "You missed a flag. Go back for it, or E to start again."
- **No ground**: whoever touches it is told so, and is back on the mark in two thirds of a second. What they hold then moves no one until they let go of it, so that no go begins by itself.
- **The ground** is the land, its roads and kerbs, whatever is no more than 3 units over them, and the bed of the sea, the river and the pit: `is_ground` in `src/areas/mod.rs`. All that stands on it is not, a low wall, a raft or a terrace of the hill either. Hands, a wall run and a swing are no touch.
- **The island's own that forbid it begin off it**, so it is forbidden from the first step on. The owner, 2026-12-26: "some which are don't touch the ground start with allowing you to touch the ground", and that a player has to see when one may and when not. Building site, Park boxes and Red trail begin at the first box, bar or boulder of their lines since then, and `tests/trials.rs` holds every one to it.
- **It is seen**: while the ground is forbidden, all of it round the runner has red marks on it, the sea too, and what has none is safe. From high up they are fewer, larger and further off, and there are none in the ring round the last flag, once it ends the race. The card says "Stay off the ground" in the same red. `ground_seen` in `src/areas/mod.rs` says where, by the same rule as `is_ground`, and `forbidden_ground` in `src/flags.rs` draws them.
- A friend's race that begins on the ground forbids it **from its first middle flag on**. Until then the card says "The ground is fine up to the middle flag" and there are no marks; as one goes by it they spread out from one's feet, with "From here on, never touch the ground!". One that ends on the ground is over in the ring round its second flag, before feet are down.
- **To plant one**: `use`, E or a gamepad's X, on the way from the first flag to the second. Up to three, 2.5 m from any other flag, and `use` again beside one takes it up. Whoever wants two flags alone presses `flag` twice, as before.
- **To forbid the ground** in a race of one's own: run it with no touch of the ground, the first time or later, and the card at the end says that `ledges`, Tab or a gamepad's Y, makes that the rule, and takes it back. It can be done for as long as no friend has a time in it. So no one can ask for what they have not done.

### What each trial asks

A runner who knows every way ran each along the ground instead of its line: at a full sprint at once, round what stands there, down off what they are on, and up by any jump or climb that helps, but with no leap from top to top. `cargo run -q --release --example beaten` says what it takes them as a part of the time of the line itself, on two flags alone and with what the trial asks. Under 1 the ground is the faster way.

| Race | Two flags alone | It asks now | And so |
|---|---|---|---|
| White houses | 1.18 | one flag | 1.40 |
| Over the market | 0.97 | two flags | over 1.5 |
| Tall houses | 1.01 | two flags | 1.27 |
| Building site | 0.68 | one flag, no ground | none found under 1.5 |
| Boxes and boat | 0.38 | two flags | 1.14 |
| Flats to the sea | 0.69 | one flag, no ground | none found under 1.5 |
| Park boxes | 0.61 | one flag, no ground | none found under 1.5 |
| Along the sea | 0.83 | two flags | 1.28 |
| Yellow ring | 0.75, with the place half way round that it had | one flag, no ground | none found under 1.5 |
| Red trail | 0.42 | one flag, no ground | none found under 1.5 |
| Ruins to the wood | 0.88 | two flags | 1.26 |
| Over the traffic | 1.09 | two flags | 1.19 |
| Wall to wall | 0.25 | two flags, up the stair | over 1, by climbing its walls |
| Up the garage | 0.31 | two flags | 0.43, by climbing its side: see below |
| Gold line | 0.59, over the street | two flags | 1.08, through its holes |
| Teal line | 0.48, over the street | two flags | 1.08, through its trenches |
| Orange line | 0.71, over the street | two flags | 1.10, through its trenches and the pit |
| Circle line | 0.02, back up into the hole it ends by | two flags | 1.11, through its trenches |
| Green line | 0.02, across the hall | two flags, where it turns and on the way back, since going back on the side one came by was as quick | 1.09, through its two holes |
| Freight line | 0.05, from door to door | two flags, before the yard and after it | 1.09, by the dry strip and between the cars |
| Twin line | 0.05, from door to door | two flags, on the inside of its first and its third bend, which both sides come by | 1.13, through its pits |
| Night line | 0.02, back out of the hall's wall | two flags, one on a pillar that no one gets up on from below | none found |

- **The ground is out of bounds only where no two flags were enough**: low boxes and boulders cost one who runs beside them nothing to get up on.
- **Up the garage** is itself a run on foot up a ramp, and its flags only see to it that one goes round. Hands get up its side in less than half the time, by its rails from floor to floor: that is no run along the ground, and it stays.
- A test, `tests/trials.rs`, holds each to it. It is a search over places and no person: it says that there is no quick way along the ground that it can see.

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

**What a race asks is kept with it**, and each time with the number of what was asked of it, `Rules::number`, 0 for two flags alone. So the races and times of version 0.5 are as they were, and open as they are, but its times in the island's own races are of an older version now: those runs went by no flag.

**A time of an older version** is marked `old version`, stands behind every time of this one, and gives way to its player's next run whatever that is. It can still be raced against as a pale runner until there is a new one. `src/older.rs` finds this out by itself when a world is opened: each run has a number made of what stands within some meters of where it went, and of how a body moves, which is every number of `[moves]` in `tuning.toml` and where ten runs in a yard of boxes get to. The island and the underground below it are two levels, and a time is held to those it was on. So a wall moved by the harbor leaves the times in the wood as they are, and under it, and a faster sprint makes all of them old. It is careful rather than exact: a change of a move's number that no run felt marks them too.

- Flags whose ground is gone, where a house is now say, stay for their owner to take up, and say so. No one can run them.
- A line of the island's own that is renamed or gone takes its times with it.
- A world is made with the tuning of its day and is opened with it, but played by that of the game as it is.

## How it is made

- `src/race.rs` is the rules. `Races` is in `World`, one for all, and `Racing`, one player's go, in their `Seat`. `KeptRaces` is what a shared world keeps, `World::world_save`.
- `src/track.rs` is a run written small: where the runner was every 6 steps and at each change of move, 12 bytes each, and a curve between. What a hand holds is looked up again on the island. **A replay is what was seen and not the buttons**, so a change to the moves does not make an old one run into a wall. A run of 7 seconds is about 1 KB, and the longest there can be 22 KB or so.
- `src/pale.rs` makes a runner that plays one back walk and hang as a real one does, from the same poses. `src/flags.rs` draws it all: the flags, the pale runners, the clock, the line at the near flag, the phone's page.
- The time is in steps, 60 a second, and shown in hundredths.

## What is checked

- `tests/races.rs`: planting and what is refused, the first time, the clock and the mark, another go, leaving, taking up, whose best is kept, the phone, and that **every one of the twenty-two trials is run and played back**, never more than 1.4 units, 18 cm, from where the runner was.
- There too: that the marks and the card say where and when the ground is forbidden, and nothing where it is not.
- There too: a middle flag missed, gone back for and gone by, in any order, the three there may be, a run that never touched the ground and may forbid it, one that did and may not, and a friend who comes down and is back on the mark.
- `tests/trials.rs`: that each trial's line goes by its flags and keeps off the ground where it has to, the easy ones at a run too, and that nothing along the ground is as fast. Up the wall stair is a test of its own that takes three minutes, `-- --ignored`: run it after a change to the garage, its walls or the moves.
- `tests/together.rs`, `eight_friends_come_down_where_the_ground_is_forbidden_and_are_back_on_the_mark`: eight simulated players over a late link.
- `tests/together.rs`, `four_and_eight_friends_plant_flags_and_race_on_one_world`: four and eight simulated players over a late link plant, race and beat each other's times, and all end on the same world.
- `tests/worlds.rs`: three evenings of one world over a late link, with friends who are not all in at once and never in the same seats: Cat beats Ann's time while Ann is away. Times of an older version, flags whose ground is gone, a world as full as can be, 420 KB, whose step takes as long as an empty one's and whose copy takes 0.06 ms, eight in at once with two who go and two who come in on their seats, and that every world in `tests/worlds/` still opens.
- `tests/older.rs`: every number of the moves and a wall half a unit aside are noticed, and a wall far off is not.
- By hand, once: the shipped player with its menus, on a hub in memory. Two players over three evenings of one world, with the plant, the join, the times and the runs beside them right in each.
- `sim fuzz` from four starts, and `cargo run -q --release --example races`, which draws each part of it to `out/races/`.

## What no one has checked

- **No person has tried a middle flag or a race with no ground.** Whether E and Tab are found, whether two thirds of a second is long enough to see what happened, and whether being put back is fun or a bother on the yellow ring, which is the easiest of all, only playing says. Its two new sounds were not heard.
- **No person has played it.** Whether F is where a hand finds it in the middle of a run, whether the pale runners help or are in the way of the view, and whether 5 meters and 3 minutes are right, only playing says.
- It was not seen in a window, in a browser or on a graphics card, and not tried on a gamepad. Its seven sounds were made and not heard.
- Two real computers have not raced each other, and no world has been kept by the real hub.
- Whether `old version` is marked too readily, once the island changes often.
