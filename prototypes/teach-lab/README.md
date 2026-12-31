# Teach lab

An exploration, separate from `sim/`: can a player shape a civilisation by training small brains, and does the land keep the marks?

- `mind.js`: the first brain, now used only by the valley experiment, and the random numbers everyone uses.
- `valley.js`, `experiment.js`: the experiment. `node experiment.js 40 1000` plays 40 fresh valleys per simulated player in about 40 seconds. `fresh-seeds.txt` is that run's output.
- `dawn.js`: the playable island's rules, without drawing. People start with no fire, tools, shelter or words and try one thing on another; what comes of it is worked out in `matter.js`, and `dawn.js` adds the living part such as bushes, fish, trees and weather. Most tries do nothing. The balance numbers are in `RULES`.
- `dawn-check.js`: `node dawn-check.js 40 1000` plays 40 fresh islands for 10 years with no god, with praise only, and with praise and hints, and checks saving. A third argument tries other rules. `fresh-islands.txt` is that run's output.
- The Moments list (`note` in `dawn.js`) holds only near misses, things new to a person, mishaps and useless habits. A new one comes about every 8 seconds with a scripted god.
- `body.js`: weight. Boulders and people let go of by the hand fall, roll, push and hit. `node body-check.js` tests it in seconds.
- `index.html`, `play.js`, `scene.js`, `hand.js`, `icons.js`: the island on screen, the player's hand and the picture bubbles. Serve this folder with `python3 -m http.server` and open it.
- `matter.js`, `matter-mind.js`, `matter-check.js`: the foundation under the island. Materials have properties and every outcome follows from those; brains judge properties, so a lesson carries over to similar materials. `node matter-check.js 10 2000` plays 10 tribes in about a minute. `fresh-matter.txt` holds the runs.
- `build-page.sh`: puts the island in one file, `dist/index.html`. Publish that file: with separate files it hung at start in the creator's desktop app.
- `three.min.js`: Three.js 0.186.1 (MIT), bundled with esbuild from only the parts used.

The valley and the island are different worlds. `fresh-seeds.txt` is about the valley, `fresh-islands.txt` about the island.
