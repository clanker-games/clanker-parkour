# Hints that go

The owner asked (2026-12-27) that the bar along the bottom is hidden "after you have done so many slides, under bar swings, rolls ect". `src/hints.rs`.

- **Each hint goes by itself** once its player has done what it says so many times. Whoever slides a lot has no hint of the slide and still that of a bar. Where one hint says two things, "jump, hold to run on a wall" say, each half goes by itself.
- **The counts** are `[hints]` in `tuning.toml`, picked by us: 10 jumps, 5 of each large move, 3 of the small ones, 2 for each button beside the moves. 0 is a hint that stays.
- **A move counts when it came off,** not as a button is pressed, `Seat::counts`: a roll that saved a landing, a dive that did not end on the face, a hop up that got to another edge, a swing let go of into a jump, a sprint that got up to speed, a meter along an edge.
- **Phone, view, show ledges and flag** go the same way, by use: on and off again is twice.
- **What belongs to a moment stays,** whatever one knows: get up, crawl out, too far to roll, the second flag, leaving a race or taking up flags, again and home in a training place, tag in a round of it, and all that a menu or the phone says.
- **With nothing to say there is no bar.**

## What is kept

`Practice` is in `Kept`, so it goes along into every match and to another device as an outfit does. It is written each time something counts whose hint is still there, and not after that.

- A save from before has none, and its player begins at none: a few minutes of play and they are gone.
- **A training place that was finished counts for nothing by itself.** The moves done in it count like any other, and all twelve in a row are enough for the hints of most large moves.
- Of two devices the more of each stays, and not the sum, since a part may be in both.
- While what is kept is still on its way into a match, no hint that can go is shown.

## To see them again

At the computer at home Tab, `ledges`, sets all counts to none. The bar there says so once a hint is gone. The menu's `Controls` has every button at any time. Of two devices changed apart, hints asked back on one can go again by the other's counts.

## Checked, and not

- `tests/hints.rs`: each hint at one less than its count, at it and past it, what counts and what does not, that all the training counts every move, saves from before, of two devices and of a later game, and that the same buttons do the same moves for one who knows all and one who knows nothing. `tests/together.rs` has counts of their own along in a match over a late link.
- No move and no race's time is another for it: nothing in `src/runner.rs` or the files of its moves was changed.
- **No person has played it.** Whether the counts are right is for hands to say, and it was seen in pictures alone: not in a window, with a gamepad or in a browser.
