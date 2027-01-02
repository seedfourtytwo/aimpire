// What a people tells of you, long after, next to what really happened. They get it wrong by themselves: nothing here makes it up.
import * as words from './words.js';

/** What it was about, as they tell it, and what somebody was busy with, as it was. Praise and blame are for a doing. */
const over = (d, act) => d === null || !words.DOINGS[d] ? '' : ` ${act < 2 ? 'for' : 'because of'} ${words.DOINGS[d].like}`;
const was = l => `${words.deed('you', l.act, l.on === null ? '' : words.name(l.on))}${l.doing === null || !words.DOINGS[l.doing] ? '' : l.act < 2 ? over(l.doing, l.act) : l.on === null ? '' : ` while they were ${words.DOINGS[l.doing].like}`}`;
const sense = f => f > 0.6 ? 'as a great kindness' : f > 0.2 ? 'as a kindness' : f > -0.2 ? 'and don’t know what to make of it' : f > -0.6 ? 'as something bad' : 'as something terrible';
const days = n => n < 1 ? 'Today' : n < 2 ? 'Yesterday' : `${Math.floor(n)} days ago`;

const KIND = new Set([0, 3, 9]), HARM = new Set([1, 4, 5]); // acts that are plainly the one or the other. What rain, a stone or a dark sun meant is theirs to say

/** What they have wrong, as a few words, or nothing. Only praise and blame have a reason that is known; what you healed or killed somebody for, you never said. */
export const wrong = l => words.list([l.doer !== 0 && 'who did it', (l.hero === 1 ? l.whom !== l.on : l.hero === 2 && l.on !== null) && 'who it happened to', l.act < 2 && l.doing !== null && l.about !== null && l.about !== l.doing && 'the reason', (KIND.has(l.act) && l.feels < -0.2 || HARM.has(l.act) && l.feels > 0.2) && 'how it was'].filter(Boolean));

/** What you really did, and what they have wrong or have made up. */
export const truth = (l, today) => wrong(l) ? `${days(today - l.day)} ${was(l)}. They are wrong about ${wrong(l)}.` : l.act > 1 && l.about !== null ? `You did that ${days(today - l.day).toLowerCase()}. The reason is their own: you never gave one.` : `That is how it was, ${days(today - l.day).toLowerCase()}.`;

/** How most of them tell it: who did it, to whom, over what, and how it felt. */
export function told(l) {
  const whom = l.hero === 0 ? '' : l.hero === 1 ? words.name(l.whom) : `all of ${words.tribe(l.whom)}`, who = l.doer === 0 ? 'you' : l.doer === 2 ? words.name(l.did) : l.doer === 3 ? words.tribe(l.did) : 'nobody knows who';
  return `They say that ${words.deed(who, l.act, whom)}${over(l.about, l.act)}, ${sense(l.feels)}.`;
}

/** The one that most tell and that still names you: what a people will say of you to whoever comes next, or nothing. */
export const loudest = (sim, which, t) => sim.legends(which, t).filter(l => l.doer === 0 && l.tell > 1 && l.tell * 3 >= l.of).sort((a, b) => b.tell * Math.abs(b.feels) - a.tell * Math.abs(a.feels))[0];

/** News, once for each deed of yours: nobody is left who saw it, it is told all the same, and it has been bent on the way. What they still have right is no news. */
export function outlived(sim, which, tribes) {
  const all = tribes.flatMap(t => sim.legends(which, t).filter(l => !l.saw && l.tell > 2 && wrong(l)).map(l => ({ t, l }))).sort((a, b) => b.l.tell - a.l.tell), today = sim.step(which) / 14400;
  return all.filter((o, i) => all.findIndex(q => q.l.step === o.l.step) === i).map(({ t, l }) => ({ key: `myth|${l.step}`, tribe: t, worth: 20, text: ['Nobody who saw it is alive,', ` and ${l.tell} of ${l.of} ${words.tribe(t).slice(4)} still tell it. ${told(l)} What really happened, ${days(today - l.day).toLowerCase()}: ${was(l)}.`] }));
}

/** Who tells it. */
export const tellers = l => `${l.tell} of ${l.of} tell it, ${words.name(l.best)} most of all. ${l.saw ? `${l.saw} who saw it ${l.saw > 1 ? 'are' : 'is'} still alive` : 'Nobody who saw it is alive'}.`;
