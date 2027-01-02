# ADR-0023: Changing a running world: tuning, add-ons and the Overwatcher

- **Status:** Proposed
- **Date:** 2027-01-02
- **Deciders:** creator (+ proposing agent)
- **Supersedes / Superseded by:** —

## Context
The creator wants three layers of play in `game/`: everyday play, a wide list of things to tune while the world runs, and an edit mode that really changes the game, such as a new animal. An optional bigger model, "the Overwatcher", notices what the small minds make, suggests names and pictures, and turns the player's wishes into changes. Meddling stays the player's part: the model never changes the world by itself.

A world is its seed plus its recorded deeds, and a replay must match to the last digit (ADR-0007, ADR-0022). Today only the six `Dials` are data in the saved land; animal kinds and natural stuffs are constants.

## Decision
1. **Tuning.** One new deed at the end of the enum, `Tune { what, to }`. Values are whole numbers in fixed steps. Limits are checked in the core, not only on the page. Values are part of the save and the digest. Limits start narrow and widen by lab runs.
2. **Tables as data.** Tables move from constants into the saved world one at a time, animal kinds first. Every value is checked on loading, because a save may come from somebody else. The test of each move: a world without add-ons keeps its digest.
3. **Add-ons.** A list of new kinds, stuffs and rules. The save holds each add-on's full content and version. Adding one is a deed.
4. **Rules are data, not code:** when, who, what changes, how much. The core runs them with a counted limit of steps. They cannot reach the page, the network or files.
5. **Trial first.** An add-on or a far tuning runs on a copy of the world before the player decides. A backup is kept before it is applied. Going back means loading that backup.
6. **The helper** sits behind one door on the page (`page/helper.js`), is off by default and has a limit on requests. It proposes; checks refuse what does not hold; the player confirms. Keys never go into the page's code, saves or the repository.
7. **Names and pictures it gives are ours, not the peoples'.** They stay outside the world and its digest, apart from the peoples' own words.
8. **Engine source** is changed only on a computer where the game runs locally, on a branch, with the full checks, never in a page.

## Alternatives considered
- **Rules as WebAssembly modules.** The core itself runs in WebAssembly and would have to go through JavaScript; the lab would need its own runtime; an endless loop would freeze a phone. If data rules prove too narrow, an interpreter inside the core comes next.
- **Only a fixed list of commands.** Safer, but the creator found it too timid.
- **The model changes the world by itself.** Rejected by the creator.

## Consequences
- Every wish can be replayed, shared and undone without a model being present.
- Constants that become data may slow hot loops. A day's cost is measured before and after each move.
- The people can use a thing only in the doings the engine knows. A new doing still needs engine work.
- Revisit point 4 when wishes keep failing because a rule cannot say them.

## References
- `game/page/{novel,drawn,helper,overwatch}.js`: the trial of points 6 and 7.
- "Real-Time World Crafting", arXiv 2510.16952: a model writes limited data that a validator checks.
