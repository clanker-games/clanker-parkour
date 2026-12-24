# Moves

Vaults, wall runs and bar swings: how each is done, which one it is when two are possible, and what is still open. Written 2026-12-24. Ledges are in `docs/ledges.md`. The numbers are in `[moves]` of `tuning.toml` and can be changed while playing. 8 units are a meter.

## How each is done

| Move | Keyboard | Gamepad |
|---|---|---|
| Vault | Run at something low. Up to 9 units (1.1 m) it needs no press. Up to 12 (1.5 m), press Space near it | Run at it. A for the higher ones |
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
- A run up a wall always gets feet to the same height, 18 units over where they last stood, so hands hold an edge at 35 (4.4 m). A jump alone holds one at 24.
- A run along a wall is some 45 units (5.5 m) and sinks as it goes. It ends with hands on whatever is there, on the same wall or ahead.
- The same wall is not run on twice before standing or holding something. Two walls that face each other can be run from one to the other for as long as they go on.
- No jump off a wall goes higher than 24 units over where they last stood, so a narrow lane is no way up a building.
- A wall saves no jump that was too short: feet do not hold for one who falls fast, and half of a fall's speed stays.

## Bars are found, not marked

`src/bar.rs` finds them from the ledges, which are found from the triangles. A bar is two ledges back to back, no more than 3.2 units apart, where what is between them is thin and a body has room to hang under it and swing a little each way. Rails on posts, pipes between roofs, scaffold poles, beams over lanes and the arms of a mast are all bars. A thin wall is none, a rung on a wall is none, and one with another right under it is none.

No bar on the island had to be marked. A round pole is found where its mesh has a top flat enough for a hand, and one that is steep is not a bar.

## Choices made while building

| Question | As built | Where |
|---|---|---|
| Do low things take a press? | Not up to 9 units. 0 leaves it all to jump | `vault_self` |
| Do hands catch by themselves? | Yes, ledges and bars alike. `true` makes both wait for jump to be held | `catch_held` |
| Do feet go on a wall by themselves? | No, jump is held | `wall_hold` |
| How long is a wall run? | 60 steps at most, and it sinks | `wall_steps`, `wall_gravity` |
| How high up a wall? | An edge at 35 | `wall_up` |
| What does letting go of a bar add? | 18 units a second along the swing | `swing_kick` |

