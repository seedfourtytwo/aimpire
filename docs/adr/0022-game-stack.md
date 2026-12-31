# ADR-0022: The game's stack: a Rust simulator, drawn in the browser

- **Status:** Proposed
- **Date:** 2026-12-31
- **Deciders:** creator (+ proposing agent)
- **Supersedes / Superseded by:** for `game/` only, departs from ADR-0002 (PixiJS client), ADR-0003 (Python) and ADR-0012 (integers only). Those still hold for `sim/`.

## Context
The project turned from a research simulator into a god game (creator, 2026-12-30 and 31): blank minds in a world of real materials and forces, shaped by the player, running in a browser and on Android, and possibly online with several players later. On 2026-12-31 the creator asked for an intelligent stack in modules, saving that can move to a database, and for the building to start.

Measured on one core of the same machine, times in ms:

| Work | JavaScript | Rust in WebAssembly (SIMD) | Rust, native |
| --- | --- | --- | --- |
| `forces.js` loop, 270 cells, 1 s of movement | 503 | 349 | 247 |
| 1,000 thoughts with learning, 256-64-64 | 153 | 26 | 15 |
| Heat on a 256 by 256 grid, 100 steps | 29 | 2.6 | 2.0 |

The JavaScript brain uses 64-bit numbers as in the prototype and the Rust one 32-bit, so part of that gain is the number size. WebAssembly and native Rust gave identical bits. JavaScript's sine, tanh and exp may differ between browsers.

## Decision
- **Simulator:** Rust, in `game/core`, compiled to WebAssembly for the page and natively for the lab and any later server. No I/O, clock or graphics in it.
- **Whole things** move by Rapier (`rapier3d`, pinned, `enhanced-determinism`). Matter, bending, breaking, heat and weather are our own.
- **Floats are allowed** in the game's state, because Rapier needs them. Sameness is kept by `libm`, pinned versions and a bit-exact check, not by integers.
- **Deeds:** every act of a god is a recorded message. Seed plus deeds is the whole history.
- **Saves** are bytes made by the core and kept by one small piece of the page. No database until there is a server.
- **Drawing:** Three.js on WebGL 2. WebGPU still lacks Firefox on Android and Linux, so it may only ever add looks.
- `sim/` is paused, unchanged.

## Alternatives considered
- **Unity, Godot, Bevy:** their strength is the editor and the graphics. We need the simulator apart from both. Bevy also changes its interfaces every few months.
- **All JavaScript:** quickest to change, and stays the place for trials. Slower for brains and grids, and results can differ between browsers.
- **Python core:** does not run well in a page or on a phone.
- **Rules on the graphics card:** results are slow to read back and differ between cards.
- **A database from the start:** nothing to share yet.

## Consequences
- The same world runs in a page, on a phone, in a fast lab and later on a server.
- Two languages, and a port for every trial that succeeds.
- A change of rules, or of Rapier's version, can make old saves unreadable. They are set aside, not converted.
- Revisit if the page cannot stay smooth on the creator's phone, or if Rapier's own soft bodies prove good enough to replace our forces.

## References
- [Rapier on determinism](https://rapier.rs/docs/user_guides/javascript/determinism)
- [WebGPU support in browsers](https://web.dev/blog/webgpu-supported-major-browsers)
- `prototypes/world-lab/` on `claude/project-thread-7cvyag`, `prototypes/open-workshop/` on `claude/project-thread-0uhdsn`
