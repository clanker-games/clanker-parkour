# The underground

The owner's idea, 2026-12-25: "lets also build "the underground" with some old train stations going down below or something. these are much more "courses" with maybe some options, but not a lot, more skill based for "racing" friends". What was built, what was decided on the way and what no one has checked.

## What it is

Under the street is an old round station, the hall, and lines go out from it to stations no train has come to for years. On the island one looks for one's own way. Down here the way is laid, in one tunnel, and what counts is how well it is taken. Each line is a race of the island's own (`docs/races.md`), so it is on the phone's list with its best times and its pale runners, and all but the freight line begin in the hall.

**Down** it is by stairs through a hole in the ground, with a blue sign with an arrow down at each: by the home, at the west end of the street, on the quay of the harbor and beside the road to the garage. The one by the home goes to the hall, and the others to the ends of the gold, the teal and the orange line, so who has finished one of those is up in the day. Four come back to the hall, and the freight line to its own beginning. `start = "underground"` in `tuning.toml` begins in the hall.

| Line | Kind | A clean run | What is on it | Ends |
|---|---|---|---|---|
| Gold line | easy, at a run too | 35 s, and 47 with no sprint | Low walls, a train to go over the roofs of, two holes, a pipe over a pit in a station, boards along a wall, a shutter | the west end of the street |
| Teal line | hard, a sprint | 31 s | Flooded. Slab to slab, two pipes, boards along a wall, the roofs of two cars that sank, a shutter | the quay of the harbor |
| Orange line | hard, a sprint | 29 s | The one still dug at. Head first through a hole in the boards, under a pipe feet first, a leap and at once a slide, boards along a wall, up a scaffold and off it with a roll, wall to wall, a hole again | the road to the garage |
| Circle line | hard, a sprint | 68 s | The long one, round under the harbor and the sea to the west and back. Over, under and over, blocks over a pit, boards along one wall and then the other, a depot of flooded trains, a hole to dive through, three pipes, a gap and a pipe feet first, wall to wall up a floor, and out of a hole high in the hall's wall | the middle of the hall |
| Green line | easy, at a run too | 18 s, and 24 with no sprint | The short one, for one go after another. Out on the right of a low wall, round its end and back on the other side, so who is ahead meets who is behind: low walls, two holes to leap both ways, two shutters | the hall, where it begins |
| Twin line | hard, a sprint | 29 s | Two sides along a low wall, for two next to each other. On each of four straights one side is quick, over pits, along boards, by pipes and head first, and the other slow and sure, over crates. In the bends one can change over | the hall, under its stairs |
| Freight line | wild | 35 s | The one behind the others: it begins and ends at doors in the far end of the green line. Under a wagon across the way, over three posts in water with a dry strip beside them, head first through a hole, along the roofs of three rows of old cars, a gap, and up a floor from wall to wall | beside where it begins |
| Night line | wild | 28 s | The deep one. Off a shaft with a roll, from pillar to pillar over a black lake, a beam 5 wide, boards along a wall, three floors up from wall to wall, and out of a hole high in the hall's own wall | the middle of the hall |

Times are of a sprint. A clean run is what the runner of `tests/areas.rs` takes, which presses at the right step each time. No person has run one.

**In the hall** each arch has its color on the floor to it and hung beside it, with one white mark for easy, two for hard and three for wild. The map by the gold arch is the real one, north up, made from the lines themselves.

## What was chosen

None of it the owner's word.

- **The way over is the quick way.** Where one can fall off, what is below is slower: crates to climb beside the train on the gold line, water and a climb out on the teal and night ones, a pit under the scaffold. No fall ends a run and nothing is a dead end.
- **Hard means a sprint.** The first leap of the teal and the orange line is not made at a run, as with every hard line of the island. The way round it is through the trench.
- **Options are few:** over a thing or through what is under it. The circle line has a second way at two places: a strip along the wall, where no one falls, with crates to get over that cost more than the leaps. The twin line is made of them: a quick and a sure side all the way, and one sees over the wall what the other way costs. The freight line has one at two places as well: the same beside its posts, and in the yard the two rows of roofs on the right, with shorter gaps and a low thing to go over on each.
- **Two middle flags on each**, so that no one cuts a line short over the street or back through the hall. A search for the quickest way by the holes and trenches takes 8 to 13 hundredths longer than the line, `docs/races.md`, and that one is never slow and never wrong.
- **The edge of every gap is yellow**, on both sides of it, as at a platform: on the floor's own color it was seen a third of a second before the leap, and now from the bend before it. It is only to be seen, `EDGE` in `dig.rs`, and `tests/underground.rs` looks for it at each trench.
- **Light.** The sun does not come down. Lamps hang every 10 m or so, a color for each line, and the nearest 26 are lit. Those over the stairs are in the roof, since the eye behind a runner goes up close under it, are seen from the street, and their light comes up little by little as one goes down, `lamplight`. The last of the 26 fade before another takes their place, so none goes on or off as one turns.
- **Sound.** One hears nothing of the sea or the birds, but lamps that hum, water that drips, a train far off, and one's own steps given back by the walls: [sound.md](sound.md).

## How it is made

`src/areas/underground/`, a part of the one island and under it: all of it is lower than `DEEP`, 25 under the ground, which nothing else is, and that alone says which of the two an eye, a foot or a time is in.

- `dig.rs` is how a line is written: a `Dig` goes on from where it is, `go`, `slope`, `bend`, `step`, says how wide it is, `size`, and what is under the feet, `under`, and sets things in the way as it goes, `gap`, `low`, `car`, `bar`, `panels`, `shutter`, `hole`, `pipe`, `scaffold`, `lane`. `leg` says what the next move is and where it ends, and `race` makes the legs so far a line. Lamps, posters and rails come by themselves.
- `station.rs` is a station: its platforms, and what was left behind there, a stopped clock, a board of trains, ticket machines, a stall, bags and ivy. The machines and the stalls are hard and by the walls, off the line.
- `hall.rs` is the hall, `gate.rs` the stairs, and `gold.rs`, `teal.rs`, `orange.rs`, `night.rs`, `red.rs`, the circle line, `green.rs`, `freight.rs` and `twin.rs` a line each. A line more is a file more, a way in, for which the hall has no room left, a color in the hall's map and a title and its middle flags in `ASKS_OF` of `src/race.rs`.
- The tunnels are meshes, `assets/tunnels.mesh`, written by `cargo run -q --release --example shapes`. A mesh has 256 corners at the most, so they are in pieces.
- `cargo run -q --release --example plan -- gold` prints each leg of a line and where on the island it is, and `--example flown -- "the gold line" 8` runs it. `--example ride -- "Gold line"` is what a player sees of it, with eight on it.
- Water in a trench is a pool of its own. Whether feet are in water is asked with their height, `areas::in_water`, since the harbor is over a part of the teal line.
- Who falls out of it all is put back at the start, as on the island: `underground::is_lost`.
- A time is held to what stands on its own level, `src/older.rs`: a line that is changed leaves the times of the island as they are, and a house that is moved those down here. How the ground is cut for another way down is no change to it either.

## What is checked

`tests/underground.rs`: no tunnel runs into another or up into the sea, everything on each line, at a run and at a sprint, leads on to its end or back to the hall and holds no one, the stairs are run down and up with nothing pressed, eight start in the hall, each leg is lit, and every view along the lines is drawn as the graphics card would. `tests/areas.rs` runs each line as it does the island's: the easy one with a quarter of a second for each press and at a run too, the hard ones with an eighth, the wild one with a thirtieth, and all but the easy two fail at a run. `tests/races.rs` runs each as a race and plays it back.

From the hall a frame has about half the parts of one from the street. Drawn by one thread and no graphics card at 640x360, as a browser without one does it, 32 places along the lines take 23 ms in the middle and 36 at most, where the island takes 23 to 45. Of that the lamps are 6 ms, and nearly all of it is the nearest few: with the nearest 8 alone it is half a millisecond less, so all 26 stay. By a graphics card 32 lamps add 0.2 to 0.3 ms on a strong one, the engine's own numbers.

## How it goes for hands that are early and late

`cargo run --release --example hands -- 60` runs each line sixty times over for three kinds of hands. Each press is meant for the middle of the time it may come in and comes off that by chance, two times in three by no more than 33 ms, 67 ms or 100 ms. After a fall they take the quickest way back up. Of a hundred runs with no fall, and how long a run takes in the middle, in seconds:

| Line | Mark | 33 ms | 67 ms | 100 ms | None off, 33, 67 and 100 ms |
|---|---|---|---|---|---|
| Green | easy | 100 | 100 | 96 | 18.3, 18.3, 18.3, 18.7 |
| Gold | easy | 100 | 90 | 51 | 38.7, 38.2, 38.2, 38.5 |
| Orange | hard | 96 | 40 | 1 | 28.9, 28.9, 31.2, 38.6 |
| Teal | hard | 93 | 38 | 1 | 32.0, 32.0, 35.6, 41.2 |
| Twin, the quick side | hard | 90 | 26 | 1 | 29.9, 30.2, 35.9, 41.0 |
| Circle | hard | 75 | 3 | 0 | 68.9, 70.2, 84.3, 90.9 |
| Freight | wild | 36 | 8 | 1 | 36.2, 39.9, 45.0, 49.5 |
| Night | wild | 36 | 13 | 0 | 29.3, 32.7, 39.7, 46.5 |

- **The marks are right.** Move for move the hard lines are alike, and the circle line is worse only for being twice as long.
- **A fall costs 1 to 7 seconds**, and 7 to 10 in the lake of the night line, where the way out is back up by the rungs. That is the dearest of them, and what a wild line may cost.
- **Two things were far worse than the rest of their lines, and were changed on 2026-12-26.** Of the three pipes in a row on the circle and the twin line half of the good hands fell: with the longer throw of the new bars one had to let go within 2 steps of the right one. They are 34 and 36 apart now and not 28, and there are 18 steps for it. The holes that one dives through on the hard lines were 8.5 high, and up to half fell there: their foot is 3 lower now, so they are 11.5 high, and 1 in 100 does. The one on the freight line, a wild one, is as it was.
- **Eight at once** are not in each other's way. Bodies do not meet, all stand on the one mark, and each has a clock that starts as they set off, so no place is better. One thing was: a friend right behind a runner stood between them and the eye that is 40 behind, and hid the way ahead. Such a one is not drawn now, `blocks` in `src/lib.rs`.
- `tests/underground.rs` holds the lines to it: no move trips more than 2 in 100 good hands on an easy line, 20 on a hard one and 50 on a wild one.

These are numbers and not a feeling. The simulated hand knows the way, sees each edge in time, and never loses its nerve.

Three walls of the hall, over the ways in from the stairs and back from the night and the circle line, were blocks 2 units less than nothing high: not drawn, and `cargo sim run` stopped at them. No test had asked, as `check_gpu` says only who draws a frame. They are gone, since the dome closes what is over those ways; every ledge is as it was. `tests/town.rs` now holds every block to a size, and `tests/world.rs` the first frames to the engine's own check.

**Not checked:** how it feels, whether a line is as hard as it says to a hand and an eye, whether it is too dark or too bright on a real screen, and how it runs in a real browser or on a weak computer's own graphics: nothing here has a graphics card, and no browser was opened.
