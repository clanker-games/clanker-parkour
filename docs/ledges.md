# Ledges

How the game finds, makes and grabs ledges, and what is still open. Written 2026-12-23. The numbers a person tunes are in `[moves]` of `tuning.toml`. 8 units are a meter.

## What it does

**Finds them.** `src/ledge.rs` reads the triangles of everything that stands still and gives every edge a hand can hold. No one marks an edge, in a mesh or in code, and nothing asks which building or prop it is. An edge is a ledge where the top goes 0.8 units in or more and is no steeper than 45 degrees, nothing lies on it or close over it, and the ground past it is 4 units down or more. Each is then cut to where that holds, joined with what goes on from it in one line, and linked at its corners. On each ledge is what it is good for: `hang`, `stand`, `depth`, `drop`.

**Makes them.** `src/town.rs` builds six kinds of building from a kind, a place, a turn and a number of floors. It puts bands, sills and lintels where a wall would have them, never more than a hop apart and the first where a standing jump reaches. The finder then finds them as it finds any other. `Kind::Blank` has none, to show the difference.

**Grabs them.** `src/runner.rs` is a runner: run, jump, catch, hang, go along and round corners, climb, hop to the next one up, leap along or back off the wall, drop, and go down over an edge to hang.

## Where it lives

All of it is in the game and none in the engine, which was not changed. The engine's way is that a game or a toy writes a thing for itself first, and it moves over when a second game wants it. `geom.rs` and `ledge.rs` name only the engine's vectors and nothing of this game, so they can move as they are.

The runner is not a body of the engine's physics. The town never moves, so it is worked out once and kept out of the state, as the engine's guide says of a land. A match then copies and steps again only the runners: the whole state of four is under 8 KB. When things in the city move, a crate or a lift, they want the physics beside this.

## Choices made while building

Each can be changed, most by a number.

| Question | As built |
|---|---|
| Does it catch by itself, or only while a button is held? | By itself, when the stick or the body is at the wall. Holding drop catches nothing. `catch_held` in `tuning.toml` makes hands wait for jump to be held. |
| When does it catch on the way up? | It waits until the jump is nearly spent, so a jump that clears an edge lands on it with its speed. |
| What does a push at the wall do? | Climbs after a quarter of a second, `push_steps`. 0 leaves it to jump alone. |
| What does jump do on a ledge? | Up over it where there is room to stand, and a hop where there is not. Held to a side it leaps along, held back it leaps off. |
| Do friends get in each other's way? | No. Any number hang in one place, and no runner's step reads another's. |
| What does a fall cost? | Up to 7 m nothing, to 14 m a roll, `docs/moves.md`. Out of the town is back to the start. |

## Open, and the owner's

1. Catching by itself, or only with a button held. By itself is easier, and a button gives more to master.
2. Seen from behind or through the eyes. Both are there, `V` in the game, and the moves are the same in both.
3. Friends passing through each other on a ledge, as now, or making room. Making room would move a friend who did not ask to be moved.
4. A limit to how long one hangs. There is none, which suits a place to hang about in.
5. What comes next. Vaults, wall runs and bar swings are done since 2026-12-24, `docs/moves.md`. Friends giving each other a hand up is one that is left.

## Checked, and not

- `tests/ledges.rs`: which edges are ledges, on boxes turned every way, wings, a pitched roof wound at random, a tower, buried and flush things.
- `tests/moves.rs`: every move on a ledge, 125 jumps from as many places, all caught, and what is left alone.
- `tests/town.rs`: every building made to be climbed is climbed from the street to its roof by presses alone, on the street and twelve more by a seed.
- `tests/together.rs`: two, four and eight friends over a late link that loses packets end on one world, hands on the same ledges.
- `tests/areas.rs`: runners sent over the whole island by presses alone (2026-12-24, `docs/places.md`). It found cracks between rocks that held a body with nothing underfoot, so a runner now hops out of one, `hop_out`.
- `sim fuzz`: some 1,000 runs of random input found one fault, a step off a gable that put the body in the roof, fixed and kept in `scripts/regressions/`.
- On the machine it was built on, a town of ten buildings has its 787 ledges found in about 0.13 s, and a step of four runners takes 0.003 ms.

No person has played it. It was never opened in a window, heard, held on a gamepad, or run on Windows, in a browser or between two machines. Whether a jump, a catch and a climb feel right is what no test here says.

Known: a hop only finds a ledge nearly straight over it. The camera behind comes close when something stands behind the runner. The finder takes about 9 ms a building, and 0.9 s for the island and the underground, 9,830 ledges. It looks from as many threads as there are cores, up to eight, so on four cores the player waits 0.3 s; a browser has one thread and waits for all of it. A city of hundreds wants it done ahead and kept as a file, as the engine does with baked light. A ledge on a thing that moves is not found.
