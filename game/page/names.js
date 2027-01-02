// Names they made up themselves, of two words they already had. You see what the parts mean; they only know what they have lived through.
import * as words from './words.js';

const N = words.DOINGS.length, SENSES = ['rain', 'cold', 'dark', 'fire', 'water', 'food', 'pain', 'stones', 'animal', 'child', 'sun'];
const DOES = ['carry', 'shelter', 'raft', 'strike', 'dig', 'climb', 'drag', 'strange meal', 'burn', 'wear', 'keep'];

/** What one part means to them, as a word of yours. */
export const part = m => m < 0 ? 'a word nobody knows any more' : m < N ? DOES[m] : SENSES[m - N];
/** “rain-climb”. */
export const gloss = n => n.parts.some(p => p < 0) ? (n.parts.every(p => p < 0) ? 'two words nobody knows any more' : `${part(n.parts.find(p => p >= 0))} and ${part(-1)}`) : n.parts.map(part).join('-');
export const spoken = name => name.map(words.spell).join(' ');
/** One line for a name: what it is for, the name, what the parts mean, and how many say it. */
export const line = n => `${n.what % 8 === 0 ? 'You are' : `${cap(words.thing(n.what))} ${n.what % 8 === 1 ? 'are' : 'is'}`} “${spoken(n.name)}”, ${gloss(n)}.${n.say < n.any ? ` ${n.say} of ${n.any} say it so.` : ''}`;
const cap = s => s[0].toUpperCase() + s.slice(1);

/** All words a people has, for what they do and what they sense, those most use. */
export const known = (sim, which, t) => [...sim.words(which, t).filter(w => w.use > 1).map(w => ({ sound: w.sound, means: w.doing })), ...sim.senseWords(which, t).filter(w => w.use > 1 && w.use > w.others).map(w => ({ sound: w.sound, means: N + w.sense }))];

/** You first, then peoples, then the rest; at most so many. */
export const list = (sim, which, t, most = 8) => sim.names(which, t).filter(n => n.say > 1).sort((a, b) => a.what % 8 - b.what % 8 || b.say - a.say).slice(0, most);
