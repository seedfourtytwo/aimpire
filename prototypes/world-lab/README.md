# World lab

The matter, weather and events of the game, designed to be easy to add to. An exploration, separate from `sim/`.

- `blocks.js`: the data. Twelve building blocks and the numbers of a world. A new block is one entry here.
- `laws.js`: fifteen separate laws. A new law is one object in the list, and none may name a substance.
- `matter.js`: what a lump is, how it feels (`feel`), and `cell()`, the few numbers a shape-and-cells physics needs per stuff.
- `hands.js`, `nature.js`: what hands and fires do, and what lies on the island.
- `check.js`: `node check.js 6000 1` checks 25 known facts and random mixes, then runs with each law switched off. `fresh-checks.txt` is the last output.
- `land.js`, `land-check.js`: weather, water, soil, plants, fire. `node land-check.js 5 20 "like Earth,dry"` counts the events per world.
- `forces.js`: gravity, touch, rubbing, and joints that stretch, give and snap, on objects made of cells (the same `{ m, p }` grid as `prototypes/open-workshop/`). `mechanics(cell(lump))` turns a stuff into its numbers. For real tries, not for imagining: 36 cells cost about a tenth of real time.
- `forces-check.js`: `node forces-check.js`, 17 checks. Levers, bows and shattering must follow without being written in.
- `shapes.js`, `yard.js`: laying out cells, and the yard on the page.
- `names.js`, `draw.js`, `lists.js`, `bench.js`, `index.html`: the page. `python3 build.py` makes `dist/index.html`, the file to publish.

An object's shape is not described here: it is a grid of cells, each pointing at a stuff, agreed with `prototypes/open-workshop/`.
Not built yet: fires that burn real fuel on the page, pressure, floating, wear, heat from rubbing, sound, most particles. Joints are about ten times weaker and springier than 3 cm of the real stuff, so hands can bend and break things.

## The slice: air, heat, fire, water and matter together
`slice.js` is a side view with 10 cm cells. Hot air rises and cannot pile up, fire is limited by the breath that reaches it, hot things shine on each other, and every lump runs the same laws as on the hearth. `node slice-check.js` runs 14 pairs of scenes that differ in one thing and prints which chains appear (11 on 31 December 2026, saved in `fresh-slice.txt`). Not yet: wind barely fans a fire, stones lose their warmth too soon, and ore in a furnace gives no metal because the fire dies in the middle.
Matter runs 25 times quicker than air (`FAST`). At 100 times, the heat held by the air was counted so heavily that small fires went out.
Known shortcuts: it is flat, 4 cm sticks are assumed, air weighs the same hot or cold except when it rises, and fuel that would burn inside a solid lump is ignored. `fire.html` shows it and has a speed test for phones.

## Ready engine or our own? (`trials/`)
Both need Rapier installed in the folder they run from and `WORLD_LAB` pointing here.
- `handover.mjs`: things live in Rapier, `forces.js` takes over for a hard knock and hands the pieces back. Works.
- `softbody.mjs`: Rapier's own bending and tearing bodies against `forces.js`. They match for slow bending at 240 steps a second, and for knocks only at about 2,000. So use them for the instant of a knock and keep `forces.js` as the reference. Open: things made of two materials, and springing back (`flick` crashes).
