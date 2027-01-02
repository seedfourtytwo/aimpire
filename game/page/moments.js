// Picks the one moment worth your attention, instead of a list to work through. Most of what happens is never shown: people live on without you.
import { picture } from './things.js';
import * as words from './words.js';
import * as winter from './winter.js';
import { outlived } from './legends.js';
import { pleas } from './rites.js';
import * as story from './chain.js';
import { calls } from './calls.js';

const $ = id => document.getElementById(id), SHOWN = 24, PAUSE = 9; // seconds one stays, and seconds of quiet after it
const BIG = 12, APART = 20, KEPT = new Set([5, 9, 12, 14, 18, 19, 20, 21, 24]); // from which worth on news interrupts flying days, seconds of quiet after it then, and the tales that wait longer to be told
const AGAIN = 0.72, FADE = 40; // what is left of the worth of a kind of news each time it was told, and days until half of that is forgotten
const SLOW = 60; // days before the build of a people says more than who happened to be first
const NEEDS = ['thirst', 'hunger', 'cold'];

export class Moments {
  /** `go(moment)` is called when one is taken up. */
  constructor(go) { this.go = go; this.clear(); $('see').onclick = () => { const m = this.now; if (m) { this.end(); go(m); } }; $('skip').onclick = () => { this.quiet = 25; this.end(); }; }
  clear() { this.now = null; this.quiet = 14; this.seen = new Set(); this.kinds = new Map(); this.fast = false; this.told = null; this.later = []; $('moment').hidden = true; }
  end() { this.now = null; $('moment').hidden = true; this.quiet = Math.max(this.quiet, this.fast ? APART : PAUSE); }

  /** Look around once a second. `busy` means the player is with somebody, so nothing new pops up. */
  look(sim, which, folk, busy, flying) {
    this.fast = flying; const now = sim.step(which) / 14400; if (flying && this.now) this.now.left = Math.min(this.now.left, 9);
    if (this.now && (this.now.left -= 1) <= 0 || this.now?.who !== undefined && !folk.places.has(this.now.who)) this.end();
    const all = this.find(sim, which, folk); const urgent = all.some(m => m.worth >= 50 && !this.seen.has(m.key)); if (this.now && !urgent || busy || --this.quiet > 0 && !urgent) return;
    // The same kind of news again is worth less each time.
    const kind = m => m.key.replace(/[\d|.-]+/g, ' ').trim(), worn = k => { const was = this.kinds.get(k); return was ? was.n * 0.5 ** ((now - was.day) / FADE) : 0; }, worth = m => m.worth >= 50 ? m.worth : m.worth * AGAIN ** worn(kind(m));
    const best = all.filter(m => !this.seen.has(m.key) && worth(m) > (flying ? BIG : 1.5)).sort((a, b) => worth(b) - worth(a))[0]; if (!best) return; this.kinds.set(kind(best), { n: worn(kind(best)) + 1, day: now });
    this.seen.add(best.key); if (this.seen.size > 400) this.seen = new Set([...this.seen].slice(-200)); this.show(best);
  }

  find(sim, which, folk) {
    const out = [], tales = sim.tales(which), fresh = this.told === null ? [] : tales.slice(Math.max(0, tales.findLastIndex(t => this.id(t) === this.told) + 1)); if (tales.length) this.told = this.id(tales.at(-1)); else this.told ??= '';
    const today = Math.floor((sim.step(which) - 1) / 14400), now = sim.step(which) / 14400; this.later = (this.later ?? []).concat(fresh).filter(t => t.day >= today - (KEPT.has(t.what) ? 8 : t.what === 1 ? 4 : 1)).slice(-80); const met = new Set(sim.signs(which).filter(s => s.on !== null && s.act < 5).map(s => s.on));
    // What came of what you did is the best news there is.
    if (which === 0) for (const o of this.yours?.() ?? []) if (!o.key.startsWith('killed') && !o.key.startsWith('spot') && !o.quiet && !o.old) { const cut = o.text.indexOf(' ', 4), n = o.text.indexOf('. ') + 1; out.push({ key: o.key, who: folk.places.has(o.who) ? o.who : undefined, work: o.work, tribe: o.tribe, thing: o.work ? sim.work(which, o.work) : null, worth: 8 + Math.min(1.5, o.worth / 10), text: [o.text.slice(0, n || cut), o.text.slice(n || cut)] }); }
    out.push(...winter.news(sim, which), ...calls(sim, which), ...this.stories(sim, which, now), ...this.land?.() ?? []);
    // Two groups that keep apart. It often heals, so it is only a warning.
    if (new Set(folk.all.map(p => p.tribe)).size < 4 && sim.homes(which).length < 8) for (const t of sim.homes(which).keys()) { const r = sim.rift(which, t), first = r?.group.find(id => folk.places.has(id)); if (r && r.deep > 0.45 && first !== undefined) out.push({ key: `rift${t}|${Math.floor(sim.day(which) / 30)}`, who: first, tribe: t, worth: 9, text: [`${cap(words.tribe(t))} are growing apart.`, ` ${words.name(first)}${r.group.length > 1 ? ` and ${r.group.length - 1} others` : ''} keep away from the rest. They may make up, or leave.`] }); }
    for (const t of this.later) {
      const key = this.id(t);
      if (t.what === 2 && folk.places.has(t.who)) {
        const line = sim.line(which, t.work), yours = line.find((w, i) => w.dreamt || i && (w.praised || w.carved || w.given));
        const by = line.length && words.inventor([...line].reverse(), t.with), theirs = by && by.maker !== t.who && by.maker < 4e9 && words.owned(by, t.with);
        const much = o => o.gave[0] + o.gave[1] + o.gave[2], best = line.length && line.every(o => o.doing !== t.with || much(o) <= much(line[0]));
        out.push({ key, who: t.who, work: t.work, thing: line.length ? sim.work(which, t.work) : null, worth: yours ? 6 : 4 + Math.min(2, line.length / 4), text: ((got, by) => yours ? [words.name(t.who), ` gets more ${got} than anybody before by ${by}, thanks to what you ${yours.given ? 'gave them' : yours.dreamt ? 'sent in a dream' : yours.carved ? 'carved' : 'praised'}.`] : theirs ? [words.name(t.who), best ? ` made ${theirs} better. It gives more ${got} than ever.` : ` changed ${theirs}, and gets more ${got} with it than before.`] : [words.name(t.who), ` found a better way to get ${got}: ${by}.`])(line.length && words.gets(line[0].gave) || 'something', words.DOINGS[t.with].like) });
      }
      if (t.what === 1) {
        const same = this.later.filter(o => o.what === 1 && o.tribe === t.tribe && o.with === t.with && !o.god && t.day - o.day < 3), n = same.length;
        if (t.god) out.push({ key, tribe: t.tribe, worth: 3, text: [words.name(t.who), ` of ${words.tribe(t.tribe)} died ${words.cause([t])}, by your hand.`] });
        else if (met.has(t.who)) out.push({ key: `met${t.who}`, tribe: t.tribe, worth: 15, text: [words.name(t.who), ` of ${words.tribe(t.tribe)} died ${words.cause([t])}. ${(s => `You ${words.past(s).replace(words.name(t.who), 'them')} ${(n => n < 1 ? 'today' : n === 1 ? 'yesterday' : `${n} days ago`)(Math.floor(now - s.step / 14400))}`)(sim.signs(which).findLast(s => s.on === t.who && s.act < 5))}.`] });
        else out.push({ key: `lost${t.tribe}|${t.with}|${Math.floor(t.day / 3)}`, tribe: t.tribe, worth: 7 + Math.min(3, n), text: n > 1 ? [`${n} of ${words.tribe(t.tribe)}`, ` died ${words.cause([t])}.`] : [words.name(t.who), ` of ${words.tribe(t.tribe)} died ${words.cause([t])}.`] });
      }
      if (t.what === 5 && !folk.all.some(p => p.tribe === t.tribe)) out.push({ key, gone: t.tribe, tribe: folk.all[0]?.tribe ?? t.tribe, worth: 50, text: [cap(words.tribe(t.tribe)), ` are gone.${(why => why && ` The last of them died ${why}.`)(words.cause(this.later.filter(o => o.what === 1 && o.tribe === t.tribe))) || ''} See what is left of them.`] });
      if (t.what === 6) out.push({ key, who: folk.places.has(t.who) ? t.who : undefined, tribe: t.tribe, worth: 7.5, text: [words.name(t.who), t.with ? ` rubbed wood until it caught fire. ${cap(words.tribe(t.tribe))} have a fire now.` : ` brought fire home to ${words.tribe(t.tribe)}.`] });
      if (t.what === 7) out.push({ key, tribe: t.tribe, worth: 3, text: ['The last fire', ` of ${words.tribe(t.tribe)} went out.`] });
      if (t.what === 8) out.push({ key: `hunt${t.tribe}|${t.with}|${Math.floor(t.day / 6)}`, who: folk.places.has(t.who) ? t.who : undefined, tribe: t.tribe, thing: folk.places.has(t.who) ? sim.made(which, t.who) : null, worth: 5 + t.with, text: [words.name(t.who), ` brought down ${words.BEASTS[t.with]}. All of ${words.tribe(t.tribe)} nearby eat, and its hide and bones stay for them.`] });
      if (t.what === 23) out.push({ key, who: folk.places.has(t.who) ? t.who : undefined, tribe: t.tribe, worth: 16, text: [words.name(t.who), ` of ${words.tribe(t.tribe)} was carried out to sea by the wind. Nobody knows what is out there.`] });
      if (t.what === 24) out.push({ key, who: folk.places.has(t.who) ? t.who : undefined, tribe: t.tribe, worth: t.work ? 45 : 14, text: [words.name(t.who), t.work ? ` came ashore beyond the sea, where nobody has lived. They are the first of ${words.tribe(t.tribe)}.` : ` came ashore beyond the sea and lives with ${words.tribe(t.tribe)} now.`] });
      if (t.what === 9) out.push({ key, tribe: t.tribe, worth: 50, text: [`${cap(words.tribe(t.with))} have split.`, ` ${words.name(t.who)} and ${t.work - 1} others grew apart from the rest and left. They are ${words.tribe(t.tribe)} now, with a home of their own.`] });
      if (t.what === 13) out.push({ key, who: folk.places.has(t.who) ? t.who : undefined, tribe: t.tribe, worth: 9.5, text: [cap(words.tribe(t.tribe)), ` have a custom: ${words.tale(t).replace(/^It became the custom of the \w+ to /, 'they ')}.`] });
      if (t.what === 16) out.push({ key: `iron${t.tribe}|${Math.floor(t.day / 20)}`, who: folk.places.has(t.who) ? t.who : undefined, tribe: t.tribe, worth: 9, text: [words.name(t.who), ` of ${words.tribe(t.tribe)} fetched a piece of the fallen star. ${t.with ? `${t.with} ${t.with > 1 ? 'are' : 'is'} left.` : 'It was the last one.'}`] });
      if (t.what === 11) out.push({ key: (t.with & 15) > 6 ? `iron${t.tribe}|${t.with}|${Math.floor(t.day / 20)}` : key, who: folk.places.has(t.who) ? t.who : undefined, tribe: t.tribe, worth: (t.with & 15) > 6 ? 10 : 6, text: [words.name(t.who), ` of ${words.tribe(t.tribe)} ${words.DEALT[t.with & 15]} ${words.tribe(t.with >> 4)}.`] });
      if (t.what === 15) out.push({ key, tribe: t.tribe, worth: 8, text: [`“${words.spell(t.work)}”.`, ` ${words.tale(t).replace(/“[^”]*”/, 'that')}.`] });
      if (t.what === 19) out.push({ key, tribe: t.tribe, worth: 20, text: [`“${words.spell(t.work)}”.`, ` At least half of ${words.tribe(t.tribe)} hold to one place now, and that is their word for it. ${t.with ? `They have it from ${words.tribe(t.with - 1)}` : `${words.name(t.who)} began it`}. What you do there counts more than anywhere else.`] });
      if (t.what === 21) out.push({ key: `reckon${t.tribe}|${t.with}|${Math.floor(t.day / 10)}`, tribe: t.tribe, worth: 17, text: [cap(words.tribe(t.tribe)), ` ${words.reckons(t.with)}. Nobody told them: they worked it out from what you did.`] });
      if (t.what === 22) out.push({ key: `reckon${t.tribe}|${t.with}|${Math.floor(t.day / 10)}|no`, tribe: t.tribe, worth: 12, text: [cap(words.tribe(t.tribe)), ` ${words.tale(t).replace(/^The \w+ /, '')}.`] });
      if (t.what === 26 && t.with % 8 < 3) out.push({ key, tribe: t.tribe, worth: t.with ? 9 : 20, text: [`${words.tale(t)}.`, ' It is made of two words they know. Compare shows what it means to them.'] });
      if (t.what === 20) out.push({ key, tribe: t.tribe, worth: 18, text: [cap(words.tribe(t.tribe)), ` ${words.tale(t).replace(/^The \w+ /, '')}.`] });
      if (t.what === 17) out.push({ key, who: folk.places.has(t.who) ? t.who : undefined, tribe: t.tribe, worth: 10, text: [words.name(t.who), ` has the ear of ${words.tribe(t.tribe)} now: following them has paid. Whatever you teach this one, the others take to heart as well.`] });
      if (t.what === 12) out.push({ key, tribe: t.tribe, worth: 20, text: [`${cap(words.tribe(t.tribe))} and ${words.tribe(t.with >> 3)}`, ` ${words.MOODS[t.with & 7]}.`] });
      if (t.what === 10) out.push({ key, who: folk.places.has(t.who) ? t.who : undefined, tribe: t.tribe, worth: 9, text: [words.name(t.who), t.with === t.who ? ` ate from food they had put by themselves. Nobody of ${words.tribe(t.tribe)} did that before.` : ` ate from food that ${words.name(t.with)} had put by. Nobody of ${words.tribe(t.tribe)} did that before.`] });
      if (t.what === 4) out.push({ key, tribe: t.tribe, worth: 4, text: [cap(words.tribe(t.tribe)), ` ran out of ${t.with ? 'food' : 'water'} and moved their home.`] });
      if (t.what === 3) out.push({ key, tribe: t.tribe, worth: 2.5, text: [cap(words.tribe(t.tribe)), ` came near ${words.tribe(t.with)} and watched them.`] });
      if (t.what === 0 && folk.places.has(t.who)) out.push({ key, who: t.who, worth: 2, text: [words.name(t.who), ` was born, a child of ${words.name(t.with)}. The mind is blank, and learns by watching.`] });
    }
    for (const t of sim.homes(which).keys()) for (const b of sim.creed(which, t)) if (!b.god && b.cue && b.many * 2 > folk.all.filter(p => p.tribe === t).length && Math.abs(b.how) > 0.15) out.push({ key: `creed${t}|${b.cue}|${b.doing}|${b.how > 0}`, tribe: t, worth: 5.5, text: [cap(words.tribe(t)), ` have come to believe that ${words.belief(b)}. ${words.right(b)}`] });
    // Bodies take after their parents, so who comes through a winter and who has children decides what a people looks like later.
    for (const t of sim.homes(which).keys()) {
      const own = folk.all.filter(p => p.tribe === t), mean = own.reduce((n, p) => n + p.build, 0) / own.length, kind = own.length < 6 || now < SLOW ? '' : mean < 0.9 ? 'small' : mean > 1.1 ? 'big' : '';
      if (kind) out.push({ key: `build${t}|${kind}`, tribe: t, worth: 16, text: [cap(words.tribe(t)), kind === 'small' ? ' are small people by now. A small body needs less food, and children take after their parents.' : ' are big people by now. A big body keeps warm and lasts longer without food, and children take after their parents.'] });
    }
    const voices = sim.voices(which), heard = p => voices.find(v => v.who === p.id);
    for (const p of folk.all) {
      if (p.carried) continue;
      if (p.strength < 0.4) { const n = [0, 1, 2].reduce((a, b) => p.wants[b] > p.wants[a] ? b : a); if (p.wants[n] > 0.9) out.push({ key: `weak${p.id}|${Math.floor(sim.day(which) / 3)}`, who: p.id, worth: heard(p) ? 17 : winter.when(sim, which).winter ? 14 : 8, text: [words.name(p.id), heard(p) ? `, whose word ${heard(p).many} of ${words.tribe(p.tribe)} go by, is dying of ${NEEDS[n]}. You could heal them, or see who they turn to next.` : ` is dying of ${NEEDS[n]}. You could heal them.`] }); }
      const w = sim.why(which, p.id); if (!w || w.step < sim.step(which) - 1500) continue;
      if (w.changed && w.better > 0.12) out.push({ key: `new${w.work}`, work: w.work, who: p.id, thing: sim.made(which, p.id), worth: 3 + Math.min(1.5, w.better), text: [words.name(p.id), ` tried ${words.DOINGS[w.doing].like} in a new way, and it worked better than before.`] });
      else if (w.changed && w.gave.some(g => g < -0.25)) out.push({ key: `bad${w.work}`, work: w.work, who: p.id, thing: sim.made(which, p.id), worth: 2.7, text: [words.name(p.id), ` tried ${words.DOINGS[w.doing].like}. It went badly.`] });
    }
    return out;
  }
  /** What became of your deeds, looked up four times a day. */
  stories(sim, which, now) { const at = `${which}|${Math.floor(now * 4)}`; if (at !== this.storyAt) { this.storyAt = at; const all = sim.homes(which).map((_, t) => t); this.chains = [...story.news(sim, which, all), ...outlived(sim, which, all), ...pleas(sim, which)]; } return this.chains; }
  id(t) { return `${t.day}|${t.what}|${t.who}|${t.with}|${t.tribe}`; }

  show(m) {
    this.now = { ...m, left: SHOWN }; const b = document.createElement('b'); b.textContent = m.text[0]; $('mtext').replaceChildren(b, m.text[1]);
    $('mpic').hidden = !m.thing; if (m.thing) picture($('mpic'), m.thing); $('moment').hidden = false; this.shown?.(m);
  }
}
const cap = s => s[0].toUpperCase() + s.slice(1);
