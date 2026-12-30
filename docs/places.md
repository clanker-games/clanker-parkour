# Places

Where people go for parkour, in cities and in the wild, and what of it is on the map. Written 2026-12-24, and the places for vaults, wall runs and swings added the same day. The island is `src/areas/`: ten areas round the street, some 200 by 145 m in all, each some eight seconds' run from the next, and the round garage, on land of its own that joins it north of the old town, 50 by 47 m. The garage was asked for by the owner, who had bounced from wall to wall in a lane of the old town and wanted more of that.

**How the reading was done.** About 125 pages were opened through a tool that sums a page up, so what is said here is what a page says and not its words. What was read is linked. What is known and not read says so. Few places give a measure: the best are a Madrid thesis, the guidance on the European standard, and a study of jumps.

**Nothing here is a copy.** Each area takes what makes its places good, the height of a wall, how near roofs are, where one sits, and is a place of its own in the game's own shapes. The sculpture is not the Dame du Lac, and no real building, sign or park is here.

## What makes a place good

From all of it together, and what was built by:

1. **Small and dense.** The loved spots are compact and mostly near the ground, with one famous challenge in view. A handbook asks for 46 to 139 m² for two or three small groups ([Parkour Visions](https://static1.squarespace.com/static/566b1330cbced62f377e7a6a/t/617aef146c127a4cef9dddc4/1743626044780/Parkour+Park+Design+Handbook+2021.pdf)). So the areas touch, and each one is seen from the next.
2. **Easy, hard and nearly impossible side by side.** Each area has a line of each kind, and a test holds them to it.
3. **Low walls a stride apart.** In Madrid's best spot walls are 1 m high and 2.2 to 2.95 m apart, on steps of 0.75 m ([thesis](https://oa.upm.es/75611/1/TFG_Jun23_Ruiz_Martinez_JoseLuis.pdf)).
4. **A list of things to try that no one had to write.** Fontainebleau's trails do it with color alone, and one is played without touching the ground ([Rock+Run](https://rockrun.com/blogs/the-flash-rock-run-blog/the-fontainebleau-circuit-destination-article)).
5. **Somewhere to sit that looks at it.** Groups stay two or three hours, taking turns.
6. **Fear is apart from difficulty.** Two rocks in Wales are 1.2 m apart over a long drop ([Adam and Eve](https://blipfoto.com/entry/4509049)): an easy step nobody forgets.
7. **A way round every hard thing, and down from every top.**
8. **One odd thing that has a name.** So there is one to find in each area.

## The areas

To begin in one, put its name at `start` in `tuning.toml`. Else everyone begins at home, at the east end of the street: `docs/home.md`. Everything is reached on foot from the street too. Lines are named in the code by `b.line`, and gaps are from edge to edge. The places made for a vault, a wall run or a swing, two or so in each area, are in the table of `docs/moves.md`, "Where to try each".

**Easy is for a run, and hard and wild are for a sprint.** An easy line is made at three quarters of a run. A hard one is not made at a run at all, and at a sprint there is an eighth to a third of a second to press jump in. A wild one leaves a tenth or less, 2 to 7 steps. No place is behind a hard line alone: everything named is got to at a run too, by a longer way.

| `start` | What it is | From | Easy, hard, wild |
|---|---|---|---|
| `street` | Houses either side of a road, two buses and a lorry in a row, a light, a footbridge | Any town | From a trailer up on to a bus. From the lorry to the next bus, 8 m. Off a roof over the whole road to boards on poles, 12 m and 6 down |
| `hill` | White houses with domes, and older stone ones, stacked up a slope. Stairs, bell wall, mill | Santorini, Matera | House to house, 1.5 m. Over the stairs, 8 m, and off the bell wall to a ring of the mill, 47 up. The broken bridge to the old town, 9 m |
| `medina` | Flat roofs at one height, lanes a jump wide, courtyards, a market, a tall tower | Fez, Marrakech | Over a lane, 1.5 m. Between the gate's towers, 7.8 m off 3 m of run-up, with the lintel to land on. The broken bridge, back |
| `roofs` | Nine tall houses, pipes and coolers, bamboo scaffold, stairs outside | Hong Kong, Tokyo | Down to the sign, 3 m. Up to the back roof, 7 m and 1.5 up. Up to the highest, 6.8 m and 2.3 up |
| `site` | Floors with no walls, scaffold, pipes, a pit, a crane to walk out on | Scaffolds of Newcastle and São Paulo, a cable factory in Prescot | The pallets. The hut to the pipes. Along a beam of the top floor and off it to the crane's mast, 9.5 m |
| `harbor` | Boxes in rows, a boat, posts in the water, a harbor crane, a lighthouse | Istanbul, Hamburg | The second post, 2.6 m. Off the end of the first raft to a post, 8 m. Off the second, 9 m, the post no wider than a stride |
| `concrete` | Low walls, rails down a slope, a leaning wall, a maze of blocks, a sculpture, flats with decks | London, Lisses and Évry, Madrid, Brighton | Wall to wall, 2 m. Off the tip of the sculpture to the flats, 9.5 m and 3 down. Roof to roof, 9 m |
| `park` | Walls and bars round a middle, boxes, a slide, bars, swings, a ring of posts | Gerlev, Copenhagen, playgrounds | The third box, 1.8 m. The fifth, 7.4 m off a box under 3 m long. The long one, 8.9 m, marked on the ground |
| `cliffs` | A headland, stacks in the sea, a causeway of columns, rocks to jump in from | Wales, Malta, the Giant's Causeway | Off the headland. To the low stack, 8 m and 1.7 down. To the far stack, 9 m on to a top 3 m wide |
| `wood` | Boulders with trails in yellow, blue and red, logs, one big old tree | Fontainebleau, climbing figs and oaks | Yellow three to four. Blue two to three, 5.8 m. Red one to two, nearly 9 m, off a trunk that came down on the first |
| `canyon` | A river with stones, a gorge, a stuck boulder, an arch, a waterfall, ruins | Utah, Wadi Rum, Norway, Yorkshire, Kayaköy | The stones. From the flat stone to the column, 7.6 m, and over the gorge, 8 m. Over its wide end, 8 m and up |
| `garage` | A round parking garage, one ramp that winds four times round a hole up to an open top, 28 m across and 12 up, and a lane round its foot. Beside it the lanes to go from wall to wall in, below | Round car parks with a hole in the middle, as under the towers of Marina City in Chicago: from general knowledge, nothing was read for it | Over a corner of the hole, on the top. Straight over the hole, some 8 m and 1.5 down. The same back, 1.5 up |

West of the garage, on land of its own, is the tag house, `start = "taghouse"`, four floors to play tag in: `docs/taghouse.md`.

Under it all is the underground, `start = "underground"`: a hall and eight lines to race along, `docs/underground.md`.

**Over from one to the next without the ground** (`WAYS`, each gone by a test): the old water channel from the canyon to the hill, a plank from the old town to the orange stairs of the roofs, the arm of the crane from the site to the roofs, a box between the site's huts and the harbor, a gangway from the flats to the quay, and three houses north of the old town whose roofs lead from it to the long lane. The broken bridge between the hill and the old town is one more, for those who can.

**The long lines** (`b.flow`) are move after move at a sprint with no stop, and an arrow is painted where each begins and on what it goes over next. `cargo run -q --release --example flown -- "NAME" 8` runs one and says where each move begins.

| Where it begins | Its name | The way |
|---|---|---|
| `hill`, the square on top | down over the white houses | Up on a roof, over a whole row to a terrace, off it to the foot |
| `medina`, a roof in the west | over the market | Five roofs, and an awning no wider than two strides in the middle of the market |
| `roofs`, the back row | over the tall houses and down to the street | Up over a lane, down three roofs, and a roll into the street from 9 m |
| `site`, the start of the boards | through the site to the harbor | Along the boards, off their end to a stack of pallets, round the huts and over two boxes |
| `harbor`, the top of the stacks | down the boxes and over the boat | Two boxes down, on to the wheelhouse, a swing on the yard, a float, the quay |
| `concrete`, the roof of the flats | off the flats and out to sea | Roof to roof, a roll on to the harbor's boxes from 7 m, a raft, a post. The hardest of them |
| `park`, a box by the three bars | over the low walls and out along the boxes, by the name it had when it began at them | A swing along the three bars, five boxes, and a sprint along the longest to the last |
| `cliffs`, the headland | along the sea | Three stacks and a run along the fin |
| `wood`, a yellow boulder | once round the yellow ring | All eight and back to the first, at a run too: the one easy line of them |
| `wood`, the first red boulder | up the trunk and round the red trail | All four without the ground. Wild |
| `canyon`, the ruins | from the ruins to the wood | Off the highest mesa, over the gorge, a roll, and two wedged trunks over the river |
| `street`, by the trailer | down the street over the traffic | A trailer, a bus, a swing on the light, the lorry under the footbridge, a bus, and on to the site |
| `garage`, the road to it | up the garage | Over the barrier and round and round to the end of the top deck, at a run too, and easy |
| `garage`, beside the road to it | from wall to wall | The long lane, the canal, up the wall stair in four lanes, and off the board at its top to the garage's open deck: some 25 kicks and 24 s, at a run too, and easy by what the test asks of a press |

**To find:** a chair on the third red boulder, another on the far stack, one on the highest roof and one at the end of the crane's arm, a gold duck, a bath, a piano, a cat, a horse on a spring, a shopping trolley, and a car with a tree in it.

## The round garage

- **The ramp has no step and no seam.** It goes up 24 units a turn, half a unit in each of its 48 sides, and a runner's step is told nothing of them: `tests/garage.rs` sprints up and down all of it on six rounds from 48 to 64 out, and no one is tripped, slowed or in the air.
- **The low walls hold.** They are 7.5 high, and 444 sprints at them from every side, with nothing pressed, went over none. Where there is a leap to make there is a gap.
- **Two bars go over the hole.** Off the third turn on to the upper one, a swing and a leap get one to the fourth, which no jump does.
- **The lane round its foot is for wall to wall.** It is 12 wide between two smooth walls, the inner one 47 high and the outer 49, in 48 flat pieces each. A kick lands on the other wall, and since the walls bend there is no end to it. A runner in the test kicks 64 ways: at a run and at a sprint, both ways round, from four places, 8 to 20 steps on each wall. All 64 go round three times with no foot on the ground, where the test stops. Each kick adds a little speed, and that runner turns in more for the inner wall when it is fast.
- **By keys it is harder than the straight lanes.** Keys go the way of the view or 45 degrees off it. Off the outer wall the inner one bends away, so a kick can fall short, and off the inner one the outer comes up squarer, so one can end up going up it. Of 200 goes each way by keys, with a view that is late and a little off, 81 to 90 of a hundred are on three walls or more and 52 to 56 on 40, where the test stops. At a run 14 wide was worse than 12: with the view turned in a little, 41 of a hundred at the least got to a third wall, and 70 at 12.
- **The walls are 47 high for the hands.** Feet get 26 or 27 over the ground, and hands hold what is 44 up. The inner wall was 44, and hands took its top and ended most of the long goes. With 47 they get there in none.
- Three ways in to the lane, at the road, in the north and in the east, are 16 high, and it is kicked over them.

## From wall to wall

Four places beside the garage where one runs a wall, kicks, runs the wall across and kicks again, `src/areas/narrows.rs`. White arrows on the walls say where one begins and which way, a stripe goes on from there, and each has its color.

| | Color | What it is | Who falls |
|---|---|---|---|
| The long lane | Gold | 176 long, on the ground, east from beside the garage's gate. 4 to 6 walls | Lands and runs on |
| The canal | Blue | 170 of water between two banks, to the north. 5 to 7 walls | Wades, climbs the bank and is back in 3 s |
| The wall stair | Orange | Four lanes side by side, 130 long and each the other way. A landing is 22 over the last, and the top one is 102 up. 3 to 5 walls each | Is 14 under where they set off, and back in 3 s |
| The panels in the sea | Red | Four walls, 46 long, each on the other side and none with another across from it. The first is 37 off the jetty | Wades back in some 3 s |

From the top of the stair a board leads out over the garage, and it is a leap down to its open deck.

**How wide, and how long.** Measured by a runner that kicks at every step from 6 to 40 on each wall, at a run and at a sprint, with the stick turned at the next wall by a little or by a lot, over 400 goes:

- **The lanes are 13 wide.** At that width all of 12 walls in a row are got for 6 to 30 steps on each with the stick turned by a third, and for 6 to 40 with it turned more. 12 to 14 is as good. From 16 up the time gets short: at 18 it is 6 to 15 steps.
- **The stick has to be turned at the wall across.** Straight ahead, a kick falls short at 12 and wider.
- **One wall takes 21 to 79 of the lane**, by speed and by how long one stays: 36 to 50 for 15 to 20 steps at a sprint. Each kick adds 6 or 7 to the speed.
- **The walls are 47 high.** Feet get some 26 over where one set off however many kicks there are, so a stage of the stair goes up 22, and hands hold what is 44 up.
- **What is behind a landing is high too.** Some flew over a low wall there: behind the stair's it is 28, and at the canal's end, where they are fast, 47.

**For hands.** `tests/narrows.rs` sends a hundred goes through each, with another time for every kick and another turn of the stick. With 12 to 24 steps on each wall 99 or all hundred get to the end of every lane, at a run and at a sprint, and with anything from 6 to 36 steps 92 or more. The panels are wild: none get there at a run, 1 of 100 by any kick at a sprint, and 58 with a kick after 9 to 13 steps and a light hand on the stick. By keys a side held is 45 degrees and too much: it is done with forward alone and the view turned at the next panel. A hand that did it so was on three of the four in 38 to 55 of a hundred goes, and one that held or tapped a side in next to none.

## The places, one by one

### Cities, and what was built

- **Lisses and Évry, France.** Where it began. A climbing sculpture some 17 m high, now closed ([Sortir à Paris](https://www.sortiraparis.com/en/what-to-visit-in-paris/history-heritage/articles/344700-do-you-know-the-lady-of-the-lake-this-astonishing-climbing-sculpture-in-the-ile-de-france-region)); one small jump by a school that its first people spent whole days on ([Parkour Generations](https://parkourgenerations.com/footmarks-in-france-finding-the-way-with-stephane-vigroux/)); a roof gap everyone knows by name, its landing 4 m lower ([parkour.com](https://parkour.com/?p=8914)). *Taken:* a tall sculpture of our own to climb, decks at several heights, and a named leap.
- **London.** A concrete garden in Vauxhall, since planted over ([The Conversation](https://theconversation.com/the-urbanpolitics-of-parkour-how-traceurs-use-sport-to-rediscover-the-city-62807)); the Imax tunnels and rails and the Heygate and Pimlico estates ([WFPF](https://wfpf.com/7-best-parkour-locations-worldwide-2020/)). *Taken:* the terraces and flats with decks and bridges.
- **Madrid.** The low walls above, and six rails down a slope, 1.9 m apart and each half a meter lower. *Taken:* both, near those measures. The slope's rails are 1.6 m apart.
- **Brighton.** A sea wall that leans at about 80 degrees, where friends have outdone each other for nearly twenty years ([Brown](https://reubenjbrown.substack.com/p/big-wall)). *Taken:* a wall at 80 degrees in a low half and a high half. Both are run up, the high half to hands on its edge.
- **Paris.** Pleyel's maze of walls of every size ([WFPF](https://wfpf.com/7-best-parkour-locations-worldwide-2020/)). *Taken:* the maze of blocks.
- **Santorini.** A course 200 m long that fell 50 m over cube houses, domes, terraces and pools ([Yatzer](https://www.yatzer.com/those-who-dont-jump-will-never-fly)). *Taken:* roofs near the ground of the row behind, so the hill is run over the houses.
- **Matera.** Houses and lanes stacked up to ten levels, some roofs the street of others ([Ancient History Sites](https://www.ancient-history-sites.com/?p=262636)). A stone broke under a jumper there ([Smithsonian](https://www.smithsonianmag.com/smart-news/parkour-group-damages-building-historic-italian-city-matera-180984588/)). *Taken:* the stone half of the hill.
- **Fez.** Lanes from 0.6 m wide, houses of two or three floors, nearly all roofs flat and sat on, courtyards some 5 m across ([Carfree](https://carfree.com/fes/index.html), on the city and not on parkour). *Taken:* all of that.
- **Hong Kong and Tokyo.** Roofs 17 floors up with pipes between ([SCMP](https://www.scmp.com/lifestyle/travel-leisure/article/2131722/parkour-hong-kong-17-storeys-freerunners-leap-across-roofs)) and a gap of 7.6 m ([SCMP](https://www.scmp.com/magazines/hk-magazine/article/2038080/hong-kong-parkour-freerunners-storror-leap-buildings-blow)); in Tokyo, rails over a 6 m drop ([Tokyo Weekender](https://www.tokyoweekender.com/entertainment/japan-parkour-nao-yamakasi/)). *Taken:* the tall houses and their pipes. Bamboo scaffold and outside stairs are from general knowledge.
- **Istanbul and Hamburg.** Containers made into a course ([Hypebeast](https://hypebeast.com/2016/7/free-running-over-shipping-containers-in-turkey-with-jason-paul-and-dimitris-kyrsanidis)); a leap from a deck to a dock post ([Yahoo](https://uk.style.yahoo.com/parkour-athlete-pulls-off-unbelievable-200026383.html)). *Taken:* the yard and the posts.
- **Gerlev and Copenhagen.** Concrete walls of 2.5 to 5 m and bars, set out as sequences round a middle ([study](https://uwe-repository.worktribe.com/OutputFile/9984283)); a playground on a car park's roof ([DAC](https://dac.dk/en/magazine/places/konditaget-luders-a-roof-just-for-fun-239)); ring benches round trees that face what goes on ([Cobe](https://cobe.dk/place/israels-plads)). *Taken:* the park, lower, and the benches.
- **Newcastle, São Paulo, Prescot.** Scaffold beside a ramp ([thesis](https://etheses.durham.ac.uk/id/eprint/12255/1/Thesis_SUBMITVERSION.pdf)), scaffold for the practiced with a maze for beginners ([study](https://revistas.usp.br/pontourbe/article/download/217708/199065/657284)), pits and balconies of an old factory ([Prescot Online](https://prescotonline.co.uk/index.php/2013/06/26/abandoned-cables-factory-becomes-urban-artists-playground)). *Taken:* the building site.

### Wild places, and what was built

- **Fontainebleau, France.** Egg-shaped boulders a few meters high on flat sand, in trails of a color ([Outdoor Research](https://www.outdoorresearch.com/blog/article/learning-to-become-a-bleausard)); getting over the top is the part that frightens. It is a climbers' place: no page read says parkour's first people trained there. *Taken:* the wood.
- **Climbing trees.** Figs with low, thick branches that snake ([Brisbane Kids](https://www.brisbanekids.com.au/best-kids-climbing-trees-in-brisbane/)); an oak 20 m tall whose longest branch is 57 m ([Angel Oak](https://en.wikipedia.org/wiki/Angel_Oak)). *Taken:* wide, not tall, limbs like stairs.
- **Stepping stones, Bolton Abbey.** Some 60 over a river, with a dry bridge beside them and grass to watch from ([Creative Tourist](https://creativetourist.com/venue/bolton-abbey)). *Taken:* four stones, a log for a bridge, and two columns far apart.
- **Gorges and arches.** Slot canyons 25 cm wide at the tightest ([BLM](https://blm.gov/blog/2022-02-16/new-trail-features-help-visitors-test-their-limits-dry-fork-slot-canyons)); an arch in Wadi Rum reached up a dune blown against it ([Natural Arches](https://naturalarches.org/span-0004-WadiRum.htm)); a boulder stuck over a drop in Norway that is easy to step on to ([Kjeragbolten](https://en.wikipedia.org/wiki/Kjeragbolten)). *Taken:* the gorge, wider so a body fits, the sand as the easy way up, the stuck boulder, the arch.
- **Ruins, Kayaköy.** Some 350 stone houses with no roofs ([Atlas Obscura](https://atlasobscura.com/places/kayakoy-turkey)). *Taken:* rooms on the highest mesa, their walls broken into steps.
- **Sea cliffs.** Gullies, ledges and jumps at many heights in Wales ([Coasteering](https://en.wikipedia.org/wiki/Coasteering)); flat rock for towels, a 4 m jump and a ladder out in Malta ([We Seek Travel](https://www.weseektravel.com/st-peters-pool-malta/)); the towers of the Elbe, where jumps have a grade of their own ([Saxon Switzerland](https://en.wikipedia.org/wiki/Saxon_Switzerland_climbing_region)). *Taken:* the stacks, three heights to jump from, the flat rock.
- **Giant's Causeway.** Some 40,000 columns up to 12 m that step down into the sea ([Giant's Causeway](https://en.wikipedia.org/wiki/Giant's_Causeway)). *Taken:* 117 of them.

### Left out, and why

- **Wants a move the game does not have.** Walls to press between as in a slot canyon, and swimming: water is waded.
- **Wants things that move.** Containers in the air, a ferry to land on, a stone that turns underfoot.
- **Gaza.** People train on its dunes, in quiet yards and in ruins ([Domus](https://domusweb.it/en/architecture/2013/05/6/parkour_in_palestine.html)). Those ruins are a war's, and people of the team died. The dunes are here as sand to run up, and nothing else is.
- **Would be more of the same.** Lisbon, New York's rocks and bars, Seattle's Freeway Park, Joshua Tree, Hampi, limestone pavement, sea arches of Mallorca. Hampi's boulders among temples would be the next one to add.
- **Not found.** Little on parkour itself in Marrakech, Chefchaouen, Osaka, Kobe, Barcelona or Berlin, no measures for Vauxhall or the Imax, and none for how far apart branches or stepping stones are.

## Checked, and not

- `tests/areas.rs` sends runners over every area by presses alone, from each place they reach every way round. The street is gone over too, since it was made anew. All 67 marks are got to, all 40 easy ones at three quarters of the full run (`--ignored`), and from every place there is a way back.
- The same test found places between rocks where a body hung with nothing underfoot and could not leave. A runner now hops out of them, `hop_out` in `src/runner.rs`, the one change to the moves.
- Each of the 38 lines is run at with the press at every step there is. The easy ones have a quarter of a second for it at three quarters of a run, the hard and the wild ones none at all at a run, also with jump held, and at a sprint 8 to 19 steps and 2 to 7.
- Each of the 14 long lines is run from end to end by a runner who tries every press of every leg: at a sprint all are gone with no wait, and at a run only the yellow ring and the two at the garage are.
- Since the moves were added, `tests/areas.rs` also has a runner hold jump all the way, and none of the gaps gets easier by it.
- The ledge finder needed no change. Each boulder and bed of rock gives one ring of ledges that goes all the way round, `tests/ledges.rs`. Domes and heaps of sand give none, since they have no edge.
- On the open ground nothing stands between 3.3 and 5.9 units high, which would trip a run. The causeway, which goes up by feet, is left out of that.
- Before the island was made for the sprint, `sim fuzz`: 1,320 runs of random input, 120 from each area and the street, none failed, and 900 more since the moves were added.
- Four players in each area over a late link end on one world.
- What it costs is in the table, by `examples/time.rs` on the machine it was built on.

| | The street before | The island | The island dressed |
|---|---|---|---|
| Parts, triangles, ledges | 805, 10,296, 852 | 3,096, 40,286, 6,377 | the same |
| Of them only seen, and the dress | | 573 | 573 and 2,936 |
| Made at the start, ledges and all | 0.16 s | 0.6 s | 0.6 s |
| A step of four runners | 0.003 ms | 0.003 ms | 0.007 ms, with the bodies' poses |
| A frame of 640×360 by the processor | 4.5 ms | 5 to 8 ms | 8 to 14 ms |
| What a graphics card is given, triangles | | 35,000 to 46,000 | 96,000 to 146,000 |
| and runs of one mesh, each one draw | | 190 to 310 | 125 to 150 |

The garage's land came after that table: 3,760 parts and 50,278 triangles in the island where there were 3,168 and 41,150, and more to list from everywhere, also from where it is hardly seen: from home 5,083 commands where it was 4,411, from the old town 5,201 and 4,525, from the harbor 3,724 and 3,676. Listing them takes some 0.2 to 0.5 ms as before. If it grows, leave out what is far off and behind.

The window draws with the graphics card, and the processor only where there is none. Neither has been timed in a window or a browser.

No person has played it. It was not opened in a window, so its cost on a graphics card is not known, nor how it runs on Windows, in a browser or on a phone, where the start will take longer than here. Whether a line is fun is what no test here says.
