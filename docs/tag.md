# Tag

The owner's idea, 2026-12-25: "can we also add a "tag" gamemode with the phone to start? that could be fun too to play with friends". They were told: started from the phone, next to Radio and Races, whoever starts it picks up the friends in the match, one player is it, and a touch passes it on. What was built, what was decided on the way and what no one has checked.

## How it goes

- **Start.** The phone has a third page, TAG, `ledges`, Tab, from page to page or a click on its name. On it are who would play, how long a round is, and Start. With no friend free Start is dim, and the page says that it takes two.
- **Who is in.** Everyone on the island who is not at a training place, in a menu or in a race, a way to a second flag among them. They are put round where the starter stands, their phones go in their pockets, and all but the starter face outward.
- **The head start.** One of them, by chance, is it, and stands still for 3 seconds. No one can be tagged for the first 5. Both are counted down in large.
- **A touch** is being near enough, with nothing solid between. No button is pressed. Whoever is touched is it.
- **The one who is it** runs and sprints 5 in a hundred faster, or no one would ever be caught, and 1 more for each 5 seconds they stay it, up to 12. The next one begins at 5 again.
- **Whoever has been it for the least time wins.** At the end all who played see the table for 8 seconds, and the phone has Again.
- **In late, out early.** Join on the phone, from where one stands. Out is Leave on the phone, twice, `home` twice, a training place, a flag planted, a race's mark, or leaving the match. If that was the one who is it, the nearest is it now, **and the one who went is it again if they come back**, which the page says over Join. With one left it is over.
- One who falls off the island is back at the start and still in it. A menu at home is no way out either, nor a place to be safe in.

- **In the tag house** a round that begins there stays there: whoever is outside is put back at a door, and whoever joins is put at one. `docs/taghouse.md`.

## What is seen and heard

- **It** is a bright pink no top has: an arrow over their head, as large in the picture from far off as from near, and a ring round their feet. The one who is it sees the ring alone, "YOU ARE IT", and an edge of that color round the whole picture.
- **Where to**: the one who is it has a mark on the nearest of the others, in the color of their top, and the others have one on who is it. Off the picture it is at the side they are to. Under 12 meters the others' line turns pink and the edge of their picture beats, quicker to see the nearer it is. With floors of the tag house between, it says how many up or down in place of meters, and nothing beats.
- **Why a touch is none**: the new one reads "a touch counts in 1" and is sent after the nearest who is not safe, and who was it reads "you are safe for 2" with no edge. With two who play it is "Blue is safe for 1".
- Players go by the color of their top, as with races, and what is new is told where races tell it. A race's times are not shown at its flag in a round, only that `use` there is a race and out of tag.
- **Sounds** are for those who play, wherever they are: a round begins, a touch counts from now, you are it, you are not any more, two others, one more or one less, and the end. All are bars and bells, with no noise in them.

## What was chosen

Each is a number at the top of `src/tag.rs`. The rules were decided before it was built, and none is the owner's word but what is quoted above.

| | |
|---|---|
| A round | 2, 3 or 5 minutes, 3 unless one says so, from the first second a touch counts |
| It stands still for | 3 seconds, and no touch counts for 5 |
| A touch | 9 units, a bit over a meter, from middle to middle seen from above, and bodies no more than 3 apart in height |
| Not to be touched back for | 2 seconds, and as long for one who joins and was not in it before |
| The new one waits for | 1 second |
| It is faster by | 5 in a hundred, 1 more each 5 seconds up to 12, running and sprinting, and nothing else of any move |
| They stand apart at the start by | 14 units, 1.75 m, at the least |
| The table | 8 seconds, and no other round for the first 2 of them |

Decided while it was built:

- **One who joins late begins with the time the others have on average**, or with their own if they were in before and had more. With none, coming late or going out and in would win.
- All who have the least time win together. In a round of eight there may be several who never were it.
- **Going out is no way to be rid of it.** Leave and Join would have been four presses, better than any chase. Who comes back as one who owes it is it at once, waits the 1 second, and whoever had it for them is safe for 2. A guest who goes out of the match and comes in again is someone new, and owes nothing: the game cannot tell.
- Leave and End ask for a second press within 2.5 seconds, as `home` does. The page of the radio is put away with the same button.
- AGAIN is where LEAVE was, so it is dim for 2 seconds.
- **It gets faster while one stays it.** The rule was 5 in a hundred and no more. With that, simulated players had rounds in which it never changed hands, below.
- A round that is ended early has a winner as well, unless only one is left or no one was it yet.
- The end is for who started it to call, or for anyone once they have left it.
- Start and Join are dim at a training place: "Go home first".
- The starter leaves a race they are in, since it is their press.
- A top changed at the mirror in a round changes what one is called.
- The bar of buttons does not name `flag` in a round, since it is a way out of it. The button still is one.

## How it is made

- `src/tag.rs` is the rules. `Round` is in `World::tag`, one for all, none when no one plays. It is stepped after every runner, `World::tags`, so who is touched goes by where all of them are: the nearest, and of two as near the lower seat. No runner's step reads another's.
- The one who is it steps with a copy of `Moves`, `Round::moves`. A race never does.
- `places` finds where all are put: round the starter on their own floor and in sight of them, then further down under open air. One who hangs, swings or is in the air is set down first, and out at sea it is the street.
- What is pressed on the phone is an `Ask`, done after all have stepped, so that a start sees everyone.
- `src/tag_seen.rs` draws it with the arrows, cards and news of `src/flags.rs`.
- It is in the state as all else and in no save: a world that is opened has no round.

## What is checked

- `tests/tag.rs`: who is picked up and who is not, who is it by the seed, that one alone cannot start, keys and mouse on the page, room for eight from all 19 starts, in the air, at sea and from some 90 ledges, hung from and stood on, the head start, touches and none through a wall or a floor, no touch back, who is faster, that a race is not, all seven ways out as it, as another and as one of the last two, that who went as it comes back as it, that Leave is pressed twice, joining late, the end, that no other begins right after it, the table, the arrow, the ring, the edge, the pointer and the news for each side, a fall off the island, who hears what, that nothing is kept, that no line of text is over another or off the phone, and eight who press anything in 16 matches.
- `tests/together.rs`, `four_and_eight_friends_play_tag_on_one_world`: two, four and eight simulated players over a late link start, touch, leave and join, and all end on the same world.
- `cargo sim fuzz --runs 30 --frames 1800` starts rounds from the phone, in 14 of the 30 runs, and breaks nothing. **None of the 30 had a touch in it, and the first seat was never it once a touch counted**: a batch may have one by luck, so touches are checked by the two tests above.
- `cargo run -q --release --example tag -- often` plays rounds of 3 minutes, six of each kind, with players who go by a simple rule: they steer by what is open ahead, jump when stuck, and neither climb by a plan nor hide. How often it changed hands in a round, with 5 in a hundred alone and with what is built:

| | 5 alone: 2, 4, 8 players | as built: 2, 4, 8 players |
|---|---|---|
| Street | 6.0, 2.7, 3.7 | 11.8, 3.8, 6.2 |
| Park | 3.2, 2.5, 2.8 | 9.2, 5.0, 5.3 |
| Medina | 3.2, 2.7, 3.3 | 16.8, 4.2, 4.3 |
| Home | 9.8, 3.5, 9.3 | 19.5, 5.5, 8.5 |
| Hill | 9.8, 1.5, 3.5 | 7.2, 3.5, 6.8 |

  Rounds with no touch at all were 14 of 90 and are 3 of 90. It is a sign and no measure of people. Its last column counts steps that break `check_invariants`: a runner stands in the wall at the sea's floor by the park, about (-412, 524, -16). That is the ground's and not of tag: runners who are not it get there too.
- `cargo run -q --release --example tag` draws the page and the picture of each to `out/tag/`, and they were looked at.

## What no one has checked

- **No person has played it.** Whether 5 in a hundred that grow to 12 are enough or too much, whether a touch at a bit over a meter feels like one, and whether five seconds are a head start, only playing says.
- It was not seen in a window, in a browser or on a graphics card, and not tried on a gamepad. Its eight sounds were made and not heard.
- Whether someone can sit where no one gets to them for a whole round. The island has high places, and all of them can be climbed, but the one who is it has to find the way.
- Two real computers have not played it.
