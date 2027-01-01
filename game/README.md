# Aimpire, the game

The build plan C reads is [Aimpire build plan](https://claude.ai/artifact/VitV9KWsLFCCXV54EmZSoa). The reasons are in `docs/adr/0022-game-stack.md`. This folder does not touch the older research simulator in `sim/`.

| Folder | What it is | It must not |
| --- | --- | --- |
| `core/` | The simulator, in Rust: time, chance, deeds, land, things, saving to bytes | read a clock, a file or the internet, or know it is drawn |
| `web/` | A thin door from the browser to the core | hold a rule |
| `lab/` | Worlds without a screen: `lab replay`, `lab script`, `lab each`, `lab whole`, `lab tribes` | use other rules than the game |
| `page/` | What you see: `look.js` draws stones and light, `country.js` the living land, `waters.js` where sea, pools and snow begin and end (give every such material its own cache key), `upheaval.js` landslides and quakes, `animals.js` the animals, `folk.js` the people and what they hold, `clothes.js` what they wear, `blaze.js` the fires, `easy.js` keeps it smooth on slow devices, `heaven.js` what the hand sends down, `words.js` says it in words, `hand.js` is your hand, `card.js` the one you look at, `moments.js` news, `sheets.js` the story, family lines and comparison, `sound.js` every sound, `main.js` ties them together, `keeper.js` and `keeping.js` save, `world.js` calls the core | decide what happens |

## Where new work goes

- **World** (matter, forces, weather, fire): new files in `core/src/`, each a `Part` (see `part.rs`), listed once in `World::parts` and once in `World::digest`. A part says how often it takes a turn. What two parts both need goes in `Shared`; parts never call each other.
- **The land** is the island in `core/src/weather/`: one day every four minutes, wrapped in metres by `land.rs`. New daily laws go in `DAY` in `weather/days.rs`; what can be picked up where is in `weather/lies.rs`. `SHOW=1 cargo test -p aimpire-core --test uneven -- --nocapture` draws maps. Rain sinks in, creeps downhill below the roots and wells up as springs. `Land::new` waits, whole years at a time, until there is food and water for whoever arrives; `lab whole 80 22` says on how many lands both peoples live. How hard winters are is `POLE`, `WHITE` and `SPELLS` in `weather/days.rs`; `lab warm 24 200 one` and `lab years 16 3` say what they cost, `core/tests/winter.txt` what they cost last.
- **How lands differ**: `core/src/weather/nature.rs` draws from the seed what a land is like (islands, warmth, rain, soil, rocks, sea, animals); `Land::wild` keeps it if somebody can live there. `Land::new` is the plain middle land that checks of single laws use. `lab lands 12` shows them, `lab apart 24 240` measures how differently people live on them, `core/tests/apart.txt` has the last numbers.
- **What comes seldom**: `core/src/weather/seldom.rs`: years that run warm or cold, ash before the sun, a sickness of one sort of tree, a frozen sea that carries. None has a date; each needs the land to be ready for it. `lab events 48 2` counts them. A new one goes there, in `DAY`, and at the end of `Event` and of `EVENTS` in `page/world.js`.
- **Animals**: `core/src/beasts/`, one by one, two seconds at a time. Kinds are lines of numbers in `kind.rs`; the dead are real matter in `remains.rs`, and `Land::matter_at` lists it with what the ground offers. People scare them through `beasts.frights`, and `strike` kills. Whoever strikes a big one and fails may get hurt (`fights` in `kind.rs`). `core/tests/beasts.rs` lets them live for decades. Nothing caps their numbers but food, hunters and, for wolves, room. They learn whom to fear (`alarm`). After every change to animals, plants or weather run `lab hunted 24 240` (with people, ten minutes): deer should be there on nearly all lands. `lab grazing 24 5` (half a minute, without people) is the second check, and never enough alone: people scare animals and wear the land short.
- **Fires**: `core/src/fires/`, small real fires with fuel, heat, smoke and ash. Lightning, lava, wildfires and rubbing (`craft/kindle.rs`) start them; people feed, fetch and lose them in `people/flame.rs`. Without a fire near, nothing can be baked or burnt. `core/tests/fires.rs`.
- **What people leave behind**: `core/src/marks/`: things that stay standing and serve whoever comes, and ground worn by feet. Weather, rot, fire and stones take them down. `core/tests/marks.rs`. `page/works.js` draws them.
- **Keeping food**: `core/src/craft/keep.rs`. `spoils` is the share of food that goes bad in a day in or on a thing, from warmth, rain, wet ground, moving air, salt and animals; `holds` how much food fits. `core/tests/keep.rs`.
- **What people wear**: `wrap` in `core/src/craft/doings.rs` says how warm a thing is around the shoulders, `Worn` in `core/src/people/body.rs` keeps it on and lets it fray.
- **Day and night**: `weather/hours.rs`, from `Land::light` and `Land::heat`. A day begins at dawn and a third of it is night.
- **What a god does to sky and land**: `weather/acts.rs`: a shower, lightning, a grove. `core/tests/acts.rs`.
- **Air, fire, heat and smoke** up close: `core/src/slice/`, a side view in cells of 10 cm. Not wired into the world yet. `core/tests/slice.rs` holds the chains of cause and effect that must appear by themselves.
- **Knocks, breaking and bending**: `core/src/knock/`. `strike` and `bend` take a thing of cells and hand back what is left of it. Not wired to the big stones of the world. One costs 0.1 to a few thousandths of a second. `core/tests/knock.rs` asks what must come out by itself: levers, a bent stick that throws, pots that shatter, metal that stays bent.
- **Things people make**: `core/src/craft/` is the world behind the minds' `Body` trait, with real matter: every cell of a thing points at a stuff with its own numbers, and changes go through the hands and laws in `matter/`. New ways to change a thing go in the list in `craft/change.rs`, new uses in `craft/doings.rs`. `SHOW=1 cargo test -p aimpire-core --test craft -- --nocapture` draws the best things a tribe made; look at them after every change, because tribes live off mistakes in the physics.
- **Minds**: `core/src/minds/`. They learn live and decide what to do and what to change. They see the world only through the `Body` trait in `minds/body.rs`, which the world implements. `Minds::act` lets one person do one thing and returns a `Tried` note with the reason, the earlier thing and whose example or praise was behind it. `core/tests/minds.rs` proves that brains beat blind choice, in a small stand-in world (`core/tests/workshop/`). Run it after every change to minds or matter. One `Chance` per person: `Chance::new(seed, "person", id)`.
- **People**: `core/src/people/` gives the minds bodies: needs, walking, children, death, a tribe with a home. New needs and urges go in `body.rs`, where a doing can be done and what living does to the land in `ground.rs`, birth and death in `life.rs`. `lab tribes 12 60` lets people live on many lands and says who survived and how different the tribes are; run it after every change to hardship, land or matter. `core/tests/people.rs` is the standing proof.
- **Traces**: feet wear trails (`tread` in `core/src/marks/mod.rs`, `steer` in `core/src/people/body.rs`) and meals leave heaps (`core/src/people/heaps.rs`). Nobody plans either. `lab traces 8 260` counts them and draws the worn ground, `core/tests/traces.rs` is the standing proof. The page draws trails in `page/trails.js`.
- **Speech**: `core/src/minds/tongue.rs` is what sounds mean to one person, `core/src/people/speech.rs` is calling, answering, helping each other and carved words. Nothing lists what a sound means. `lab speech 24 30` compares lands with words, with one sound for everything and without calls; `core/tests/speech.rs` is the standing proof. `lab carved 48 22` says how much a carved word moves a tribe, and how far that hangs on their trust in the god.
- **Beliefs**: `core/src/people/beliefs.rs`. A new circumstance people can notice goes at the end of `Cue` and `CUES`, and in `moment`; it says what a body notices, never what it means. `lab beliefs 24 40` shows what they believe and whether it is so.
- **Bonds**: `core/src/people/bonds.rs` is who likes whom, and how a people that grows apart becomes two. No split is planned anywhere. `lab splits 12 125 4` shows when peoples part; without the 4 it also leaves out family, help or beliefs one by one. `core/tests/bonds.rs` is the standing proof.
- **Praise**: `Minds::praise`. It weighs most when it singles a doing out (`Person::heed`). `lab praise 60 30` compares gods; run it after every change to praise, because whatever people do most is easily praised most.
- **The dark sun**: `core/src/people/omens.rs`: does nothing by itself. Who feels surest says what it was about, and that sways tastes or feelings about another people.
- **Rites**: `core/src/people/rites.rs`: moves against a lack, drawn by chance and kept by what happened to follow. None of them does anything to the world, and the rules give none a meaning. `lab rites 4 60 11` shows which lasted, and with `god` what answering does.
- **What people make of the god**: `core/src/people/signs.rs`: every act is a sign, and `read` is the one place that decides what somebody takes it to be about. `harm.rs` is blows, falls and fear; `core/src/flight.rs` bodies in the air. `core/tests/hand.rs`.
- **What stays in the ground**: `core/src/weather/fertile.rs`: goodness where heaps rotted, clay baked hard under fires, freshness after a god's rain. So later years differ from the first: old homes are the best gardens. `lab gardens 4 360` measures it, `core/tests/ground.rs` holds it, `page/blooms.js` shows it.
- **A storm in the hand**: `Deed::Lead`, a small shower with each step; it gathers until it strikes (`lead` in `weather/acts.rs`).
- **Why several peoples last**: `room` in `core/src/people/life.rs`: crowded peoples have fewer children. Without it chance alone fills a land with one.
- **Raising and lowering the ground**: `core/src/weather/mould.rs`, one `Deed::Mould` for each touch while the finger is held (`hold` in `page/hand.js`). Water runs on at once, the sea comes in below 0, and each touch leaves strain that can end in an earthquake. `core/tests/mould.rs`.
- **Something new a god can do**: one line at the end of `Deed`, and the part that understands it.
- **Keeping saves elsewhere**, such as a database: a new object with `claim`, `keep` and `fetch` in `keeper.js`.

An idea starts in `prototypes/` in JavaScript, with checks. It moves here once those pass, and its checks become tests in `core/tests/`.

## Rules that keep every machine the same

- Chance only from `chance.rs`; sines, powers and the like only from `maths.rs`.
- Never walk a `HashMap` or `HashSet`. Use a `Vec` or `BTreeMap`.
- `vendor/glamx` is one crate under the physics, copied so its cosines are the same everywhere. Keep the patch when updating Rapier, or check that it is no longer needed: `check.sh` compares 60 lands.
- State that matters is in `digest`, or a difference in it goes unnoticed.
- When the same deeds lead to another world than before, raise `RULES` in `lib.rs`. Older saves are then set aside, not continued. Carrying them over is not built yet.

## Commands

- `node page/try.mjs` uses the built page like a person and checks that no land is lost. Needs Playwright.
- `./check.sh` runs everything: tidy code, tests, and the same world in the browser's version and outside it. Run it before a commit.
- `cargo build --release -p aimpire-web --target wasm32-unknown-unknown --target-dir target && (cd page && npm ci && npm run build)` makes `page/dist/index.html`, one file to open or publish.
- Needs Rust with `rustup target add wasm32-unknown-unknown`, and Node 22.
