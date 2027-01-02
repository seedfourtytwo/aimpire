// The life of one person, put together from what the simulator told of it.
import * as words from './words.js';

const BORN = 0, DIED = 1, BETTER = 2, STOPS = new Set([BORN, 6, 9, 13, 17]); // what is worth slowing the days down for
/** What in `tales` is about somebody: what they did, and the children they had. */
export const own = (tales, id) => tales.filter(t => t.who === id || t.what === BORN && t.with === id);

/** { born, parent, kids, died, began, made, rest }: the days they were born and died (null: before the land began, or not yet), who raised them,
 *  their children with whether they live, the first day known, what they came up with, and the rest of what was told. */
export function life(tales, folk, id) {
  const all = own(tales, id), birth = all.find(t => t.what === BORN && t.who === id), end = all.find(t => t.what === DIED);
  return { born: birth?.day ?? null, parent: birth?.with ?? null, died: end ?? null, kids: all.filter(t => t.what === BORN && t.with === id).map(t => ({ id: t.who, day: t.day, lives: folk.some(p => p.id === t.who) })), made: all.filter(t => t.what === BETTER), rest: all.filter(t => t.what > BETTER) };
}

/** Who could be followed next: their living children, or else their children’s, or else whoever had the same parent. */
export function heirs(tales, folk, id) {
  const l = life(tales, folk, id), kin = l.parent === null ? [] : tales.filter(t => t.what === BORN && t.with === l.parent && t.who !== id).map(t => t.who), here = ids => folk.filter(p => ids.includes(p.id)).sort((a, b) => b.age - a.age);
  const kids = here(l.kids.map(k => k.id)), grand = here(tales.filter(t => t.what === BORN && l.kids.some(k => k.id === t.with)).map(t => t.who));
  return kids.length ? { kin: 'child', all: kids.slice(0, 4) } : grand.length ? { kin: 'grandchild', all: grand.slice(0, 4) } : { kin: l.parent === null ? '' : 'sibling', all: here(kin).slice(0, 4) };
}

/** The same in sentences. `inventions(work)` names a thing, or nothing if it was forgotten. */
export function lines(l, id, inventions) {
  const who = words.name(id), out = [], n = l.kids.length, named = l.made.map(t => inventions(t.work, t.with)).filter(Boolean);
  if (l.parent !== null) out.push(`${who} was a child of ${words.name(l.parent)}.`); else if (l.born === null) out.push(`${who} was among the first, and nobody taught them anything.`);
  if (l.made.length) out.push(`${who} found ${l.made.length === 1 ? 'a better way to do something' : `${l.made.length} better ways to do things`}${named.length ? `: ${words.list([...new Set(named)].slice(0, 3))}` : ''}.`);
  const seen = new Set(); for (const t of l.rest) { const text = words.tale(t); if (seen.has(`${t.what}|${t.what === 11 ? t.with : ''}`)) continue; seen.add(`${t.what}|${t.what === 11 ? t.with : ''}`); if (out.length < 9) out.push(`${text[0].toUpperCase()}${text.slice(1)}.`); }
  if (n) { const left = l.kids.filter(k => k.lives).length; out.push(`${who} had ${n === 1 ? 'a child' : `${n} children`}, ${n === 1 ? words.name(l.kids[0].id) : words.list(l.kids.slice(0, 5).map(k => words.name(k.id)))}${n > 5 ? ' and others' : ''}${left === n ? '' : left ? `. ${left} of them ${left > 1 ? 'live' : 'lives'}` : n > 1 ? '. None of them lives any more' : ', who no longer lives'}.`); }
  return out;
}

export const stops = t => STOPS.has(t.what);
