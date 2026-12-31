# Open workshop: can untrained brains invent things nobody wrote in?

A small test, apart from the island in `../teach-lab`. A thing is a side-view grid of cells, each with a material and the piece it belongs to. Nothing names, scores or lists an invention.

- **Written by us:** eight materials with five numbers each, the physics (`physics.js`), three bodily needs, seven body movements and what they give the body (`body.js`), and the ways to change a thing: add, knock off, break, join, turn, flip, heat (`edit` in `tribe.js`).
- **Not written by us:** which things get made, what they are used for, what is copied, and which later things grow from which.

- `node check.js 24 2001` compares the brains with blind choice and other setups (saved in `fresh-tribes.txt`).
- `node places.js 12 3001` tests different places, a move, and early praise (`fresh-places.txt`).
- `node gallery.js` rebuilds `page/gallery.json` for the page.

## The mind that won

`Tinkerer` in `tribe.js`: one network per person with 1,569 numbers, random at birth, learning live. It senses a change (where, how big, what stuff, what it touches) and guesses how much better than this person's best the result would be. It imagines 24 changes and tries the best one it has not tried before. Failures are not punished, old tries are gone over again, and wins are dwelt on.

The first mind (`Mind`) guessed what a thing would do for the body. That goal makes any brain timid: it learns what breaks things and polishes with tiny safe steps. The same new network with that goal does far worse than blind choice.

## Result (24 fresh tribes per setup, 9,000 tries each)

| Setup | Best things, seven movements | Without the shallows |
|---|---|---|
| New brains | 21.9 ± 1.1 | 11.2 ± 0.4 |
| Same, but changes chosen blindly | 14.4 ± 0.8 | 10.3 ± 0.3 |
| First brains | 15.3 ± 0.9 | 10.5 ± 0.4 |
| Same network guessing the outcome | 8.9 ± 0.2 | 8.0 ± 0.1 |
| Never build on old things | 9.0 ± 0.2 | 8.1 ± 0.2 |
| Never copy each other | 9.0 ± 0.4 | 8.0 ± 0.2 |
| Random piles | 7.5 ± 0.2 | 6.9 ± 0.2 |

Places (12 tribes each): time use differs 0.36 between places, 0.14 within one place and 0.06 for one tribe over time. Habits alone tell the place of 42 in 48 tribes. Tribes moved from forest to shore still climb 18% of the time, against 5% for natives. Early praise for climbing leaves 56% climbing at the end, against 7% (rafts 39% against 5%).

- Most of the win comes from one movement, pulling through the shallows, where there is always room for a better thing. The other six are nearly a tie.
- Water carriers stay hard to find, and tribes are thirsty most of the time.
- A liking from praise never fades by itself, so early praise may bend a tribe too much.
- The seven movements and the places are written by us. There is no language yet.
- Found by looking at the drawings: pieces broken in two used to hold each other up through thin air. Fixed, and everything above was measured after the fix.
