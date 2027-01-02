// What a people tells of you, long after, next to what really happened. They get it wrong by themselves: nothing here makes it up.
import * as words from './words.js';

const over = d => d === null || !words.DOINGS[d] ? '' : ` over ${words.DOINGS[d].like}`;
const sense = f => f > 0.6 ? 'as a great kindness' : f > 0.2 ? 'as a kindness' : f > -0.2 ? 'and don’t know what to make of it' : f > -0.6 ? 'as something bad' : 'as something terrible';
const days = n => n < 1 ? 'Today' : n < 2 ? 'Yesterday' : `${Math.floor(n)} days ago`;

/** What they have wrong, as a few words, or nothing. */
export const wrong = l => words.list([l.doer !== 0 && 'who did it', (l.hero === 1 ? l.whom !== l.on : l.hero === 2 || l.on !== null) && 'to whom', l.doing !== null && l.about !== l.doing && 'over what'].filter(Boolean));

/** What you really did, if they have it wrong, and what about it is wrong. */
export const truth = (l, today) => wrong(l) ? `${days(today - l.day)} ${words.deed('you', l.act, l.on === null ? '' : words.name(l.on))}${over(l.doing)}. They are wrong about ${wrong(l)}.` : `That is how it was, ${days(today - l.day).toLowerCase()}.`;

/** How most of them tell it: who did it, to whom, over what, and how it felt. */
export function told(l) {
  const whom = l.hero === 0 ? '' : l.hero === 1 ? words.name(l.whom) : `all of ${words.tribe(l.whom)}`, who = l.doer === 0 ? 'you' : l.doer === 2 ? words.name(l.did) : l.doer === 3 ? words.tribe(l.did) : 'something nobody knows';
  return `They say that ${words.deed(who, l.act, whom)}${over(l.about)}, ${sense(l.feels)}.`;
}

/** Who tells it. */
export const tellers = l => `${l.tell} of ${l.of} tell it, ${words.name(l.best)} most of all. ${l.saw ? `${l.saw} who saw it ${l.saw > 1 ? 'are' : 'is'} still alive` : 'Nobody who saw it is alive'}.`;
