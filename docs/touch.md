# Not by touch

The owner's word, 2026-12-26, on whether to take phones off as a way to play or to make touch good: "Take it off". This game wants one to steer, turn the view, sprint and time a jump at once, and by touch the view could not be turned at all, nor was there a sprint, a slide, `use` or the phone.

- **`Touch::KeysOrPad`**, in `src/lib.rs`: in the browser of a phone or a tablet, one whose main pointer is a finger, the page the engine writes says "Play this with a keyboard or gamepad." and has no button to start it. So nothing of the game is loaded there. Press a key or a gamepad's button there and the button to start comes in the words' place. The games page says "Needs a keyboard or gamepad." and keeps its Play, once a release has this.
- **A laptop with a touch screen** plays as ever, since its main pointer is the mouse. A finger on it brings up no controls but the engine's menu button, which goes with the next key, and a tap does nothing in the game: `tests/touch.rs`.
- **The phone in the game**, its radio, races, directions and tag, is what it was, for keys and a gamepad.

## Not checked

No phone, tablet or gamepad has opened the page yet, nor a browser: its text has tests in the engine (A214), and its script was run with stand-ins. That a browser tells a page of a gamepad with the first press of a button is how browsers are said to do it.

## If touch is wanted later

A button for the phone, a larger phone for fingers and the menus by taps were built and tested before this was decided, and left unmerged: the game's branch `claude/phone-by-touch`, with a design page of its own, and the engine's `claude/touch-action`. What they do not have is a way to turn the view, and buttons for sprint, slide and `use`.
