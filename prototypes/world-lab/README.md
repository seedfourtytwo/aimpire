# World lab

The matter, weather and events of the game, designed to be easy to add to. An exploration, separate from `sim/`.

- `blocks.js`: the data. Twelve building blocks and the numbers of a world. A new block is one entry here.
- `laws.js`: fifteen separate laws. A new law is one object in the list, and none may name a substance.
- `matter.js`: what a lump is, how it feels (`feel`), and `cell()`, the few numbers a shape-and-cells physics needs per stuff.
- `hands.js`, `nature.js`: what hands and fires do, and what lies on the island.
- `check.js`: `node check.js 6000 1` checks 25 known facts and random mixes, then runs with each law switched off. `fresh-checks.txt` is the last output.
- `land.js`, `land-check.js`: weather, water, soil, plants, fire. `node land-check.js 5 20 "like Earth,dry"` counts the events per world.
- `names.js`, `draw.js`, `lists.js`, `bench.js`, `index.html`: the page. `python3 build.py` makes `dist/index.html`, the file to publish.

An object's shape is not described here: it is a grid of cells, each pointing at a stuff, agreed with `prototypes/open-workshop/`.
Not built yet: fires that burn real fuel on the page, pushing, springs, pressure, sound, most particles.
