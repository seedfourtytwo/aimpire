# Project status

> Every agent session reads this first and updates it last.

**Phase:** foundation done (F1–F6). M0 "petri dish" is built and playable with rule minds; next is running experiment E0 with real models, then M1.
**Last updated:** 2027-01-02 by the stack thread (the game); 2026-10-06 for `sim/`. Handoff: [`handoff-e0-pilot.md`](handoff-e0-pilot.md).

## The game (since 2026-12-31)
The project is now a god game, built in [`game/`](https://github.com/seedfourtytwo/aimpire/tree/claude/project-thread-477w0h/game) on branch `claude/project-thread-477w0h`. The research simulator below is paused and unchanged. Plan: https://claude.ai/artifact/VitV9KWsLFCCXV54EmZSoa
- **Done:** step 1, the foundation: core, deeds, saves, replay, lab, and a page to try it.
- **Waiting on the creator:** ADR-0022 (stack) is Proposed; pausing `sim/` was announced, not yet confirmed.
- **Done:** steps 2 and 3, the living island with matter, weather and breaking, and the minds.
- **Done, on the First land page:** steps 4 and 5 and a first go at 6. Two tribes of blank minds; a hand that holds, throws, heals, kills, rains, strikes, grows and carves; everybody reads each act in their own way; fires and nights; things that stay standing, clothes, their own words; a story of the land and a comparison of the peoples.
- **Done since:** beliefs about the god, hunting, springs and herds, peoples that split (up to four), and a winter with a price: numbers in `game/core/tests/winter.txt`. The page warns 22 days ahead and says afterwards what winter did.
- **Known limits:** teaching does not yet decide who lives through winter (Grow does). Peoples differ more in text than on screen. Big stones don't break. Never tried on a real phone.
- **Done since:** people put spare food by with things they made, and the page shows it. About two thirds find a good way alone; it is not shown to save lives (`game/core/tests/stores.txt`).
- **Done since:** real frost that closes the shore and buries roots, ice, herds in balance beside people, skills that spread slowly, cold bodies that need more food, signs of hunger on people, a sign at each home for what its people is known for.
- **Teaching and winter:** with the softer frost, praising warm clothes prevents about one winter death in five (4.8 +- 1.7 of 100, 96 lands, `game/core/tests/teaching.txt`). On one land luck is larger, so the page does not promise it.
- **Lasting influence (RULES 23):** `Liking::due` follows the god's share of a taste from elder to child; `Tribe::taught` holds the first and last praise. The golden sign gains feathers; a habit that outlived everybody is told.
- **Buildings (RULES 24):** standing things get longer while people build at them (`core/src/marks`, `core/tests/building.txt`).
- **Direction, C, 1 Jan 2027:** go on alone for some days; innovative, organic, unpredictable, never scripted; more direct god powers welcome.
- **Gifts (RULES 28):** the player shapes a thing cell by cell and sets it down; people guess uses for it themselves (`core/src/people/gifts.rs`, `page/shape.js`). Needs the land to have its stuffs, and the thing to hang together.
- **Trails and heaps (world thread):** worn paths and scraps of meals that outlast a home.
- **Away:** a day passes for every hour away, ten at most, never into winter or while a people is dying (`page/away.js`).
- **Tree of ideas:** a people's inventions growing out of each other; things are named after their inventor (`page/ideas.js`, `tree.js`, `words.inventor`). Read only, nothing in the rules.
- **Dreams, heads, tools, chronicle (RULES 30):** send somebody an idea; look inside a head and see what they expect and what comes; things shaped with things; the story told by season (`page/dreams.js`, `mind.js`, `annals.js`).
- **Lands that differ, seldom events, Raise and Dig (world thread), `science()` in Compare (minds thread).**
- **Rites (RULES 32):** whoever lacks something makes three moves drawn by chance and credits them with what follows; those near join and copy. The god can answer (`core/src/people/rites.rs`, `page/rites.js`, `lab rites 4 60 11 [god]`). On 4 lands 27 people alive with rites and 26 without.
- **Peoples who meet (RULES 34, minds thread):** let be, show, hand over food, take it, drive off; what came of it and hearsay make them friends or enemies (`core/src/people/strangers.rs`, `lab meet`). A deed that failed is kept apart (`Dealt::won`). Praise right after a meeting is about that meeting, and the card says so.
- **The dark sun (RULES 36):** once a third of the people are born here and love or fear the god, the sun can go dark, once in 30 days. Everybody stops; the surest of each people says what it was about (a doing of theirs, or another people) and most follow (`core/src/people/omens.rs`, `page/omen.js`). Awakens around day 20 to 40.
- **Stars with iron, borrowed words (RULES 35 to 38), voices and fat (39):** see `game/README.md`.
- **Forgetting, new ages (RULES 40):** `core/src/people/ages.rs`. The player can make a people forget what it was taught (`Deed::Forget`). When nobody is left, `page/ended.js` gives an account of the land and `Deed::Wake` lets two new peoples wake there, who find the best of what the last ones knew and guess what it was for. At most four peoples live at once, eight in a land's history.
- **Why they go hungry:** `core/src/people/fare.rs` counts what people eat against what they use up, and what each way to get food brings; `page/fed.js` shows it. Nothing in the rules looks at it.
- **Ties on the land:** `page/ties.js` draws what goes from people to people between their homes.
- **RULES 41 and 42:** stars mended, food at left homes (world thread); hungry people weigh what fed them lately, so a praised habit no longer starves them (minds thread, `tests/habit.rs`).
- **Somebody to follow:** `page/follow.js`.
- **Cold tester 11 (AI, almost three years):** alive as peoples, thin as persons; loved the first winter, the dark sun, their own hide coat changed by an enemy. Tomorrow yes, next week no, because nothing builds up by year 3.
- **RULES 43 to 46 (live since 2 Jan 2027):** lives of over a year and 40 people on a land; customs bound to a place, with a word of their own (`core/src/people/creed.rs`, `page/cairns.js`); homes that grow into places (`core/src/marks`, `page/places.js`); each person learns to guess what the god does next (`page/guess.js`). Saves are packed (`core/src/pack.rs`).
- **One story of a deed:** `page/chain.js` links a deed, what it was taken for, what they still hold and how they live. `page/moments.js` tells each kind of news less the more often it was told, and while days fly only weighty news comes.
- **Cold tester 12 (AI, three years):** "what happens feels organic, how it is told feels like a machine". Tomorrow yes, next week probably not: three years of care left almost no bond.
- **RULES 47 to 51 (live since 2 Jan 2027, 17:20 UTC):** a small island beyond the sea that only wind and raft reach (`core/src/people/adrift.rs`, `page/shore.js`); stories about the god passed from parent to child and bent on the way (`legends.rs`, `page/legends.js`); bodies that differ and are inherited (49); woods that come back as another kind, groves, lasting paths (50, `core/tests/lasting.txt`); names made of two known words (51).
- **Cold tester 13 (AI, three years):** loved being misread, drawings that became roofs and rafts, the dark sun, and a grudge from an act 200 days earlier. Year 3 had "nothing new to react to"; wants consequences to come as something to answer. Led to `page/parting.js` with `remains.js` (last page of a people that is gone, and what of it goes on) and `pleas` in `page/rites.js` (begging in vain is brought to the player).
- **Planning until 3 Jan 2027, 15:00 UTC, no new features (C):** own neural minds, the Overwatcher and three layers of play. The one plan: https://claude.ai/artifact/Krids63xfWcm3tWPcbxZQd . What the engine allows, with measurements: `docs/research/93-engine-next-step.md`. A change of rules waits for that plan, also RULES 52 (worn-down land) and 53 (prayers in vain).
- **Last checks:** see the newest commit.

## Current state
- **Goal:** emergence. See what civilizations, political orders and beliefs arise when the models decide for themselves (ADR-0019).
- **Order (ADR-0015):** F1–F6, then M0 petri dish, M1 seasons and a voice, M2 two tribes, M3 generations, M4 living world, M5 knowledge, M6–M8 society. Side tracks: the **Lab** (ADR-0020) and **native minds** (ADR-0021).
- **ADR status:** 0001–0021 accepted (0020 and 0021 by the creator on 2026-10-06).
- **Tests:** 478, all green; `just check` is what CI runs (about 2 minutes).
- **Repo settings:** `main` is protected (PR required, `ci-ok` required, squash only). The G1a protected-path job is in `ci.yml`; the creator reports the admin bypass removed and the `protected-change` environment created (2026-10-06).

## How to play
[`docs/guide/play-m0.md`](../guide/play-m0.md) has the full guide. In short:
```
cd sim && uv sync
uv run aimpire run m0 --mind rule:half_full --seed 1 --years 5 --out ../runs
uv run aimpire run m0 --mind rule:greedy --seed 1 --years 5 --set world.gravity=950000 --out ../runs
uv run aimpire lab twin m0 --set world.gravity=900000 --mind rule:half_full --seeds 1-3 --years 2 --out ../runs/lab
cd .. && python3 -m http.server 8000   # then open client/replay/index.html?src=/runs/<run>/replay.json
```
Minds: `rule:random|greedy|half_full|msy`, `mock`, or a profile (`profiles/ollama-8k.toml` (E0), `profiles/ollama-example.toml`, `profiles/anthropic-haiku-4-5*.toml`, the OpenRouter template). Run `aimpire qualify <profile>` before spending money.

## Done
- [x] **F1–F3:** bootstrap, deterministic core, ledger and invariants.
- [x] **F4:** metrics, frames, charts, replay and notebook (#12, #15, #16). F4d playable replay: charts, map overlay, council panel with the mind's verbatim journal (#37).
- [x] **F5:** contracts, providers, places, observation and renderers, validator, council barrier, budgets, run store (#11, #13, #14, #17, #19, #20). Leak fixes: per-civ names; travel through known places only (#22).
- [x] **F6:**
  - live adapters: OpenAI-compatible for Ollama and OpenRouter, and Anthropic, with profiles (#23);
  - `aimpire qualify` and `aimpire batch` (#28).
- [x] **Lab:**
  - W0 world constants and integer physics laws, and LAB0 knob registry and `--set` (#26, #27);
  - LAB1 `aimpire lab twin`; observed travel days follow W0 walking speed (#35);
  - the prototype page is an artifact, not in the repo.
- [x] **M0:**
  - M0a world and regrowth (#30, #31);
  - M0b tribe, work, scouting, hunger (#32);
  - M0c calibration: 1 km tiles, neighbours 1 day apart; baselines; `aimpire run` (#33, #34);
  - M0d reference bands over 200 seeds, and M0e E0 pre-registration (#36).
- [x] **Plans:**
  - Tinkering Lab (#21);
  - native minds (#24);
  - M0 spec (#25);
  - spending: $20 a month, providers OpenRouter, Anthropic and Ollama (#18).

## Next up
- [ ] **Creator:** see the handoff note: accept or amend ADR-0020 and ADR-0021; the GitHub settings; add keys; decide the open items.
- [ ] **E0 pilot** (next; runs on the creator's laptop, see [`handoff-e0-pilot.md`](handoff-e0-pilot.md)):
  - build `qwen3-8b-8k` from `profiles/qwen3-8b-8k.Modelfile`, qualify `profiles/ollama-8k.toml`, run `e0-ollama-pilot.yaml` (about 11 h at the measured 40–130 s a council);
  - apply the pilot's seed rule (pre-registration section 8), then `e0-ollama.yaml` (about 2½ days);
  - then Haiku, about $5 realistic and under $12 worst case.
- [x] **E0 setup fix (2026-10-06):** plain `qwen3:8b` at Ollama's default context truncates replies; the E0 Ollama files and the pre-registration now name `profiles/ollama-8k.toml` (8,192-token context, 6,144-token output cap). No E0 run existed before this change. The dry run passes.
- [ ] **Small fixes found on the way** (any session):
  - cache place data per tick; about 60 % of run time goes to rebuilding it;
  - guard against two runs writing to the same `--out` folder at once (the spend scan reads a half-created db);
  - `qualify` order-validity is undefined for minds that send no orders, so `rule:half_full` shows FAIL;
  - move protected tests off the `stub` world and the `hold` / `forage_nearest` placeholder rules, then delete them;
  - store OpenRouter's reported cost in the run store, and request usage accounting.
- [ ] **M1:** seasons and a voice (backlog to be specified after E0's pilot). **LAB2** sweeps with M0d machinery. **Native minds** N0–N1 can start now (M0 transcripts exist).

## In flight
- **Game track (exploration, 2026-12-30):** `prototypes/teach-lab/` tests small brains that learn live from a player's praise and from carved stones, and has a playable island. It is separate from `sim/` and waits for the creator's decision on the concept.

## Known blockers
- No API keys yet. Live runs need `ANTHROPIC_API_KEY` or `OPENROUTER_API_KEY` as environment variables, or a local Ollama.
- Cloud sessions cannot reach the creator's Ollama; live local-model runs need a Claude Code session on the laptop.
- `ci.yml`, `dependabot.yml` and the feature issue template still say "E1" and "E5" in comments.
