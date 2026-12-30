# Teach lab

An exploration, separate from `sim/`: can a player shape a civilisation by training small brains, and does the land keep the marks?

- `mind.js`: one person's brain. A small neural network that starts blank and learns while it runs.
- `valley.js`, `experiment.js`: the experiment. `node experiment.js 40 1000` plays 40 fresh valleys per simulated player in about 40 seconds. `fresh-seeds.txt` is that run's output.
- `island.js`: the playable island's rules, without drawing. `node island-check.js` plays it for 30 years and checks saving.
- `index.html`, `play.js`, `scene.js`: the island on screen. Serve this folder with `python3 -m http.server` and open it.
- `three.min.js`: Three.js 0.186.1 (MIT), bundled with esbuild from only the parts used.

The valley and the island are different worlds. The published figures come from the valley.
On the island, praise changes habits, but tribes with a simulated good teacher did not clearly outlive untaught ones.
