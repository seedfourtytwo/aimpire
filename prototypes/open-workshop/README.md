# Open workshop: can untrained brains invent things nobody wrote in?

A small test, apart from the island in `../teach-lab`. A thing is a side-view grid of cells, each with a material and the piece it belongs to. Nothing names, scores or lists an invention.

- **Written by us:** eight materials with five numbers each, the physics (`physics.js`), three bodily needs, seven body movements and what they give the body (`body.js`), and the ways to change a thing: add, knock off, break, join, turn, flip, heat (`edit` in `tribe.js`).
- **Not written by us:** which things get made, what they are used for, what is copied, and which later things grow from which.

`node check.js 12 1000 out.json '^free'` measures setups (the last part picks them). `node gallery.js` rebuilds `page/gallery.json` for the page.

## Result (12 fresh tribes per setup, 12,000 tries each, seeds 1001 to 1012, saved in `fresh-tribes.txt`)

- They do invent. Best things summed over the seven movements: 14.9, against 3.4 for the best natural piece and 7.8 for random piles.
- Building on earlier things (6.8 without) and copying (7.7 without) carry this. Choosing blindly invents more (19.9) but leaves people in dire need of water 60% of the time, against 9%.
- Praise for climbing during the first third still doubles climbing at the end (11% to 22%). Praise for rafts is weak (5% to 9%), for bone not distinguishable from luck.
- Tribes hardly diverge: their things are no less alike than random piles, and time use differs 12% between tribes against 6% for one tribe over time.
- Known faults: clutter is free, roofs hit a ceiling at 2.3, soaked grass is too generous, and the movements are fixed.
