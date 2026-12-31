# Home, outfits and training

The owner asked for a home in the city to start at, where one changes outfit and colors, and a computer there that takes one to small training levels for each technique. What was built, what was decided on the way and what no one has checked. Written 2026-12-24.

## Home

`src/home.rs`. A loft at the east end of the street, one for the whole crew, `start = "home"` in `tuning.toml` and the default. Every other start still works.

- Out by the door, a window, or up over the beds and through the hatch to the roof. A box by the door and bands on the front are the way up from outside. The little house on the roof is there to find it by.
- Beds for four, two sofas for the rest, a kitchen, clothes on a rail. What feet and hands meet is in `build` and is a part of the town, so `tests/areas.rs` climbs it with the street. What is only seen is in `dress`, and what gives light in `draw`.
- `Thing` is what can be used: the mirror and the computer, each with the place one stands at. Within 13 units the prompt shows and `use` opens it.

## One who is new

Someone played and found neither the computer nor the mirror: both are behind one who starts, and the prompt shows only right before them. So the owner asked (2026-12-26) that the computer is open for whoever has never used it.

- **The computer is open** half a second after they come in, with the first place picked. `a`, Enter or a click starts it. "Just play" closes it: `b`, or `use`, a click, or its own row, which is the one over the first and under the last. `Menu::greets` is this one, and `Seat::welcomes` opens it.
- What is held as it opens chooses nothing until it is let go of, and nothing at all does for a quarter of a second, since who is new runs and jumps at once.
- It is in their own seat, as any menu: friends run on, and do not see them until they move. A round of tag begins without them.
- **The signs**, `sign` in `src/menu.rs`, TRAINING and OUTFITS, are over what they have not used, before their eyes alone and only in the house. One that is out of the picture has its name at the side to turn to, as both are at the start. Each is gone once they have used the thing, `Used`; a training place from the open computer counts as used, and Just play does not. They took the place of the small names that were over both things for everyone, always.
- **Who is new** is whoever has nothing kept that says they have played: no place learnt, no outfit chosen, no radio tuned, and the computer not closed before, `Kept::is_of_one_who_played`. A save with nothing in it is no proof: in a match v0.5 kept one for everybody in it as soon as anybody did a thing worth keeping. Old saves open as before; who learnt a place or changed an outfit has no sign over that thing, and another sees its sign until they use it once.
- **What is kept comes in a moment after its owner**, with their first steps in a match. A save that is on its way is waited for, `OwnIn::is_coming`, and with none begun in half a second there is none on the device, signed in or out, on a computer or in a browser. One case is left: signed in on a new device, whose save is still in the cloud. The front reads the cloud before most are through it; when it comes later, the open computer shuts by itself, unless they have begun to choose. That needed nothing of the engine.
- `met`, `used` and `dressed` in `Kept` are this. `dressed` is whether they ever chose what they have on: "Just play" keeps something for everyone now, and without it all who never dressed would come into a match in one and the same outfit. Of two devices, one where no outfit was chosen does not take the place of one where it was.
- Only for `start = "home"`. `welcome` in `tuning.toml` is `new`, or `always`, to see what a new player does, or `never`, for a script. `cargo play --out out/new` is new as well, as a save is in that folder.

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
| Run | 2, below |

- Everything goes with everything. The eight of `FIRST` are what each seat begins in, the first four of them the friends as they were.
- **No two friends who are in have a top of one color**, so that they can be told apart from across the island. A color a friend has on is crossed out, and one who comes in with it is given the next free one.
- A solid cannot be painted anew as it is drawn, so each shape is baked in each color, 468 of them, 2.5 MB of text that is read in 0.05 s.
- **What one has on and has learnt is each player's own** (the engine's `OWN_SAVES`, its A204). It goes with them into every match, one that is on already too, and what they change or learn there stays theirs. The owner's word, 2026-12-24, who turned down a saved world a group for it.
  - Signed in, it is in their cloud save, so it is there on another computer or in the browser. Signed out it is kept on the device, and goes up at the next sign-in. There is no title screen and nothing is asked.
  - Of two devices that changed it apart, the newer outfit stays and the places learnt on either.
  - `Seat::chosen` is what they put on themself, which is what is kept. `Seat::look` is what they have on, which differs only where a friend has their top's color: a color given by the game is never kept in place of theirs.
  - What comes in with a friend is held to what there is to wear, `Look::mended`, and what is no outfit is dropped.
  - A place's half-done steps are not kept. What is, beside this, is "One who is new" above.

## Two ways to run

The mirror's last row, `Row::Run`, for anybody in any outfit. The owner was told that the one run there was did not suit every body, and asked for one that looks more normal for parkour, or a choice of both (2026-12-26). `Style` in `src/pose.rs` is which it is, and each is a `Carriage`, a list of numbers, so a third is one more list.

- **Athletic** is new and what everyone begins with. **Light** is the run there was, to the pixel. The names say how they look and not who they are for.
- What read as off in the old one, frame by frame, most from behind, where the player's own camera is: feet that came down 14 cm apart under hips 28 cm apart, so nearly on one line with the thighs together; elbows held in to the ribs, at a run inside the shoulder; hands that came in to the middle of the chest; hips and shoulders that turned 11 and 19 degrees each way against each other, with hips that tipped at each step; and forearms that opened and shut by 53 degrees. Bounce, stride, lean and the way feet land were not it.
- The new one has feet 25 cm apart or more, elbows clear of the ribs, hands that stay on their own side from hip to chest, elbows bent at about a right angle all the way, hips and shoulders that turn 4 and 8 degrees, no tipping, a knee that comes a little higher and a little less bounce. The walk is wider and stiller in the same way.
- **It is only seen.** Steps are as long and as quick in both and are heard at the same moments, and no move reads it, so no speed, distance or time is another and no race's time becomes old: `how_one_runs_is_only_seen` in `tests/figure.rs` plays the same buttons in both.
- It is `run` in `Look`, so it is kept, goes along into every match and is seen by friends as an outfit is. An outfit kept by v0.5 or before does not say, and gets Athletic: that is a change for whoever liked the old one, who picks Light once.
- On that row one runs on the spot before the mirror, before one's own eyes alone. Friends see one stand there.
- A run along a wall is held as one runs on the ground. Jumps, vaults and the rest are the same for both. The pale one who shows a lesson runs Athletic, and a pale runner in a race as whoever it was did, `Run::style`: Athletic for a time from before.
- `cargo run -q --release --example gaits` draws both side by side, from behind, the side and the front, with those numbers, and `-- clip` a film of them.

## The menus

`src/menu.rs`. A menu is in its player's own `Seat`, and no step waits for it: the others run on. The mouse has no place on the canvas in this game, as it turns the view, so a menu has a pointer of its own that the same counts move. Arrows or a stick go through the rows and a click, `a` or a gamepad's A chooses. A button that closes a menu is no move until it is let go of.

**A menu is no time played**, of the one whose it is: `Game::in_play`, for the time the launcher shows (the engine's A226). The owner, 2026-12-30: "can we show time played for each game? i don't want just how long it was opened, because if i pause a game or i am in the menu, it should not count that as play time", and "Do the rest". The phone counts, as races, tag and directions are played by it, and so does a training place.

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
- `tests/figure.rs`: both runs, that feet which are down stay, that the foot which is up is the one that goes ahead at every speed from a walk to over a sprint, bones, and no jump from pose to pose.
- `tests/newcomer.rs`: the open computer by keys, by the mouse and by what is held as it opens, that it comes once, the signs from the start and from the door, saves of v0.5, two devices, a cloud that is late, and a match of two who are new and two who are not, over a late link.
- The open computer, Just play, a second start without it and Start training were done once by keys in the window of `cargo play` on Linux, with no graphics card. Not in a browser, by touch, with a gamepad, or signed in, and no person who is new has seen it: whether they read it, and whether 12 names at once are too many, is for them to show.
- `tests/home.rs`: the mirror and the computer by keys and by the mouse, friends who run on meanwhile and see the change, tops apart, what is kept, and everything there is to wear.
- `tests/together.rs`: four who dress, train and go home over a late link that loses packets end on one world. Three with things of their own at home, and a fourth who comes in with the match on, all have them on every one of the four, and each keeps theirs alone.
- Random play, 14 million steps from home and 7 million in the training places: no body is ever in a wall there. The few squeezes left are at spots of the island where they were before.
- `cargo run -q --release --example seen` draws what a player sees of all of it to `out/seen/`, `--example looks` the outfits, and `--example drills -- 3` what the one who shows the fourth place does.
- **No person has seen the two runs move in the game.** They were judged from pictures and a film.
- **No person has played it**, nor was it opened in a window, on a graphics card, in a browser, with a gamepad or on two computers here. Whether the steps are clear, whether the pointer feels right and whether being put back is fair are for hands to say.
- The hints name jump by the first key of the engine's `a`, Z, though the space bar does it too. The first jump says so in words.
- `tests/explore` picked the ways it tries by a count that places out of the area had a part in, so a change to home could lose it a mark far off, the crane's cab. The count is now of the places it goes on from.
