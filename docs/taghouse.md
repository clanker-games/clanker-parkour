# The tag house

The owner's idea, 2026-12-30: "lets add a building you can go in that has 4 tall floors for indoor tag maps". What was built, what was decided on the way and what no one has checked.

## How to get in

It stands on land of its own west of the round garage, `src/areas/taghouse.rs`, 32 by 24 m and 33 up, brick with a color to each floor and TAG on all four sides. A sand path leads to it from the garage's road, past a signpost. Two doors, one south and one north, are 3 m wide and have nothing to open. `start = "taghouse"` in `tuning.toml` begins in the baths.

## The floors

Each is 8 m high, the garden 9, so that every move there is room for: hands take a wall up to 44 units, and the highest thing one climbs in one go is 26.

| | Color | What it is | How a chase goes there |
|---|---|---|---|
| 1, the baths | Teal | Open, round the pool. A wall of cabins on two sides with a hatch to dive through, benches and posts | One sees who is it from anywhere. The water slows, and the hatch is the way out of a row of cabins |
| 2, the stores | Orange | Racks in rows, with bays to go under and tops to run along, crates, a forklift, two bars over the shaft | Two floors in one: over the racks or between them, and a swing over the pool |
| 3, the rooms | Gold | Rooms with colored walls 4 m high, doors, windows to vault, tables and beds, two boards over the shaft | One hears nobody coming. Every room has two ways out at the least |
| 4, the garden | Leaf | Hedges, low to vault and high to hide, beds with trees, bars to swing on, boards to dive from | Short sight, soft corners, and the longest leap of all |

The roof is a painted court with a low wall round it, and in the round as well.

**From floor to floor**: two stairs, wide and at opposite ends, in the color of the floor they lead to; two climbs, over boxes from the baths, a stack of crates from the stores, and a chest and the rungs of a chimney from the rooms; and down the shaft through all of them, 10 by 7.5 m, with a pool at its foot. Water takes any fall, so one may leap in from the roof. To the roof there are the stairs alone.

**No end to be cornered in.** All of it is one half, and the same again turned half round, `twice`. A test stands one who is it on every other spot of the 7,000 and asks who is cut off: by hands and feet no more than a corner of four spots, on foot alone no more than 16, which is a nook by a stair.

## Tag in here

- **A round begun in the house stays in the house**, the roof as well. Everyone who plays is put on the floor of whoever starts it, so a floor is picked by standing on it. Whoever goes out of a door, or comes to the ground outside after a leap off the roof, is at the nearest door again with a flash, and it says why. So is one who joins from elsewhere on the island. They are still in the round, and it if they were it.
- **A round begun anywhere else is as it was**: it may run into the house and out again.
- **Who is nearest goes by floors**: one floor counts as 20 m, so the one who is it is not sent after somebody right over their head. The pointer says "1 floor up" or "2 floors down" in place of meters, and the edge of the picture beats only for one who is on the same floor.
- Everything else, the numbers too, is `docs/tag.md`.

## What was decided on the way

None of it is the owner's word but what is quoted above.

- One house with four maps that join, and not four maps to pick from: a chase may change floors. To keep a round on one floor there is nothing yet.
- Inside for the whole round. The other way, that one may leave, made the island the best place to hide.
- No race, no line of each kind: it is for tag. So it is not in `Area::ALL`, and `tests/taghouse.rs` holds it in place of `tests/areas.rs`.
- The palette is the island's own. Lamps are warm, and the light comes from the windows as well. In there no sun makes a shadow but one's own.
- The sea is not heard inside, nor the birds.

## How it is made

- `level` is how high a floor is, `floor_of` which one a height is on, `inside` whether somewhere is in the house, the roof as well, and `doors` where one is put.
- `taghouse::Side` is where the eye is: in the house, in its wall or outside. By it a town draws the furniture or leaves it out, and the bright panes from inside.
- `Round::inside` says that a round stays in, `Round::keeps_in` puts back, `Round::floors` counts what is between two. `Player::back` is how long it still says why.

## What it costs

On the cloud machine it was made on, four cores and no graphics card, by `--example time`:

- The island takes some 50 ms longer to make, 597 where it was 545, once when the game opens. It has 7,925 parts where it had 6,602.
- A frame from the street lists 5,308 things where it was 4,829, a tenth more, for the house is seen from most of the island. It is still listed in 0.4 ms. A frame inside the house lists 4,101, less than any street.
- The net of ways is 413 KB where it was 372.

## What is checked

- `tests/taghouse.rs`: that no one can be cornered, by the net of ways; four ways up from every floor and two to the roof; that a runner who tries everything at a run gets to all of it, is held nowhere and gets back to the start, and the same at a sprint, which is `-- --ignored` as it takes a minute more; leaps down the shaft from every side of every floor and the roof, at a run and at a sprint: of 552 who then steer for the middle 498 end in the pool, none of them limp, and the others on a lower floor or a bar. **Whoever does not steer mostly crosses the shaft** and lands on the floor below on the other side. That eight are put in the house and apart from a dozen spots on each floor; who goes out, leaps off the roof, joins or leaves; that a round begun in the street goes where it likes; who is nearest and what the pointer says; and that what is seen from each floor can be drawn.
- `cargo run -q --release --example taghouse` plays rounds of 3 minutes, four of each kind, with simulated players who know every way there is. How often it changed hands:

| Begun on | 2 players | 4 | 8 |
|---|---|---|---|
| The baths | 55 | 17 | 20 |
| The stores | 56 | 15 | 18 |
| The rooms | 54 | 17 | 15 |
| The garden | 58 | 17 | 19 |

  No round had no touch, the longest anyone stayed it was 14 to 59 s, and with four or eight all floors and the roof were used. It is a sign and no measure of people: these see through walls.
- That no race's times go old by it: each of the island's 22 was run on the island as it was before, and what is by that run is the same now, `Ground` in `src/older.rs`. The bed of the sea by the house had to be 4 units thinner for that, or Freight line's would have.
- In those rounds the view was brought in close behind the runner in 7 to 10 of a hundred steps, as at home. In the street it is 1.
- `-- shots` draws what those players see to `out/taghouse/`, and pictures of every floor were looked at.

## What no one has checked

- **No person has played it.** Whether a floor is too big for two or too small for eight, whether one finds the climbs, whether the view is good enough between racks and in the rooms, and whether being put back at the door annoys, only playing says.
- It was not seen in a window, in a browser or on a graphics card, and not tried on a gamepad. What is heard in there was not heard.
