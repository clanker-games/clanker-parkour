# Home, outfits and training

The owner asked for a home in the city to start at, where one changes outfit and colors, and a computer there that takes one to small training levels for each technique. What was built, what was decided on the way and what no one has checked. Written 2026-12-24.

## Home

`src/home.rs`. A loft at the east end of the street, one for the whole crew, `start = "home"` in `tuning.toml` and the default. Every other start still works.

- Out by the door, a window, or up over the beds and through the hatch to the roof. A box by the door and bands on the front are the way up from outside. The little house on the roof is there to find it by.
- Beds for four, two sofas for the rest, a kitchen, clothes on a rail. What feet and hands meet is in `build` and is a part of the town, so `tests/areas.rs` climbs it with the street. What is only seen is in `dress`, and what gives light in `draw`.
- `Thing` is what can be used: the mirror and the computer, each with the place one stands at. Within 13 units the prompt shows and `use` opens it.

## Buttons

Two actions, both named in the game by whatever the player has bound: `use`, E or a gamepad's X, and `home`, H or LB.

- In a training place one press of `home` is enough. Out on the island the first press asks and a second within 2.5 seconds goes, since a slip would cost a climb.
- `use` in a training place starts the step anew. After the last step it goes on to the next place.

## Outfits

`src/look.rs` is what there is, `src/people.rs` its shapes.

| | Choices |
|---|---|
| Tops | 6, in 12 colors |
| Legs | 5, in 12 colors |
| Shoes | 12 colors |
| Hats | none and 5, in 12 colors |
| Hair | 6, in 8 colors |
| Skin | 6 |

- Everything goes with everything. The eight of `FIRST` are what each seat begins in, the first four of them the friends as they were.
- **No two friends who are in have a top of one color**, so that they can be told apart from across the island. A color a friend has on is crossed out, and one who comes in with it is given the next free one.
- A solid cannot be painted anew as it is drawn, so each shape is baked in each color, 468 of them, 2.5 MB of text that is read in 0.05 s.
- **What one has on and has learnt is each player's own** (the engine's `OWN_SAVES`, its A204). It goes with them into every match, one that is on already too, and what they change or learn there stays theirs. The owner's word, 2026-12-24, who turned down a saved world a group for it.
  - Signed in, it is in their cloud save, so it is there on another computer or in the browser. Signed out it is kept on the device, and goes up at the next sign-in. There is no title screen and nothing is asked.
  - Of two devices that changed it apart, the newer outfit stays and the places learnt on either.
  - `Seat::chosen` is what they put on themself, which is what is kept. `Seat::look` is what they have on, which differs only where a friend has their top's color: a color given by the game is never kept in place of theirs.
  - What comes in with a friend is held to what there is to wear, `Look::mended`, and what is no outfit is dropped.
  - A place's half-done steps are not kept, nor is anything else: a match begins at home as before.

## The menus

`src/menu.rs`. A menu is in its player's own `Seat`, and no step waits for it: the others run on. The mouse has no place on the canvas in this game, as it turns the view, so a menu has a pointer of its own that the same counts move. Arrows or a stick go through the rows and a click, `a` or a gamepad's A chooses. A button that closes a menu is no move until it is let go of.

## The training places

`src/drill.rs` is how one goes, `src/drills.rs` builds them. Each is a town of its own off in the sky, worked out in 2 to 4 ms the first time anyone goes, the same on every computer and in no state. Friends in the same one see each other.

| Place | Steps |
|---|---|
| Run and jump | to the gold square, over a beam, a gap, a longer gap, up the boxes |
| Ledges | climb one, reach one over a gap, let yourself down from one |
| Climbing | hop from edge to edge, go along one, go round the corners of a pillar |
| Sprint | hold it, a gap that wants it, two in a row |
| Vaults | low walls by themselves, a high one by a press, a jump off the top of one |
| Slides | under a gate, under two, out of it into a jump |
| Wall runs | up a wall, along one over a gap, and off it to the side |
| Bar swings | one bar, two bars |
| Falls and rolls | a fall that costs nothing, one that wants a roll, one that hands stop |
| The dive | a slot, two slots |
| The underbar | one, two |
| All of it | four stretches with a vault, a slide, a wall, a bar, a dive and a roll |

- Each step has a pad, a goal with an arrow over it, and one line of text, a step of the engine's `Lesson`. It is done when one stands at the goal **and** did the move: a gap got over some other way puts one back with "Once more, with a sprint."
- A fall puts one back at the pad at once.
- **A pale figure shows each step**, over and over: a runner by the game's own steps, moved by the step's `play`. So when a move is changed its lesson shows the change, and `tests/drills.rs` fails if it can no longer be done.
- To add one: a function in `src/drills.rs`, a row in `BUILD`, its text in `lessons!` and `ABOUT` in `src/drill.rs`, and `COUNT`. A lesson's name is in saves: never change one.

## Checked, and not

- `tests/drills.rs`: each step is done as it is shown, by a press up to 0.25 m early and 0.4 m late, at a sprint, and all twelve one after another by a player's own buttons from the computer on. Running on alone does only the five steps that want no press. From each place one falls, is back, and goes home.
- `tests/home.rs`: the mirror and the computer by keys and by the mouse, friends who run on meanwhile and see the change, tops apart, what is kept, and everything there is to wear.
- `tests/together.rs`: four who dress, train and go home over a late link that loses packets end on one world. Three with things of their own at home, and a fourth who comes in with the match on, all have them on every one of the four, and each keeps theirs alone.
- Random play, 14 million steps from home and 7 million in the training places: no body is ever in a wall there. The few squeezes left are at spots of the island where they were before.
- `cargo run -q --release --example seen` draws what a player sees of all of it to `out/seen/`, `--example looks` the outfits, and `--example drills -- 3` what the one who shows the fourth place does.
- **No person has played it**, nor was it opened in a window, on a graphics card, in a browser, with a gamepad or on two computers here. Whether the steps are clear, whether the pointer feels right and whether being put back is fair are for hands to say.
- The hints name jump by the first key of the engine's `a`, Z, though the space bar does it too. The first jump says so in words.
- `tests/explore` picked the ways it tries by a count that places out of the area had a part in, so a change to home could lose it a mark far off, the crane's cab. The count is now of the places it goes on from.
