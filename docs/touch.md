# On a touch screen

The owner's ask, 2026-12-26: "Add a phone button". A touch screen had no way to the phone, and so none to the radio, the races, directions or tag. What was built, what was decided on the way, and what no one has checked.

## How it goes

- **The button** has a little phone on it and is under the play button, in the black bar at the left of a phone held sideways: off the picture, over the stick and well away from it. On a screen with no bars there, a small old phone or a tablet at some sizes, it is in the row at the top right, by the play button. It is there as soon as a finger has touched the screen, and not for who plays by keys or a gamepad.
- **The phone it brings out is larger**, in the middle of the picture, between the thumbs. Its three pages are at the top, with a cross beside them.
- **Radio**: a tap on a station, and a finger along the bar for how loud.
- **Races**: a finger moves the list, which goes on a little when it is let go. A tap chooses a race, whose name is said over the two buttons, `Go there` and `Directions`. A second tap on it is nothing: there is a button for each.
- **Tag**: minutes and start, or join, leave and end.
- **Away** by the button again, the cross, `B`, or a tap on the picture beside it.
- **The menus at home** take taps too: `Just play`, a training place, `Start training`, and the mirror's rows, colors and arrows.

## What was decided on the way

- **A finger does what it does as it lifts**, so one that moves the list presses nothing on it, and one that stops a list that goes by chooses nothing. The bar for how loud goes with the finger at once.
- **A thumb that is on the stick as the phone comes out chooses nothing** until it has let go. That is so for keys and a gamepad too: one who held the way ahead used to go through the stations with it.
- **A tap in the middle of a run is nothing**, as before.
- **What is said over the picture names no key** to who plays by touch: the line at the bottom has only what the screen has a button for, and what `use` does at a race is said as `Go there on the phone`.
- Who plays by touch is told by the finger's place, which no mouse has: `Seat::touches`, on as a finger has one and off as the mouse moves or a key of the game's own actions is pressed.
- The keys, the mouse and a gamepad have the phone they had, at the side.

## How it is made

- The engine draws the button and says where a finger is, its A182: `.touch(HANDSET)` on the action `phone` and `TOUCH_POINT`, both in `src/lib.rs`.
- `src/thumb.rs` is the larger phone, what a finger does on it and what a tap is on, a `Hit`. What comes of a `Hit`, by a click or a tap, is `src/phone.rs`. The page of tag is `src/tag_seen.rs` for both, with a `Places` for each.

## What is still not to be had by touch

- **The view cannot be turned**, so a way round a corner is run sideways. The engine tells the game where a finger is now, so a finger that goes along the picture could turn it.
- **No button for sprint, drop and slide, use, home, flag, show ledges or the view.** So the mirror cannot be opened, nor the computer again, a training place that asks for one of those cannot be got through, and flags cannot be planted. `Go there` on the phone is the way out of a training place.
- The colors of the mirror are 13 pixels wide, which is narrow for a finger.

## What is checked

- `tests/touch.rs`: the ways in and out, each station and the bar, that every race is got to by a finger, that the list stops at its ends, `Go there` and a race begun with the stick alone, `Directions` and `Dots off`, tag, a thumb that stays on the stick while another finger taps, the computer of one who is new, the mirror, that no key is named, and that who has keys has the phone as it was.
- Fingers a script moved through the engine's own touch code and the shipped player, without a window, at 844×390, 667×375 and 1024×768, with pictures that were looked at.
- 40 random runs of `sim fuzz`, fingers among what they press. The browser's build is made.

## What no one has checked

- **No person has played it by touch**, on a phone or a tablet, and it was not run in a browser.
- Whether the letters are large enough on a small phone.
- Whether a notch takes the button on some phone. The page goes under one. By the sizes of a phone of 844×390, one of 161 by 32 in the middle of its side passes it by about 2 pixels, and an island of 126 by 7.
