# Sound and the radio

The owner asked for sound in the game, and for a phone, opened with I, that plays radio stations of different genres with no singing. What was built, what was decided on the way and what no one has checked. Written 2026-12-24.

## What is heard

`src/sound.rs` says which event plays what, where it is heard from, and which sounds last. What each is made of is `assets/sounds.toml`, and `scripts/foley.py` for the recorded ones. None of it is in the state, and no move reads it.

- **What a body does all hear**, from where it is, to 35 meters, `HEARING`: steps, jumps, landings, catches, vaults, kicks, slides and the rest, a sound for each event.
- **What one does in a menu is theirs alone**: the mirror, the computer, the phone, a step of the training done.
- **What feet are on is told**, `Ground`: stone, wood, grass or sand, metal, water. It is told from a part's paint and shape, so a new part has a sound by itself. A step is heard as `Gait` puts a foot down, so it is in time with the feet that are seen.
- A landing over 85 units a second is a heavy one. A jump on the level comes down at 57.
- **What lasts** is worked out from the state each frame: the wind, in a long fall alone, the sea from the side the shore is on, birds in the wood, the park and by the white houses, and a gull that is drawn overhead.
- **The underground has its own**, and nothing of the island is heard there: an old lamp hums to one who is near, `lamp_hum`, water drips into the trenches, `drip_1` to `_3` at `underground::drips`, and once in 55 seconds a train goes by a long way off, `far_train`. A step and a landing there are the same recordings with what the walls give back of them laid after, five times in a third of a second, each later, quieter and duller: `step_deep_1` to `_4` and `land_deep_1` and `_2`, made by `scripts/ring.py`. All that lasts is at least 4 decibels under a step as it is heard, which a test holds, so that a friend is heard over it. There is no wind in the tunnels: the owner found it bad on the ground twice. No one has heard any of these yet.
- **A round of tag** has eight sounds, all bars and bells: `tag_begins`, `tag_on`, `tag_you`, `tag_passed`, `tag`, `tag_joined`, `tag_left` and `tag_over`. Those in the round hear them wherever they are, and no one else does. No one has heard them yet.
- A training place is far over the town for the ear, `APART`, since all of them are about the same spot: a friend who is at another is not heard.

- **In the tag house** the sea is not heard, but by its doors, nor any bird.

## The phone

`src/phone.rs`. The action `phone`, I or a gamepad's LT, anywhere, a training place too.

- Up and down go through the stations, which play at once, and left and right are how loud. Or point and click. The button again, or any other, puts it away.
- One who has it out stands, as the same keys move them. The radio plays on with the phone away.
- It is in its player's `Seat`, so each has their own and it stops no one else. The station and how loud are kept with their outfit, the station by its name.

## The radio

`src/radio.rs` is the stations, `examples/music/` the songs: a file each, on one synthesizer, `synth.rs`. The Cafe alone is someone else's.

| | Station | Plays |
|---|---|---|
| 88.1 | ROOFTOP | lo-fi beats |
| 92.4 | NIGHT DRIVE | synthwave |
| 94.1 | THE CAFE | "The Cafe" by Zakiro |
| 96.7 | FULL SPRINT | drum & bass |
| 101.5 | THE STOOP | funk |
| 104.3 | HIGH AIR | ambient |
| 107.9 | COIN-OP | chiptune |

- The first station is on for one who has not touched the dial yet, the owner's word. Turned off, it stays off.
- One song a station, 43 to 75 seconds, that goes round without a seam. Six were written for this game as code: `cargo run --release --example music` makes all six, and `-- funk` one.
- The Cafe is the owner's find, from Zakiro's Free Casual Game Music Pack Vol. 2 on itch.io, which is free for commercial and non-commercial projects and asks for a credit: it is in `CREDITS.txt`. `scripts/song.py` cuts it to its 64 beats, as loud as the others. itch.io asks that no script fetch from its download pages: the owner downloads a pack.
- **A station goes on whether anyone listens or not**, by the clock of the match, so friends on one station hear the same bar.
- They are WAV files, 22,050 Hz and mono, 21 MB in all, since the engine plays no other music that long. That is most of what the game weighs. Fewer stations or shorter songs are the way to less.
- A song more: a file in `examples/music/`, a line in `SONGS` there, in `ASSETS` and in `STATIONS`. `Station::name` is what is kept, so it never changes.

## Recordings

All are in the public domain, CC0 1.0, and `CREDITS.txt` has where each is from.

- The birds and the gull are from the owner's other games.
- What was made of filtered noise and heard as raspy or windy is now cut from recordings: steps in grass and water, the jump, landings, the splash, the vault, the kick, a foot on a wall, the slide, the roll, the tumble, getting up, the way under a bar, the wind and the sea. `scripts/foley.py` has every cut, from which recording and how loud, and makes them anew: `scripts/foley.py vault` makes one. The recordings are from FSD50K, a published set of Freesound's clips with a licence for each, and only those of CC0 were looked at.
- What is heard over and over has a few of it, `step_soft_1` to `_4` say, and `one_of` in `src/sound.rs` picks by where it happened.
- Freesound, BigSoundBank, Kenney and OpenGameArt ask that no AI or script fetch from them. Take nothing there but by hand.

## What is checked

- `tests/sound.rs`: every event has a sound and every sound is used, steps are heard at a run and not from one who stands, each ground, friends from their side and not from another place, the sea, the wind, the birds, what is heard in the underground and that it is under a step, that two on one station hear one bar, and that the songs go round and are about as loud as one another.
- `tests/phone.rs`: the stations and how loud by keys and mouse, that one stands and the others run on, that every button puts it away and is no jump, and that it is kept.

## What the owner said

Heard by the owner on 2026-12-24, the first of each:

- Good: every sound of the phone, the menus and the training, steps and landings on stone, wood and metal, the heavy landing, the catch, the climb, the leap, letting go, running on a wall, the bar, flying off it, the tumble, the birds, the gull and all six stations. "Great" of synthwave, "nice" of ambient, "make this the default" of lo-fi.
- Good but too loud: the dive.
- Bad: steps in grass, "to much like a light tap to a snare drum", steps in water, the jump, landing soft, the splash, "to raspy and loud", the vault, "to windy / raspy", the kick, both of the slide, the roll, getting up, the way under a bar, the wind. The sea was "way to loud".
- Of them all: "Lots of them had to much raspy / windy to them". So no more air or cloth from noise: a recording, with little left over 2,500 Hz.

The recorded ones, heard later that day: all good but four. The wind and both of the slide were bad a second time, and one step in water of the four, which are now all of the one that was good. The sea, the splash and the dive are good as loud as they are now.

On 2026-12-25, in the game: "the concrete running sounds bad in game, the grass is not bad, but to loud, maybe just make all the grass sound but quiter for now. and the "click" when grabbing a ledge needs to go. make it a very quite thud". So one step, the one in grass, for all that is dry, 7 decibels down, and the ones in water 6 down to go with it. The steps on stone, wood and metal are in the history, `assets/sounds.toml` at 33d2b6b. The catch is a low thud from a recording, 15 decibels under what it was.

The owner's picks later that day, of six slides and four winds: of the slide "only the drop, then nothing", so `slide_in` and no sound that lasts, and of the wind "silent, but for a long fall". And of the climb: "can we remove the wind noise (or turn it down a lot), for lifting over a ledge?". It has no sound now but the catch before it and the steps after. "Pulling up from a ledge still makes a "wind" noise" was the hop from one ledge to the next, `leap`, which had air made of noise in it: it is now a sole off the wall from a recording, 12 decibels down.

And then: "the drop onto the ground sound is still a "click" noise we changed". A landing on stone, wood or metal, the heavy one, the tumble and a foot on a wall were still of the noise the steps had been, which is at its loudest within 2 ms. So there is one landing for all that is dry, as there is one step, `land_1` and `land_2`, the weight of a body from a recording with nothing left over 600 Hz, 6 decibels under the one on stone. `land_heavy` and `tumble` are the same two and three at once, 4 and 6 decibels down, and `on_wall` is a sole, 11 down. The bar keeps its hum, 5 down, and has no smack before it. `steep` in `tests/sound.rs` measures a click and holds all that a body meets to having none. No one has heard them in the game yet.

## Open

- **The underground's sounds are unheard.** If the ring of the steps is too much, `BACK` in `scripts/ring.py` is how loud each of the five is. A jump, a kick, a vault and the rest have no ring.
- **One step for all grounds is "for now"**, and so is one landing: those for stone, wood and metal are to be cut from recordings, not made of noise.

- The engine's menu has one volume for all sound. The radio has its own on the phone.
