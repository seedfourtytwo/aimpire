// What a people tells of you, long after, next to what really happened. They get it wrong by themselves: nothing here makes it up.
import * as words from './words.js';

/** What it was about, as they tell it, and what somebody was busy with, as it was. Praise and blame are for a doing. */
const over = (d, act) => d === null || !words.DOINGS[d] ? '' : ` ${act < 2 ? 'for' : 'because of'} ${words.DOINGS[d].like}`;
const was = l => `${words.deed('you', l.act, l.on === null ? '' : words.name(l.on))}${l.doing === null || !words.DOINGS[l.doing] ? '' : l.act < 2 ? over(l.doing, l.act) : l.on === null ? '' : `, who was busy with ${words.DOINGS[l.doing].like}`}`;
const sense = f => f > 0.6 ? 'as a great kindness' : f > 0.2 ? 'as a kindness' : f > -0.2 ? 'and don’t know what to make of it' : f > -0.6 ? 'as something bad' : 'as something terrible';
const days = n => n < 1 ? 'Today' : n < 2 ? 'Yesterday' : `${Math.floor(n)} days ago`;

/** What they have wrong, as a few words, or nothing. */
export const wrong = l => words.list([l.doer !== 0 && 'who did it', (l.hero === 1 ? l.whom !== l.on : l.hero === 2 || l.on !== null) && 'who it happened to', l.doing !== null && l.about !== null && l.about !== l.doing && 'the reason'].filter(Boolean));

/** What you really did, if they have it wrong, and what about it is wrong. */
export const truth = (l, today) => wrong(l) ? `${days(today - l.day)} ${was(l)}. They are wrong about ${wrong(l)}.` : `That is how it was, ${days(today - l.day).toLowerCase()}.`;

/** How most of them tell it: who did it, to whom, over what, and how it felt. */
export function told(l) {
  const whom = l.hero === 0 ? '' : l.hero === 1 ? words.name(l.whom) : `all of ${words.tribe(l.whom)}`, who = l.doer === 0 ? 'you' : l.doer === 2 ? words.name(l.did) : l.doer === 3 ? words.tribe(l.did) : 'something nobody knows';
  return `They say that ${words.deed(who, l.act, whom)}${over(l.about, l.act)}, ${sense(l.feels)}.`;
}

/** The one of yours that most tell: what a people will say of you to whoever comes next, or nothing. */
export const loudest = (sim, which, t) => sim.legends(which, t).filter(l => l.tell > 1 && l.tell * 3 >= l.of).sort((a, b) => b.tell * Math.abs(b.feels) - a.tell * Math.abs(a.feels))[0];

/** News, once for each story: the day nobody is left who saw it, and it is told all the same. */
export const outlived = (sim, which, tribes) => tribes.flatMap(t => sim.legends(which, t).filter(l => !l.saw && l.tell > 2).map(l => { const today = sim.step(which) / 14400, bent = wrong(l); return { key: `myth${t}|${l.step}`, tribe: t, worth: 20, text: ['Nobody who saw it is alive,', ` and ${l.tell} of ${l.of} ${words.tribe(t).slice(4)} still tell it. ${told(l)} ${bent ? `What really happened, ${days(today - l.day).toLowerCase()}: ${was(l)}.` : 'And that is how it was.'}`] }; }));

/** Who tells it. */
export const tellers = l => `${l.tell} of ${l.of} tell it, ${words.name(l.best)} most of all. ${l.saw ? `${l.saw} who saw it ${l.saw > 1 ? 'are' : 'is'} still alive` : 'Nobody who saw it is alive'}.`;
