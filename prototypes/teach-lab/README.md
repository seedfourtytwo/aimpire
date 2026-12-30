# Teach lab

An exploration, separate from `sim/`: can a player shape a civilisation by training small brains, and does the land keep the marks?

- `mind.js`: one person's brain. A small neural network that starts blank and learns while it runs.
- `valley.js`, `experiment.js`: the experiment. `node experiment.js 40 1000` plays 40 fresh valleys per simulated player in about 40 seconds. `fresh-seeds.txt` is that run's output.
- `island.js`: the playable island's rules, without drawing. The balance numbers are in `RULES`.
- `island-check.js`: `node island-check.js 40 1000` plays 40 fresh islands for 30 years under five kinds of god and checks saving. A fourth argument tries other rules.
- `index.html`, `play.js`, `scene.js`: the island on screen. Serve this folder with `python3 -m http.server` and open it.
- `build-page.sh`: puts the island in one file, `dist/index.html`. Publish that file: with separate files it hung at start in the creator's desktop app.
- `three.min.js`: Three.js 0.186.1 (MIT), bundled with esbuild from only the parts used.

The valley and the island are different worlds. `fresh-seeds.txt` is about the valley, `fresh-islands.txt` about the island.
