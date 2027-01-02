// What a people has worked out about you: nobody told them, each of them learns it from what they see you do.
import * as words from './words.js';

const cap = s => s[0].toUpperCase() + s.slice(1);
const sure = p => p > 0.5 ? 'and are nearly sure of it' : p > 0.3 ? 'and think it likely' : 'though they are far from sure';
const SOON = 0.12; // less than this is as good as nothing within half a minute
const days = n => n < 1 ? 'today' : n < 2 ? 'yesterday' : `${Math.floor(n)} days ago`;

/** How well they read you, in a few words. Too early to say after only a few acts. */
export const reads = g => g.seen < 8 ? g.seen ? 'They have seen too little of you to foretell what you will do' : 'They have never seen you do anything' : g.reads > 0.6 ? 'They read you well' : g.reads > 0.42 ? 'They read you now and then' : 'They can’t make you out';

/** The last time you caught them out: { came, instead, sure, step }. */
export const surprise = (s, step) => { const day = days((step - s.step) / 14400); return s.came < 0 ? `They were let down ${day}: they had hoped for ${words.COMES[s.instead]}, and nothing came.` : `You surprised them ${day} with ${words.COMES[s.came]}${s.sure > 0.2 && s.instead !== s.came ? `, when they expected ${words.COMES[s.instead]}` : ''}.`; };

/** All of it, as short paragraphs: what they count on, what they expect now, how often they were right, the last surprise. */
export function guesses(g, step) {
  const out = [], top = g.now.indexOf(Math.max(...g.now)), share = n => `${n} of ${g.seen - 1}`;
  for (const c of g.counts.sort((a, b) => b.sure - a.sure).slice(0, 4)) out.push(`${cap(words.WHEN[c.cue])}, ${c.kind === 3 ? 'they fear' : 'they count on'} ${words.COMES[c.kind]}, ${sure(c.sure)}.`);
  if (!g.counts.length && g.seen) out.push('They have found no pattern in what you do.');
  out.push(g.now[top] > SOON ? `Just now they expect ${words.COMES[top]}.` : 'Just now they expect nothing from you.');
  if (g.seen > 8) out.push(`They knew what you would do ${share(g.right)} times. Always naming what you do most would have been right ${g.common} times.`);
  if (g.surprise) out.push(surprise(g.surprise, step));
  return out;
}
