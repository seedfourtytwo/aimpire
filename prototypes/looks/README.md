# Five looks for the same land

A trial for choosing a graphic direction, apart from the game. `styles.js` redraws the finished picture of `game/page` as a small model, a watercolour, cave pigments, glowing minds or a land under glass. `looks.js` is the row of buttons. Live page: https://claude.ai/artifact/HeJ79djT6ecTc6bfwLVpPd (see the plan "Aimpire: the plan").

To build it: copy `game/page` from branch claude/project-thread-477w0h (commit 9760f01) to `game/page-looks`, apply `page.patch` there, add the two files, put a saved land at the path named in `build.mjs`, and run `node build.mjs`. The page keeps its land in its own storage, never in the game's.

What is real: the land, the people, everything they made. What is a sketch: in the minds look, the game knows how many people heed somebody, and the page draws the thread to the nearest ones.

Not tested: a real phone. Watercolour and pigment read the picture 56 to 72 times for each dot, so they are the ones to time first.
