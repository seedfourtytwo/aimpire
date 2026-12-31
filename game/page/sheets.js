// Two pages to read in peace: where a thing came from, and how the two peoples compare.
import { picture } from './folk.js';
import * as words from './words.js';

const $ = id => document.getElementById(id), COLOURS = ['#d2553f', '#4a68c4'];
const el = (tag, props = {}, ...inside) => { const { cls, style, ...rest } = props, e = Object.assign(document.createElement(tag), rest); if (cls) e.className = cls; if (style) Object.assign(e.style, style); e.append(...inside.filter(x => x !== null && x !== undefined && x !== '' && x !== false)); return e; };
const pic = (thing, label = '') => { const c = el('canvas', { cls: 'pic', width: 143, height: 143 }); c.setAttribute('role', 'img'); c.setAttribute('aria-label', label); picture(c, thing); return c; };
const cap = s => s[0].toUpperCase() + s.slice(1);

let back = null, closed = null;
export function open(title, inside, onClose) { back = back ?? document.activeElement; closed = onClose; $('stitle').textContent = title; $('inside').replaceChildren(...inside); $('shade').hidden = false; $('sheet').scrollTop = 0; $('sheet').focus(); }
export function close() { if ($('shade').hidden) return; $('shade').hidden = true; back?.focus?.({ preventScroll: true }); back = null; const f = closed; closed = null; f?.(); }
export const isOpen = () => !$('shade').hidden;
$('shut').onclick = close; $('shade').addEventListener('pointerdown', e => { if (e.target === $('shade')) close(); });
addEventListener('keydown', e => { if (e.key === 'Escape') close(); if (e.key === 'Tab' && isOpen()) { const all = [...$('sheet').querySelectorAll('button')], at = all.indexOf(document.activeElement); if (all.length && (e.shiftKey ? at <= 0 : at === all.length - 1)) { e.preventDefault(); all.at(e.shiftKey ? -1 : 0).focus(); } } });

/** Where a thing came from: the first try at the top, what it is now at the end. */
export function family(sim, which, work, today) {
  const all = sim.line(which, work).reverse(); if (!all.length) return false; const first = all[0], last = all.at(-1);
  // Long lines keep their beginning, their end, and every step you touched.
  const keep = all.filter((w, i) => all.length < 9 || i < 2 || i >= all.length - 4 || w.praised || w.scolded || w.carved), rows = []; let before = -1;
  for (const w of keep) {
    const i = all.indexOf(w); if (i > before + 1) rows.push(el('li', { cls: 'soft' }, `${i - before - 1} more step${i - before > 2 ? 's' : ''}`)); before = i;
    const you = [w.praised && ['You praised it', ''], w.carved && ['You carved it in stone', ''], w.scolded && ['You scolded it', ' bad']].filter(Boolean).map(([t, bad]) => el('span', { cls: `you${bad}` }, t)), ago = today - w.day;
    const other = i && all[i - 1].maker !== w.maker, made = sim.work(which, w.work);
    rows.push(el('li', {}, pic(made, `Made of ${words.madeOf(made)}`), el('div', {}, el('b', {}, `${words.name(w.maker)} ${i === 0 ? 'made the first one' : other ? `changed what ${words.name(all[i - 1].maker)} had made` : 'changed it again'}`), el('p', { cls: 'soft' }, `${cap(words.madeOf(made))}, ${words.DOINGS[w.doing].plain}. ${words.gave(w.gave)}. ${ago < 1 ? 'Today' : ago === 1 ? 'Yesterday' : `${ago} days ago`}.`), ...you)));
  }
  const makers = new Set(all.map(w => w.maker)).size, yours = all.some(w => w.praised || w.carved);
  open(`Where it came from`, [el('p', {}, all.length === 1 ? `Nobody showed ${words.name(first.maker)} this. It started from nothing.` : `${all.length} steps by ${makers === 1 ? 'one person' : `${makers} people`}, from ${words.madeOf(sim.work(which, first.work))} to this. ${yours ? 'You had a hand in it.' : 'You never touched any of these steps.'}`), el('ol', { cls: 'line' }, ...rows)]); return last;
}

/** Side by side: who they are, how they spend their days, and the best thing each has for it. */
export function peoples(sim, which, today, go, carve) {
  const says = sim.homes(which).map((_, t) => Object.fromEntries(sim.words(which, t).filter(w => w.use > 1).map(w => [w.doing, w]))), shared = Object.values(says[0]).filter(w => says[1][w.doing]?.sound === w.sound).length, known = says.map(s => new Set(Object.values(s).map(w => w.sound)).size);
  const word = (t, d) => { const w = says[t][d]; if (!w) return ''; const text = `“${words.spell(w.sound)}”`; if (which) return el('span', { cls: 'word' }, text); const b = el('button', { cls: 'word', onclick: () => { close(); carve(w.sound, t, d); } }, text); b.setAttribute('aria-label', `${text}, the word of ${words.tribe(t)}: carve it somewhere`); return b; };
  const all = sim.homes(which).map((_, t) => sim.tribe(which, t)), named = t => el('h3', {}, el('span', { cls: 'dot', style: { background: COLOURS[t] } }), cap(words.tribe(t).slice(4)));
  const share = all.map(t => { const sum = t.spent.reduce((a, b) => a + b, 0) || 1; return [...t.spent].map(v => v / sum); }), most = Math.max(0.01, ...share.flat());
  const doings = share[0].map((_, d) => d).sort((a, b) => Math.max(share[0][b], share[1][b]) - Math.max(share[0][a], share[1][a])).filter(d => words.DOINGS[d] && share.some(s => s[d] > 0.005));
  const apart = share[0].reduce((s, v, d) => s + Math.abs(v - share[1][d]), 0) / 2, thing = (t, d) => { const b = sim.best(which, t, d); if (!b.thing) return el('td', { cls: 'p' }); const k = el('button', { onclick: () => family(sim, which, b.number, today) }, pic(b.thing)); k.setAttribute('aria-label', `The best thing ${words.tribe(t)} have ${words.DOINGS[d].plain}: see where it came from`); return el('td', { cls: 'p' }, k); };
  const bar = (t, d) => { const you = all[t].yours[d], like = you > 0.12 ? 'you taught them' : you < -0.12 ? 'you put them off it' : ''; return el('td', { cls: 'b' }, el('div', { style: { width: `${share[t][d] / most * 100}%` } }), like && el('small', {}, like), word(t, d)); };
  const facts = t => el('p', {}, all[t]?.people ? `${sim.folk(which).filter(p => p.tribe === t).length} people. ${words.trusts(all[t].trust)}.` : `Nobody is left. ${lost(t)}`);
  const lost = t => { const why = words.cause(sim.tales(which).filter(o => o.what === 1 && o.tribe === t)); return why && `Most died ${why}.`; };
  const spots = t => { const s = sim.spots(which, t), good = s.filter(x => x.feels > 0).length, bad = s.length - good, say = (n, w) => n ? `${w} ${n} place${n > 1 ? 's' : ''}` : ''; return el('p', { cls: 'soft' }, s.length ? `They ${[say(good, 'love'), say(bad, 'shun')].filter(Boolean).join(' and ')} because of you.` : ''); };
  const gone = all.some(t => !t.people), so = gone ? '' : sim.step(which) < 28800 ? 'It is too early to tell them apart.' : apart > 0.3 ? 'They live very different lives by now.' : apart > 0.15 ? 'They are growing apart.' : 'They still live much the same way.';
  open('Two peoples', [el('div', { cls: 'two' }, named(0), named(1), facts(0), facts(1), spots(0), spots(1)), el('p', { style: { marginBottom: '8px' } }, `${so} Below is how they spend their days. Tap a thing to see where it came from.${known[0] + known[1] ? ` They made up the words themselves${known[0] && known[1] ? `: ${shared ? `${shared} mean${shared > 1 ? '' : 's'} the same to both` : 'none is the same for both'}` : ''}. Tap a word to carve it.` : ''}`),
    el('table', {}, el('tbody', {}, ...doings.map((d, i) => el('tr', { hidden: i > 4 }, thing(0, d), bar(0, d), el('th', { scope: 'row' }, cap(words.DOINGS[d].short)), bar(1, d), thing(1, d))))), doings.length > 5 && el('button', { cls: 'edge', style: { width: '100%', marginTop: '8px' }, onclick: e => { for (const r of $('inside').querySelectorAll('tr')) r.hidden = false; e.target.remove(); } }, `Show ${doings.length - 5} more`), el('div', { cls: 'two', style: { marginTop: '14px', marginBottom: 0 } }, ...[0, 1].map(t => el('button', { cls: 'edge', disabled: !all[t].people, onclick: () => { close(); go(t); } }, `Go to ${words.tribe(t)}`)))]);
}

/** What happened, newest first, a few lines a day. What came from you is marked. */
export function story(sim, which, today, go) {
  const days = new Map(), at = (day, key, make) => { const d = days.get(day) ?? days.set(day, new Map()).get(day); d.set(key, make(d.get(key))); };
  for (const t of sim.tales(which)) {
    const them = words.tribe(t.tribe), many = (o, one, more) => ({ n: (o?.n ?? 0) + 1, tribe: t.tribe, one, more, you: t.god });
    if (t.what === 0) at(t.day, `born${t.tribe}`, o => many(o, `${words.name(t.who)} was born to ${them}`, n => `${n} children were born to ${them}`));
    else if (t.what === 1) at(t.day, `died${t.tribe}|${t.with}|${t.god}`, o => many(o, words.tale(t), n => `${n} of ${them} died ${words.cause([t])}${t.god ? ', by your hand' : ''}`));
    else if (t.what === 2) { const line = sim.line(which, t.work), yours = line.slice(1).some(w => w.praised || w.carved); at(t.day, `better${t.tribe}|${t.with}`, () => ({ n: 1, tribe: t.tribe, you: yours, work: line.length ? t.work : null, one: `${words.name(t.who)} found a better way of ${words.DOINGS[t.with].like}${yours ? ', from what you taught' : ''}` })); }
    else at(t.day, `${t.what}|${t.tribe}`, o => many(o, words.tale(t), () => words.tale(t)));
  }
  const rows = [...days].sort((a, b) => b[0] - a[0]).flatMap(([day, all]) => [el('h3', {}, day >= today ? 'Today' : day === today - 1 ? 'Yesterday' : `${today - day} days ago`), el('ul', {}, ...[...all.values()].map(o => { const text = o.n > 1 ? o.more(o.n) : o.one, inside = [el('span', { cls: 'dot', style: { background: COLOURS[o.tribe] } }), cap(text), o.you ? el('span', { cls: 'you' }, 'You') : '']; return el('li', {}, o.work ? el('button', { onclick: () => family(sim, which, o.work, today) }, ...inside) : el('p', {}, ...inside)); }))]);
  open('The story so far', rows.length ? [el('p', { cls: 'soft' }, 'Tap an invention to see where it came from.'), el('div', { id: 'story' }, ...rows)] : [el('p', {}, 'Nothing worth telling has happened yet.')]);
}

/** The few things that are not play. */
export function menu(items) { open('Menu', [el('div', { id: 'menu' }, ...items.filter(Boolean).map(([name, about, work, stay]) => { const b = el('button', { cls: 'edge', onclick: () => { if (!stay) close(); work(b); } }, name, el('small', {}, about)); return b; }))]); }
