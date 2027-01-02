# Aimpire: the engine for the next step

Findings of 2 January 2027, for the one plan. Everything marked *measured* was run here on a cloud computer; nothing was timed on a real phone. Nothing here is decided.

## In short

- **Four modules with four doors** let us change the look without retraining a mind, and change the world without breaking the look.
- **375 numbers of the engine can become settings** at no measurable cost. Most of them barely show by themselves, because the world corrects itself. Only cold and winter clearly move a whole land. So the list for the second layer should be short and chosen by what a player sees.
- **A land need not be thrown away when the engine changes.** I saved a land of 60 days made under rules 49, opened it in the engine with rules 51, and its 40 people lived on for another 60 days. This should come before edit mode.
- **A copy of a whole running world takes 1 to 5 milliseconds.** Undo, trying a change on a copy, and letting days fly without the screen stuttering all rest on this.
- **Our own neural minds fit on a phone at normal speed.** Flying days are where they cost: that sets how large a mind may be and how often it may think.
- **Edit mode can begin without a computer of your own.** A wish from the game can be built and tested in this project's workshop and come back as an update that keeps your land. Running it all at home comes later.

## 1. Four modules, four doors

| Module | What it holds | What goes in | What comes out |
| --- | --- | --- | --- |
| World | land, weather, matter, animals, bodies | deeds; what each body tries to do | what each body senses; a read-only view |
| Minds | a brain per person: today's small ones or our own network | senses as a fixed row of numbers | one thing to try, as numbers |
| Overwatcher | naming, pictures, history, suggestions | the read-only view | names and pictures beside the world; proposed deeds |
| Page | everything you see and touch | the read-only view, names, pictures | your deeds |

The rules that keep them apart:

1. **One way in.** The world changes only through a recorded deed. Yours, and any the Overwatcher proposes and you confirm, go through the same door. This exists today.
2. **One way out.** The page already reads the world through one file (`page/world.js`). The Overwatcher gets the same view and no more.
3. **Each door has its own version number.** Today a single number covers all rules, so any change sets every land aside. Proposed: one for the world's rules, one for the row of senses and actions, one for the view. A network is retrained only when the second changes.
4. **A mind's weights are a separate file.** The save names the file by its fingerprint. Trained weights are shared by everybody; what makes a person is their own memory, body and character, in the save.
5. **Spare places in the row of senses and actions**, filled with zeros and varied in training, so that a later sense does not force a new start.

**Where the work is.** The land, weather and animals are already apart, and the minds already meet the world through one small door (`minds/body.rs`). The tangle is `core/src/people`: 8,700 lines that mix the body (hunger, walking, illness), what passes between people (telling, trading, feuds) and thinking (beliefs, guesses, customs). It calls 27 different functions of the minds. First step: split it into bodies, dealings and a `Mind` door with four calls (think, sleep, born, died; what came of an act and what was seen or heard are part of the senses), with today's minds behind that door and the same fingerprint before and after. Only then does a network go in beside them, chosen when a land begins.

Beliefs, customs and stories about the god are today written as rules of the mind. With a network, they should come from it, and the code should only *watch for* them. That is the largest honest change in the whole plan.

## 2. Settings for the second layer

Six dials exist already in every land and are saved with it: warmth, rain, seasons, gravity (only for water and slopes), storms, and what stirs below the ground. *Measured*: 375 more numbers of the engine were made changeable while it runs, with the same world to the last digit and no loss of speed. So nearly anything can be a slider. The question is which ones are worth showing.

**Trials** (*measured*, no god): first 25 numbers at half and at double, six lands of 60 days each. Then the six dials and ten more numbers over 140 days with a winter, four lands each.

| Changed | People at the end | Died of want | Killed by animals, falls or blows | Dealings between peoples |
| --- | --- | --- | --- | --- |
| nothing | 33 | 5.5 | 2.8 | 108 |
| 6 degrees colder | 28 | 10.8 | 9.5 | 204 |
| 6 degrees warmer | 41 | 1.0 | 0.2 | 113 |
| seasons nearly gone | 42 | 0.8 | 0.8 | 170 |
| seasons almost twice as deep | 31 | 7.5 | 6.5 | 129 |
| rain 0.4 or 2.5 times | 32 or 41 | 6.2 or 2.8 | 2.5 or 1.0 | 112 or 193 |
| gravity 0.4 or 2 times | 43 or 34 | 3.8 or 7.5 | 2.8 or 1.2 | 115 or 151 |
| storms 0.2 or 2.5 times | 34 or 38 | 5.8 or 9.2 | 1.2 or 5.2 | 142 or 127 |
| unrest below 0.2 or 4 times | 34 or 33 | 5.5 or 8.2 | 2.8 or 2.0 | 92 or 119 |

Averages a land. Four lands are few: only cold, warmth and winter stand clear of chance, and even those need more lands before we promise them.

- **Cold and winter move everything else:** hunger, accidents with animals, dealings between peoples. They are the strongest sliders we have.
- **Nearly all other numbers vanish in the noise**, also those of minds and peoples, such as how long a grudge lasts or how far animals roam. How fast people walk was the one clear exception over 60 days.
- So choose sliders by **what the player sees happen**, and let each show what it will do by running a copy of the land ahead. Say when nothing much will change.

**A first list I would build** (limits checked in the engine, each change a recorded deed): warmth, depth of winter, rain, storms, unrest below, growth of plants, how fast things rot, walking speed, length of life, and one gravity for everything. The last one needs work first: it sits in five places. Safe ranges and side effects are in the world thread's findings, section 4.

**Never on a living land:** size of the map, steps in a day, the row of senses and actions.

## 3. Add-ons while the game runs

| Way | Cost of one small rule (*measured*) | Added size | Who can write it |
| --- | --- | --- | --- |
| Lists of numbers (a new animal, plant or stuff) | none | none | you by hand, or the model |
| Rules as data, run step by step | about 0.1 µs | tiny | the model, checked against a form |
| Small scripts inside the engine (Rhai) | 1.6 µs | 0.28 MB | the model, freely |
| Compiled pieces inside the engine (wasmi) | 0.3 µs | 0.33 MB | needs a compiler, so a computer |

Recommended order: lists first, then rules as data, and scripts once wishes keep failing for lack of words. Even scripts would take about 4% of the time here when days fly. This agrees with the proposed decision in ADR-0023, and answers its open point: an interpreter inside the engine is practical.

Every add-on is a deed that carries its full content, runs with a counted limit of steps, can't reach files, the page or the internet, and is part of the save.

## 4. Backups and changing a land's engine

- **Undo and trying ahead** (*measured*): the engine's whole memory is 9 to 10 MB. Copying it into a second engine takes 1 to 5 ms, and both live on exactly the same two days later. A few dozen past moments can stay in memory; older ones as saves of 3 MB.
- **Before every tuning or add-on:** copy, run the copy some days ahead, show what happened, then ask.
- **Lands that survive a new engine** (*measured*): saves today list values in order without names, so any new field makes them unreadable. Saved with names they are 3.1 MB instead of 2.5 MB, open in about a second, and go on exactly the same under the same rules.
- **Tried across rules** (*measured*): a land of rules 49 opened in the engine with rules 51 after about 20 new parts got a starting value, and lived 60 more days with 40 people. A land of rules 46 opened too but stopped at once, because the map itself had grown from 40 to 64 cells a side. So new parts are easy, new sizes need a small translation of their own, and each new version needs a test that opens the last one. One land each, and nobody has looked at it on the page.
- **Price:** old land, new laws. What happened before the change can be read, but no longer replayed step by step.
- **Order:** this bridge comes first. Without it, each engine edit costs the player their land.

## 5. Where the game lives

| Place | Play | Ask Claude | Own local model | Edit the engine there |
| --- | --- | --- | --- | --- |
| claude.ai page, phone or desktop (today) | yes | yes, on the viewer's own plan | no | no |
| The same page installed from the Claude desktop app | yes, to be tried | yes | yes, it may reach files and programs | yes, if the tools to build it are there |
| Own website | yes | with a key or sign-in through our server | only with the player's permission and a setting in Ollama | no |
| Own app (Tauri 2, same page and same engine) | yes, Android and desktop | with a key | yes on a computer; on a phone only small ones | on a computer |

- **Recommended:** keep the page as the home of the game. For layer three, try the installed desktop version on C's computer before building an app of our own. It works only inside C's own account, so a public release needs the website or the app.
- **Layer three without your own computer.** What these threads do all day is edit mode: change the engine, test it, update the page. A wish sent from the game, as a comment on the page, already reaches this thread. Missing are the bridge that keeps your land, and a form for the wish with a copy of the land in it. It takes an hour or so a wish, not seconds, and counts against C's Claude plan.
- **Local models on a phone** are for naming at most: in a browser test on phones, models up to 1.7 billion numbers wrote about 4 to 17 words' pieces a second, and Safari on iPhone keeps a page under 500 MB. Chrome's built-in model is not available on Android.
- The Overwatcher must therefore never be needed for play.

## 6. Running well on phones

- **Thinking is the cost** (*measured*): with 35 to 40 people a day takes 0.45 to 0.64 s, and about 90% of that is choosing what to do: 4,400 choices a day at 85 µs, each weighing 24 imagined changes. Weather, animals, fires and stones together take under 10%.
- **Normal speed is nearly free:** a day lasts four minutes. Only flying days strain a phone. The page already gives the engine at most 12 ms a picture, so a slow phone flies slower and does not freeze.
- **Move flying to a second core** (*measured*, browser slowed four times): the engine ran in the background and sent its whole memory to the page ten times a second. The page took 7 to 12 ms to take it in, always had the same world, and its longest gap between pictures was usually 17 to 33 ms. Nothing that reads the world has to be rewritten. What it buys is smooth pictures while days fly and time for drawing. The days themselves hardly go faster: with the page slowed four times, the engine manages about 0.6 days a second today without any drawing, and a second core would give perhaps 0.7.
- **What a neural mind may cost** (*measured* in a browser engine, one core):

| Numbers in the network | One thought | One step of learning on top | 40 people, one thought per game second, per day |
| --- | --- | --- | --- |
| 16,000 | 11 µs | 10 µs | 0.10 s |
| 100,000 | 21 µs | 18 µs | 0.20 s |
| 524,000 | 130 µs | 125 µs | 1.2 s |
| 1,000,000 | 250 µs | 245 µs | 2.4 s |

  A phone is perhaps three to five times slower. So about **100,000 numbers and one thought per game second** costs less than today's minds. A million is fine at normal speed but flies at about a tenth of today's wish of a day a second.
- **Count multiplications, not size.** The minds thread proposes a list of up to 24 things near a person, each read by the same small part, which then counts 24 times. Aim for 200,000 multiplications a thought, 500,000 as the limit. And think only when an act ends or something happens, at most once per game second.
- **Wide instructions** (the SIMD switch of the browser engine) halve a network's time and leave today's world the same to the last digit. Today's rules gain nothing clear from them.
- **Learn mainly through memory.** A network trained to be a good learner changes its memory, not its weights, so live learning is free and saves stay small. Separate weights for everybody at 100,000 numbers would add 16 MB per land.
- **Same everywhere** (*measured*): the network gave the same digits in the browser and as a native program, so it can live inside the engine and replays still match. The graphics chip can't promise that: use it for pictures and for training, never for the world.

## 7. Order of work I would suggest

1. Saves with names, and a version number per door (lands survive).
2. Flying on a second core, undo from memory copies.
3. Split `people` and make the `Mind` door, with nothing changed for the player.
4. The tuning deed with a first short list of settings; animals as data.
5. Our own network behind the door, as a choice for a new land.
6. Overwatcher on the page; then add-ons; then engine editing on a computer.

Before step 5, the world must reward being clever. The minds thread found that today's learning brains make only slightly better things than pure chance and keep no more people alive. My trials of the settings say the same from the other side: the world corrects nearly everything. Training a better mind in a world like that would teach it nothing.

Steps 1 to 4 need no money and no training. Step 5 is where rented computing may come in, which needs C's yes.

## Sources

- [In-browser models on phones and laptops](https://arxiv.org/html/2605.20706), [Chrome's built-in model and where it runs](https://developer.chrome.com/docs/ai/get-started.md)
- [Reaching a program on your own computer from a page](https://developer.chrome.com/docs/modern-web-guidance/guides/security/local-network-access.md), [Ollama's settings](https://docs.ollama.com/faq)
- [Tauri 2 on phones](https://v2.tauri.app/blog/tauri-20/), [WebGPU by browser](https://web.dev/blog/webgpu-supported-major-browsers?hl=en), [Rhai](https://rhai.rs/book/start/features.html), [wasmi](https://docs.rs/crate/wasmi/latest/source/README.md)
