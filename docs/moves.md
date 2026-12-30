# Moves

The sprint, vaults, slides, dives, wall runs, bar swings, the way under a bar, and what a fall does: how each is done, which one it is when two are possible, and what is still open. Written 2026-12-24. Ledges are in `docs/ledges.md`. The numbers are in `[moves]` of `tuning.toml` and can be changed while playing. 8 units are a meter.

## How each is done

| Move | Keyboard | Gamepad |
|---|---|---|
| Sprint | Shift, held | RT, held |
| Vault | Run at something low, a log or a low rock too. Up to 9 units (1.1 m) it needs no press. Up to 12 (1.5 m), press Space near it | Run at it. A for the higher ones |
| Jump off a vault | Space as the hand is on it | A |
| Run up a wall | Run straight at it, jump, and keep Space held | The same with A |
| Run along a wall | Run at it askew, jump, and keep Space held. Once feet are on it Space can be let go | The same with A |
| Jump off a wall | Space again | A again |
| Take a ledge while running along under it | Turn the stick at the wall | The same |
| Catch a bar | Jump at it. Hands catch by themselves | The same |
| Swing higher | Hold the way it swings. Holding one way builds it too, more slowly | Left stick |
| Let go into a jump | Space | A |
| Up on a bar | Hang still, then Space | A |
| Along a bar | Hold to a side | Left stick |
| Let go of any of them | Ctrl or C | B |
| Slide | Ctrl or C at a run, and hold it | B |
| Out of a slide | Let go, or Space for a jump out of it | The same with A |
| Roll out of a far fall | Ctrl or C in the last third of a second before landing | B |
| Dive, head first | Shift in the air, pressed anew if it was held | RT, pressed anew |
| Roll out of a dive | As out of a far fall, whatever the height. With no roll it is a fall on the face | B |
| Underbar, feet first under a bar | Jump at the bar, and Ctrl or C as it comes near | B |
| Up again after a fall that was too hard | Any way to go, or Space | Left stick or A |

**In a browser it is C alone.** Ctrl with W, the way ahead, shuts the page there, and no page can keep a browser from it: the engine does ask for the keys that reach it, and this one never does. Only a full screen that the page itself asks for, with the browser's keyboard lock, has it, in Chrome and the browsers made from it, and the engine asks for neither on a computer. `drop_action` in `src/lib.rs` is where the two differ, and hints name what is bound.

Jump tapped is a jump, and jump held is what puts feet on a wall. Drop is the button of all that goes down: over an edge to hang, off a hold, along the ground at a run, under a bar in the air, and over a shoulder as one lands. Sprint is the ground's, and a new press of it in the air is the dive.

## The sprint

- Held it takes a run from 50 units a second, 6.25 m, to 68, 8.5 m, in a third of a second, `sprint_speed` and `sprint_gain`. Let go of, what is over the run is lost in under half a second, `run_ease`. It is never used up: there is nothing to wait for.
- It is the ground's alone, and only for one who goes on the way they were going. No one gets faster in the air, on a wall or in a slide by holding it.
- Every move has its speed as it has the run's: a vault, a run along a wall, a roll and a landing keep it, a jump goes as much further, 1.6 m from feet to feet on the level, and a slide goes nearly twice as far.
- It takes some 24 units, 3 m, from standing to be there: from a small top one jumps at less than all of it.
- The view widens by `camera_rush` with the speed over the run's, however one got it. The body leans further, knees and hands go higher, and steps are quicker: `sprint` in `src/pose.rs`.

## Which move it is

The same press in the same place always does the same thing, and nothing is drawn from chance.

1. **On the ground.** A press is a jump where the jump clears what is ahead, and a vault where it would run into it. So a press near something low is never a stumble.
2. **In the air.** Feet that land come first, then the way under a bar where drop was just pressed, then hands on a ledge or a bar, then feet on a wall.
3. **Drop, held, is none of them.**
4. **Drop, pressed on the ground,** is a slide at a run, from 26 units a second. Slower, or at a run right at an edge a step or two ahead, it goes down over the edge to hang, as before. Along an edge at a run it is a slide.
5. **Drop as one lands** is a roll where the fall was from 20 units or more and the press came in the last 18 steps, and else, held on at a run, a slide.

What a player did not ask for:

- A vault with no press never goes over what has a long way down behind it, `vault_drop`: no one runs over the wall round a roof by mistake. A press does go.
- What feet can step up is never vaulted, `walks_up` in `src/vault.rs`: stairs are run up a step at a time, at the speed of the run, where a vault every second step used to carry one aside. A press there is a jump. The body that is seen follows the slope of the stairs, `climbs` in `src/gait.rs`, with each foot that is down on its step.
- A tap of jump beside a wall never becomes a wall run. It takes 8 steps of holding, `wall_hold`, and a run.
- Letting go of a bar with the stick ahead never throws them back. If the swing is on its way back the press waits for it to turn, up to 24 steps, and then does nothing.
- A second press as a vault begins is the vault's own. Only once the hand is on it is a press a jump off it.

6. **Sprint, pressed in the air,** is a dive, and nothing else is until that is over. Not within 5 steps of the jump, `dive_after`, where both buttons were meant for the ground, nor with the ground 12 steps off or nearer, where it is for the sprint that comes.

## How they join up

- Speed is carried. A vault keeps all of it, a run along a wall keeps all of it and turns it along the wall, and a bar takes it into the swing. What a move leaves over the run's own speed is lost a little at a time, `run_ease`.
- What a wall took is still there for 12 steps, so a press a little after running into something is as good as before.
- A run up a wall always gets feet to the same height, 18 units over where they last stood, so hands hold an edge at 35 (4.4 m). A jump alone holds one at 24. It takes hold however early the press was, as long as feet are still over where they left from: a press up to some 35 steps before the wall does the same as one right at it.
- A run along a wall is some 45 units (5.5 m) and sinks as it goes. It ends with hands on whatever is there, on the same wall or ahead.
- The same wall is not run on twice before standing or holding something. Two walls that face each other can be run from one to the other for as long as they go on.
- No jump off a wall goes higher than 24 units over where they last stood, so a narrow lane is no way up a building.
- A wall saves no jump that was too short: feet that have come down to where they left from get no run up, a run along does not begin for one who falls fast, and half of a fall's speed stays.
- Something low that is met in the air, at the knee, is gone on over or on to at a run where hands would else have caught it and stopped.
- One who lands at the foot of a wall that leans is put beside it.

## What a fall does

A fall is measured by how hard it meets the ground, given as units fallen. A jump adds its own 10 to what it is off.

| The fall | What it takes |
|---|---|
| Up to 56 (7 m), `fall_safe` | Nothing |
| 56 to 112 (7 to 14 m), `fall_roll` | A roll, by drop in the last 18 steps (0.3 s) before landing. It keeps the speed. With no press, or one too early, the body goes limp |
| Over 112 (14 m) | The body goes limp, roll or not |
| Into water, from any height | Nothing |

- Two floors of a building on the street are 48, and the roof of the flats and the top floor of the site are at 98 and 96: feet take the one, a roll the others, and nothing the towers.
- **It is a new fall after every hold.** Hands on a ledge or a bar, or feet on a wall, on the way down begin it anew. Hands catch at any speed, also at the fastest fall, 220 units a second: what they want is the stick or the body turned at the wall, within 60 degrees, and drop not held. Feet that hit a sill too narrow to stand on, turned at its wall, go past it and hands take it.
- A slope that goes the way of the fall takes some of it.
- **Past 112 one is seen to be lost**, the owner's idea, to teach it: flat on the air, face down, arms and legs beating, `lost` in `src/pose_low.rs`. It is so once the fall has come that far and never before, the owner's word, since one who will fall that far may yet catch something. Hands, feet on a wall and a bar still save it, and end it at once. Over water it is not, which is soft from any height. It is only seen, `Runner::lost`: no move reads it. The hint says to reach for a ledge, where it said to roll. Little of the island is that high, so it is short: some 5 steps off the old town's tower, 10 off the highest roof and 14 off the crane.
- One who goes limp tumbles on as they fell, is up again after 36 steps at the earliest, as soon as they press anything, and stands 20 steps after that: about a second in all. They get up where they lie. Where there is no room to stand near, in a slot between walls, they are put where they came down.
- Many presses are not better than one: a press counts for a roll only 26 steps after the last that did.
- One who holds no way to go is never rolled off an edge.
- The limp body, `src/fall.rs`, is thirteen points held apart by bones, stepped by the runner's own step against the same triangles as all else. It is in the state only while someone is down, so a match agrees on every tumble. It is not the engine's physics, as Clanker ATV's crashes are, since nothing else in this game is.

## Slides

- A slide goes under what has 8.4 units (1 m) or more of room, `LOW` in `src/slide.rs`. A run wants 14.4.
- It keeps the run's speed and loses 26 units a second each second: some 43 units (5.5 m) from a full run on the level. Down a slope it gains, to 95 at most, and what it has over the run's speed is lost a little at a time after it, as off a bar.
- Under something low one stays down whatever is held, and goes on at a crawl once the speed is gone, so nothing low holds anyone.
- A jump out of it is as high as any. Near something low it is a vault. Off an edge it is a fall like any other, and hands catch once drop is let go. Up a ramp and off its end it throws one up a little.
- Drop held on to the ground after a jump goes on as a slide.

## The dive

`src/dive.rs`. A fresh press of sprint in the air lays the body out head first, and what has to fit through is then a ball 4.8 units (0.6 m) thick and as wide, `DIVE`, where a jump wants 14.4 (1.8 m).

- **It is a commitment.** Hands take no ledge and no bar and feet no wall until it is over. It turns by 0.7 radians a second and no more. It wants the roll press, in the last 18 steps as ever, at any height: with none the body goes limp, laid out as it was, and is up again in about a second.
- **It is no better jump.** What lies flat has further to go down, so it is sent down for it, `dive_down`. A dive lands where the jump would have, or up to a tenth short of it for an early press. Over a gap a jump gets further than any dive, since hands take the far edge.
- **It keeps the speed,** also through the roll. From standing it goes at 26.
- **The limits of a fall hold.** With a roll 14 m, counted as any other fall, and past that nothing helps. Water is soft.
- **It is led in.** What it meets up to 2 units off a gap it goes round, `dive_nudge`. What it meets askew it slides along. Square on, it is thrown down.
- **A sill or a low floor does not stop it.** Over one it goes on with what a slide would have left.
- **It never holds anyone.** One who comes to rest where there is no room to kneel goes on along on their front, `Mode::Crawl`, the way the stick says, or by themselves with nothing held, and out of a hole in a wall into the air. So does a slide now that ends at a window.

## Under a bar

`src/under.rs`. Drop pressed in the air, up to 12 steps before hands get to a bar, is the way under it: hands on the bar, legs through first, let go once the head is through, and on running with 6 units a second more.

- **The press may be a little off,** since 2026-12-30, after the owner often ended up in the wall below the bar. Held, it counts till hands get there, however early it was. With the jump or up to 3 steps before it, `WITH_JUMP` in `src/runner.rs`, it counts as one in the air, where it was a slide and nothing more. And one who presses late, up against the bar or the wall already, is brought up to 2 units back, `BACK` in `src/under.rs`, for the room to come down to the gap: the speed they came at is still there for 12 steps, as for any move.
- **How much that is,** `cargo run -q --release --example unders`, at the 13 bars of the areas from every jump 6 to 30 off that gets there, straight on and up to 20 degrees off it: a tap may come in 18 steps, 0.30 s, where it was 13, 0.22 s, and a press that is held in 22 or more. Of the presses up to 6 steps too early or late for it before that were stopped by the wall, four in five now make it, and none that made it is lost.
- **What is still no press at a bar:** a slide begun 4 steps before the jump or more, a slide off an edge, and drop held since hands let go of something.
- No number of `[moves]` changed and no way under is faster than it was, so the times of races stand.

- **What is a bar for it** is asked of the ledges as it is pressed: up to 3.2 thick and wide, 5 to 18 units over the feet, 10 ahead at most, come at within 53 degrees, at 25 units a second or more. Rails too low to swing on are, and so are the bars one swings on.
- **It does not begin unless it ends well:** all of the way is looked at first, with room to stand up behind it. Where there is none the press does what it did.
- **It gets in nothing's way.** With no press hands take a high bar and swing, on a bar drop lets go, and on the ground it is the slide.
- Held on, drop is a slide as feet are down again.

## What the view does

`src/camera.rs`, written 2026-12-26 after the owner found the camera on a short vault jarring. `Eye` is in the `Seat` and goes a step after the runner. No move reads it, and no time is older for it.

What was wrong, `cargo run -q --release --example camera`, in units and units a second:

- The eye was fixed to the body. Over a wall of 7 it went from level to 59 up in one step, up by all of the 7, and down again. Now the most that its speed changes in a step is 15, and it goes up by 4.
- A vault took a step to begin and most of one to end in which the runner went nowhere, so the picture stood still twice in each. The runner still does, since their moves are as they were, and the eye goes on at the speed of the run.
- On a bar the eye was where the head of an upright body is, 16 units to and fro, twice as far as the head of the figure goes. Now it is within 1.6 of that one.
- Seen from behind, the bar that one hangs from came between the head and the eye twice in each swing, and three or four steps long the view was at the runner's neck. `behind` sees past a bar, and past any other. A wall still brings the eye in.

What says how much, in `tuning.toml`: `camera_vault` and `camera_swing`, the part of the body's way that is seen, and `camera_ease`, how long a change of speed is taken up for, which is also for jumps, landings, kerbs and catches. At 1, 1 and 0 the eye is the head, as it was. What goes on at one speed is not behind, so a fall is seen where it is: at most 2 units off, the start of a jump 1.

Through one's own eyes the shoulders are held under the eye and behind it, `figure::arms`, as they would else be before it.

Left as it was: a post, a corner or a low roof that comes between the runner and the eye behind brings it in at once and lets it out at once. Along the lines of the island that is once in some two and a half seconds, mostly for less than a third of a second. Leaves are no solid, so the eye may be in a bush: by the first of the park's three bars it is.

## Sizes, for whoever builds a place

In units, 8 to a meter. The ground is where the jump is from.

| | Least | Good | Easy |
|---|---|---|---|
| A slot for a dive, high | 5 (0.63 m) | 6 | 7 to 8 |
| The same, wide | 5.2 | 7 | 10 or more |
| Its foot, over the ground | 3 at a run, 6 at a sprint | 8 to 14 | 10 to 13 |
| Behind it, to land and roll | 45 at a run | 60 | 95 at a sprint, to the next slot |
| Under a bar, from the bar down to what is below it | 5 (0.63 m) | 6 | 7 or more |
| The top of that bar, over the ground | 11 | 14 to 27 | 15 to 18 |
| Behind the bar, clear and high enough to stand in | 9 | 12 | 25 |

A jump or a vault gets over what is lower than some 24, so a slot or a frame wants something over it: a board 4.2 over the bar leaves hands their room, and no one fits through there. A slot whose foot is on the ground and that is 8.4 high or more is a slide's.

Name a place in its area with `b.trick`, `By::Dive` or `By::Bar`, and `tests/areas.rs` holds it to being made by that move and by no jump.

## Bars are found, not marked

`src/bar.rs` finds them from the ledges, which are found from the triangles. A bar is two ledges back to back, no more than 3.2 units apart, where what is between them is thin and a body has room to hang under it and swing a little each way. Rails on posts, pipes between roofs, scaffold poles, beams over lanes and the arms of a mast are all bars. A thin wall is none, a rung on a wall is none, and one with another right under it is none. Under a thick pipe the body hangs lower, `Bar::low`, so that it swings clear of it.

The finder has 69 bars on the island, and none had to be marked: `cargo run -q --release --example bars` lists them. A round pole is found where its mesh has a top flat enough for a hand, and one that is steep is not a bar.

## Choices made while building

| Question | As built | Where |
|---|---|---|
| Do low things take a press? | Not up to 9 units. 0 leaves it all to jump | `vault_self` |
| Do hands catch by themselves? | Yes, ledges and bars alike. `true` makes both wait for jump to be held | `catch_held` |
| Do feet go on a wall by themselves? | No, jump is held | `wall_hold` |
| How long is a wall run? | 60 steps at most, and it sinks | `wall_steps`, `wall_gravity` |
| How high up a wall? | An edge at 35 | `wall_up` |
| How fast is a swing? | There and back in 1.5 s at its widest, where it was 2.25 until 2026-12-25 and too slow for the owner. `swing_gravity`, `swing_pump` and `swing_rest` go with it: for one that is as strong and quicker, the first two go up as the length goes down | `swing_length` |
| What does letting go of a bar add? | 24 units a second along the swing, 18 until 2026-12-25 | `swing_kick` |
| How steeply does one leave a bar? | At 46 degrees at most, however late the press. Later is no further, and came so high at the next bar of a row that hands climbed on to it | `STEEP` in `src/bar.rs` |
| How far is a fall that costs nothing? | 56, or 7 m. 0 takes falls out of the game | `fall_safe` |
| And with a roll? | 112, or 14 m | `fall_roll` |
| How well timed is a roll? | Within 18 steps, 0.3 s | `roll_early` |
| How long is one down? | 36 steps, and 20 to get up | `down_least`, `rise_steps` |
| How far is a slide? | 43 units on the level, and 84 from a sprint | `slide_ease` |
| Does a dive go by itself where a gap is ahead? | No, it is a press | `SPRINT` in `src/lib.rs` |
| Is a low dive soft? | No, each wants a roll | `end_dive` in `src/dive.rs` |
| How well aimed must a dive be? | Within 2 units of the gap | `dive_nudge` |
| What does the way under a bar add? | 6 units a second | `under_kick` |
| Is a sprint held or switched on? | Held, and nothing limits it | `SPRINT` in `src/lib.rs` |
| How fast is it? | 68, over the run's 50. The run's own number takes it out | `sprint_speed` |

## Where to try each

Put a name from the first column at `start` in `tuning.toml` to begin there. Each place is named in the code by `b.trick`, and `cargo run -q --release --example lines -- named` says how often a scripted runner does it.

| `start` | Vault | Along or up a wall | Swing | Slide | Dive | Under a bar |
|---|---|---|---|---|---|---|
| `street` | | | The light over the walk (hard) | | The works in the road | The barrier at the end |
| `hill` | Over the walls of the square | The whitewashed wall (hard) | | | The window in the old wall | The beam on the terrace |
| `medina` | | Over the dye vats, up the low house | | | The hole in the town wall | The loom |
| `roofs` | | Up the lift house | The pipe in the lane (hard) | | The shutter in the back lane | The pipe over the vent |
| `site` | | The sheet piles over the pit | The two poles over the pit | Under the boards by the fence | The gap in the hoarding | The pole over the bricks |
| `harbor` | A jump off the quay wall (wild) | | The boom over the dock (hard) | Under the box on blocks | The slot on the quay | The pole on the quay |
| `concrete` | The low walls in one run, down the rails | The leaning wall, low and high, and the back of the flats | | The undercroft | The slot in the wall | The rail over the low wall, and over the gap and under the rail (hard) |
| `park` | The row of low walls | The painted wall (hard) | The three bars | The three gates, and the slide of the playground | The two letter boxes | The three frames |
| `cliffs` | | The fin (hard) | | | The eye in the slab, and over the gap and through the slab (hard) | The driftwood |
| `wood` | Over the cut trunks | | | Under the fallen trunk | Between the slabs | The branch over the stone |
| `canyon` | | The red fin | The two wedged trunks | | The slot in the red wall | The old gate |
| `garage` | Over the barrier | From wall to wall: the lane round its foot, the long lane, the canal, the four lanes of the wall stair, and the panels in the sea (wild) | The bar over the hole | | Through the van | The height bar |

What says nothing is easy, and is done at a run.

The park has all of them within a few steps, and is the place to learn them. With the park ahead, the three gates are to the right of its start. To the left are the two letter boxes, slots of 1 m and 0.9 m to dive through with a roll between, and behind the painted wall three frames, each a bar over a low wall, to go under feet first.

The computer at home has a lesson for each of them, `docs/home.md`.

To try a fall: `start = "tower"` and climb, or `site`, whose floors are at 24, 48, 72 and 96, so the first two are free, and the others want a roll.

How far each gets one, from edge to edge, at a sprint, at a full run, at nine tenths of it and at three quarters:

| | Sprint | Full | 0.92 | 0.75 |
|---|---|---|---|---|
| A jump | 70 (8.75 m) | 52 (6.5 m) | 47 | 40 |
| A jump off a vault | 74 | 56 | 52 | 44 |
| A swing on a bar half way | 96 | 72 | 68 | 58 |
| A run along a wall | 126 (15.75 m) | 100 (12.5 m) | 92 | 74 |

Those rows go by the jump to the bar too, which is what limits them. Off the bar alone, from under it to feet on the level they jumped from, it is 34 units (4.2 m) for a press a little after the lowest, 38 (4.7 m) half way up and 41 (5.1 m) at best: some half a meter more than until 2026-12-25. `cargo run -q --release --example swings` measures that, and how long a swing takes.

**The areas are made for the sprint.** What is easy is for a run, and what is hard or wild wants the sprint and a press at the right step: `docs/places.md`, "The areas", and the sizes at the top of `src/areas/mod.rs`. What each move is for wants that move: no jump at a sprint does any of the 62 places in the table, but for the lanes that have a floor, which one can as well run through. `b.flow` names a long line of one move after another, and `tests/explore/flows.rs` runs it.

## Checked, and not

- `tests/flow.rs`: each move alone, from many distances and angles, by presses early and late, and the joins: a vault into the next, off a vault, a wall into a catch, a kick from wall to wall, a bar into a bar, a bar into a wall. The same press in the same place ends the same.
- `tests/falls.rs`: slides under gaps of every height from anywhere, what is under something low, slopes; a landing from each height with a press at every step before it; some 2,600 falls too hard, over walls, steps, slots and edges, all up again; hands at the fastest fall.
- `tests/sprint.rs`: how fast, how soon, what keeps it, catches and thin walls at it, the keys, and the view.
- `tests/camera.rs`: vaults over walls of 4 to 9, a run and a sprint, that nothing jerks and none is seen by less than a third of its height; swings, catches and letting go at each step; that the eye is with one who runs, jumps and falls, never in a wall, along the lines of the island too, and never brought in by a bar.
- `tests/dive.rs`: when a press is a dive, how far it goes, slots of each size from where a jump and a press are early or late, the roll and its limits, that it holds nothing, the way out of slots that are long, closed or high up, some 1,700 dives into heaps of blocks and 11,700 all over the island with anything held after, all up again. Bars from 14 to 22 up over walls of each height, by presses early and late, with the jump, held from far off and up against the wall, and 7,000 ways under what is thin on the island, each with room to stand at its end.
- `tests/together.rs`: four who dive and go under bars from every start, 440 dives and 65 ways under a bar, over the late link, end on one world.
- `sim fuzz`: 780 runs from the street and every area with dives in one press of five, none failed.
- At a sprint, too, all of every area is climbed and left again, with no one stuck (`tests/areas.rs`, `--ignored`, four minutes), and every line and trick is made. Two of the four in the rollback matches sprint.
- Four players who hold anything at all, a sprint for seven tenths of it, a minute each, 900 times over the island: a body is in something for a moment, under a second, no more often than with no sprint, at the same few rocks.
- `tests/areas.rs`: a scripted runner does each of the 62 places by its own move, and a jump alone does none of them, at a run or at a sprint: the lanes with a floor between their ends at one height, the long lane, are left out of that. In a lane from wall to wall one run along a wall does not do it either. The easy ones are made at nine tenths of a run, the hard ones at no run, and the two wild ones not at nine tenths of a sprint. All of the island is climbed and left again.
- `tests/together.rs`: four players at once who slide, roll and tumble all over the island, 650 slides, 80 rolls and 200 falls, and four at once at each place in the table, over a late link that loses packets, end on one world. In those matches there are some 300 vaults, 50 runs on walls and 40 swings.
- Four players who hold anything at all, a minute each, 480 times over the island: 43,000 slides, 870 falls and 380 rolls, no one down for more than 101 steps, and a step of all four takes 0.011 ms. In one of them a body was squeezed under a boulder in the wood for a few steps, a hair into the ground, and hopped out: that was so before and is left.
- `sim fuzz`: 900 runs of random input from the street and every area, none failed. Random input is seldom under a bar, so swings rest on the tests above.
- **No person has played it.** How a move feels, whether 8 steps of holding is right, whether a vault with no press is welcome, and whether the camera is good along a wall are for hands to say. Nor was it played in a window, in a browser or with a gamepad here.
