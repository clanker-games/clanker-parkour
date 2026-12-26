# Not by touch

The owner's word, 2026-12-26, on whether to take phones off as a way to play or to make touch good: "Take it off". This game wants one to steer, turn the view, sprint and time a jump at once, and by touch the view could not be turned at all, nor was there a sprint, a slide, `use` or the phone.

- **`Touch::NoPhones`**, in `src/lib.rs`: in the browser of a phone or a tablet, one whose main pointer is a finger, the page the engine writes says that Parkour is for computers and has no button to start it. So nothing of the game is loaded there. The games page says "For computers, not phones." and has no Play there, once a release has this.
- **A laptop with a touch screen** plays as ever, since its main pointer is the mouse. A finger on it brings up no controls but the engine's menu button, which goes with the next key, and a tap does nothing in the game: `tests/touch.rs`.
- **The phone in the game**, its radio, races, directions and tag, is what it was, for keys and a gamepad.

## A phone or a tablet with a gamepad

It is meant to play too, and to be told "Play this with a keyboard or gamepad", and cannot yet: the engine's page turns every phone away, whatever is connected. The engine's branch `claude/keys-or-pad` has a page that opens for one who presses a key or a gamepad's button, `Touch::KeysOrPad`, and the game's branch `claude/keys-or-pad` sets it. Both wait for the owner's yes.

## If touch is wanted later

A button for the phone, a larger phone for fingers and the menus by taps were built and tested before this was decided, and left unmerged: the game's branch `claude/phone-by-touch`, with a design page of its own, and the engine's `claude/touch-action`. What they do not have is a way to turn the view, and buttons for sprint, slide and `use`.
