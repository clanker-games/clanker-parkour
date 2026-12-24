# Moves

Vaults, wall runs and bar swings: how each is done, which one it is when two are possible, and what is still open. Written 2026-12-24. Ledges are in `docs/ledges.md`. The numbers are in `[moves]` of `tuning.toml` and can be changed while playing. 8 units are a meter.

## How each is done

| Move | Keyboard | Gamepad |
|---|---|---|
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
| Let go of any of them | Shift or C | B |

There is no new button. Jump tapped is a jump, and jump held is what puts feet on a wall.

## Which move it is

The same press in the same place always does the same thing, and nothing is drawn from chance.

1. **On the ground.** A press is a jump where the jump clears what is ahead, and a vault where it would run into it. So a press near something low is never a stumble.
2. **In the air.** Feet that land come first, then hands on a ledge or a bar, then feet on a wall.
3. **Drop, held, is none of them.**

What a player did not ask for:

- A vault with no press never goes over what has a long way down behind it, `vault_drop`: no one runs over the wall round a roof by mistake. A press does go.
- A tap of jump beside a wall never becomes a wall run. It takes 8 steps of holding, `wall_hold`, and a run.
- Letting go of a bar with the stick ahead never throws them back. If the swing is on its way back the press waits for it to turn, up to 24 steps, and then does nothing.
- A second press as a vault begins is the vault's own. Only once the hand is on it is a press a jump off it.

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

## Bars are found, not marked

`src/bar.rs` finds them from the ledges, which are found from the triangles. A bar is two ledges back to back, no more than 3.2 units apart, where what is between them is thin and a body has room to hang under it and swing a little each way. Rails on posts, pipes between roofs, scaffold poles, beams over lanes and the arms of a mast are all bars. A thin wall is none, a rung on a wall is none, and one with another right under it is none. Under a thick pipe the body hangs lower, `Bar::low`, so that it swings clear of it.

The finder has 67 bars on the island, and none had to be marked: `cargo run -q --release --example bars` lists them. A round pole is found where its mesh has a top flat enough for a hand, and one that is steep is not a bar.

## Choices made while building

| Question | As built | Where |
|---|---|---|
| Do low things take a press? | Not up to 9 units. 0 leaves it all to jump | `vault_self` |
| Do hands catch by themselves? | Yes, ledges and bars alike. `true` makes both wait for jump to be held | `catch_held` |
| Do feet go on a wall by themselves? | No, jump is held | `wall_hold` |
| How long is a wall run? | 60 steps at most, and it sinks | `wall_steps`, `wall_gravity` |
| How high up a wall? | An edge at 35 | `wall_up` |
| What does letting go of a bar add? | 18 units a second along the swing | `swing_kick` |

## Where to try each

Put a name from the first column at `start` in `tuning.toml` to begin there. Each place is named in the code by `b.trick`, and `cargo run -q --release --example lines -- named` says how often a scripted runner does it.

| `start` | Vault | Along or up a wall | Swing |
|---|---|---|---|
| `hill` | Over the walls of the square (easy) | The whitewashed wall (hard) | |
| `medina` | | Over the dye vats (easy), up the low house (easy) | |
| `roofs` | | Up the lift house (easy) | The pipe in the lane (hard) |
| `site` | | The sheet piles over the pit (easy) | The pole over the pit (easy) |
| `harbor` | A jump off the quay wall (wild) | | The boom over the dock (wild) |
| `concrete` | The low walls in one run, down the rails (easy) | The leaning wall, low and high, and the back of the flats (easy) | |
| `park` | The row of low walls (easy) | The painted wall (hard) | The three bars (easy) |
| `cliffs` | | The fin (wild) | |
| `wood` | Over the cut trunks (easy) | | |
| `canyon` | | The red fin (easy) | The wedged trunk (easy) |

The park has all three within a few steps, and is the place to learn them.

How far each gets one, from edge to edge, at a full run, at nine tenths of it and at three quarters:

| | Full | 0.92 | 0.75 |
|---|---|---|---|
| A jump | 52 (6.5 m) | 47 | 40 |
| A jump off a vault | 56 | 52 | 44 |
| A swing on a bar half way | 72 | 68 | 58 |
| A run along a wall | 100 (12.5 m) | 92 | 74 |

## Checked, and not

- `tests/flow.rs`: each move alone, from many distances and angles, by presses early and late, and the joins: a vault into the next, off a vault, a wall into a catch, a kick from wall to wall, a bar into a bar, a bar into a wall. The same press in the same place ends the same.
- `tests/areas.rs`: a scripted runner does each of the 22 places by its own move, and a jump alone does none of them, but for the sheet piles, where one in seven gets over. The easy ones are made at three quarters of the run, the hard ones not, the wild ones not at nine tenths. The gaps for a jump are as hard as before, also for one who holds jump all the way, and all of the island is still climbed and left again.
- `tests/together.rs`: four players at once at each of the 22 places, over a late link that loses packets, end on one world. In those matches there are some 300 vaults, 50 runs on walls and 40 swings.
- `sim fuzz`: 900 runs of random input from the street and every area, none failed. Random input is seldom under a bar, so swings rest on the tests above.
- **No person has played it.** How a move feels, whether 8 steps of holding is right, whether a vault with no press is welcome, and whether the camera is good along a wall are for hands to say. Nor was it played in a window, in a browser or with a gamepad here.
