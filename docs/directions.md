# Directions to a race

The owner's idea, 2026-12-26: "on the phone for a track, if you are not near it you can click "directions" or something and it gives you dotted lines on the ground towards it". What was built, what was decided on the way and what no one has checked.

## How it goes

- **On the phone**, on the page of races, the race one is on has two buttons under the list: `Go there`, which is there at once as it always was, and `Directions`. Left and right change between them, `a` presses, and a mouse clicks either. One who only presses `a` goes there, as before.
- **Gold dots** come up on the ground one after another, from one's feet along the streets, stairs and ramps to the first flag. A card says where they lead and which button takes them up, the flag is pointed at with how far it is, and each dot goes once one is past it.
- **Who goes another way** has them laid anew from where they are, after two thirds of a second off them by more than 4 m, or at once after going home.
- **Up on a roof**: the dots go to the foot of a wall that can be climbed and on from its top. Gold arrows go up the wall, over the gap or down the edge there, and a line of text says which: "Climb up here", "Jump over from here".
- **At the flag** they end, with a sound, and one is by the mark: `use` begins the race.
- **To take them up**: `phone` again. It comes out on that race with `Dots off` chosen, so it is `phone` and `a`.
- Only whoever asked sees them. To share a way with friends is left for later: the design the owner said yes to has it as a next step.

## What was decided on the way

- **Not offered** within 20 m of the first flag, which is in sight from there; at a training place, which is no part of the island; and to a race whose ground is gone. There the one button is `Go there`, as wide as both.
- **Asked for in a race**, that race is left: one asks to run somewhere else. A go at another race on the way hides the dots, and they are there again after it.
- **In a round of tag** the dots are there, and the arrow and the words are tag's.
- **A way is easy before it is short.** A climb costs as much as 16 m of running and more the higher it is, so a stair a little way round is better. So does a jump over a gap or a drop. Nothing on a way wants a sprint, a wall run, a swing or a roll: no drop is over 49 units, 6 m, and one only wades where there is no dry way that is not three times as long.
- **A flag no way was found up to**, on a crane or in the old tree, has dots to the place right under it, and there it says "The flag is close. Find your own way to it!". Of the 67 places to get to on the island there are nine, and `--example ways` names them. None of the island's own 22 races is one.
- **From up high** where no way was found down, the dots begin right below.
- **On a touch screen** the phone has them by taps, `docs/touch.md`, but the view cannot be turned there, so a way round a corner is run sideways.

## How it is made

- `src/net.rs` makes a net of ways, once, by an example, to `src/ways.net`: up to a few spots in every square meter of the island and the underground where a runner fits, 70,485 of them, and of each the spots round it that one gets to on foot, by a drop, a jump, a climb, down by one's hands, or a leap of up to 6 m. **Whatever is not on foot was done by a runner**, the game's own, from three or four places by it: what one of them did not get over is no way. The file is 372 KB, about 125 in the game that is sent. It takes 8 s on four cores to make, and 2 ms to read, the first time someone asks.
- So **a change to what stands, or to a number of `[moves]`, wants `cargo run -q --release --example ways`**. A test says so when it was forgotten.
- `src/way.rs` finds the cheapest way on the net, and pulls it straight wherever a wide body runs the line. It is a function of where it begins and ends alone, with sums in whole numbers, so all in a match find the same one.
- `src/guide.rs` lays the dots, 14 units apart, on level ground by a stair and on top of water. A `Guide` is in the `Seat` of whoever asked, with every dot, so a step only looks which is nearest. Nothing of it is sent: each machine lays them from the same press. It is in no save.
- The dot is a shape of `src/details.rs`, in the gold of the flags, a little over the floor so that no rug or road mark covers it, and larger further off, as the flags are.

## What it costs

On the cloud machine it was made on, four cores and no graphics card:

- To find a way: 3 ms in the middle, 24 at the most, from the cliffs to Freight line, once for each press and each time one leaves the dots. In a match every machine finds every player's way, each a single time.
- Nothing when the game opens: the net is read when the first way is asked for.
- The dots themselves: some 50 more things in a frame of nearly 5,000, 0.03 ms to list and under a millisecond to draw without a graphics card. A step and a copy of the state take as long as without them.

## What is checked

- `tests/directions.rs`: that the net's file is what the code gives. That a simulated player who asks on the phone and follows the dots, by the buttons alone, gets to **each of the 22 races from each of the 18 starts**, at a run and at a sprint: 746 ways, 50 more being too near for any. The same to a flag on each of the places to get to, and from each of them, roofs and cranes too, and out of the sea. The keys and the mouse, who sees the dots, where they are not offered, the flag, another way, a race on the way, flags taken up, that every dot lies on a floor, and eight who press anything from every start, which breaks nothing.
- `tests/together.rs`, `eight_friends_are_led_each_to_a_race_of_their_own_on_one_world`: eight simulated players over a late link who all ask, wander off, take them up and ask again, and end on the same world.
- `tests/worlds.rs` opens the worlds of older versions as before.
- `cargo run -q --release --example guide -- street "Tall houses" 60` draws the phone and a run along the dots to `out/guide/`, and pictures of several were looked at.

## What no one has checked

- **No person has followed them.** Whether the dots are easy to see at a sprint, whether they are in the way of the view, and whether a way feels like the one a person would take, only playing says. A simulated player goes up any wall it is told to: whether a person sees where and how is another matter.
- One of the 67 places, the tip of the sail by the sea, was not got to by the simulated player, who misses the leap onto it. From a few places up high, the cranes and the old tree, it did not find the way down either.
- `sim fuzz` was not run, since that machine has no sound library to build it with: the eight who press anything stand in for it.
- It was not seen in a window, in a browser, on a phone or on a graphics card, and not tried on a gamepad. How long a way takes to find in a browser on a slow computer was not measured. It is once for each press.
