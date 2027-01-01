// Two pages to read in peace: where a thing came from, and how the two peoples compare.
import { science } from './mind.js';
import { picture } from './things.js';
import * as words from './words.js';
import * as winter from './winter.js';
import { DOING, POWERS, SPOT } from './icons.js';

const $ = id => document.getElementById(id), { COLOURS } = words;
const el = (tag, props = {}, ...inside) => { const { cls, style, ...rest } = props, e = Object.assign(document.createElement(tag), rest); if (cls) e.className = cls; if (style) Object.assign(e.style, style); e.append(...inside.filter(x => x !== null && x !== undefined && x !== '' && x !== false)); return e; };
const pic = (thing, label = '') => { const c = el('canvas', { cls: 'pic', width: 143, height: 143 }); c.setAttribute('role', 'img'); c.setAttribute('aria-label', label); picture(c, thing); return c; };
const cap = s => s[0].toUpperCase() + s.slice(1);

let back = null, closed = null;
export function open(title, inside, onClose) { inside = inside.filter(Boolean); back = back ?? document.activeElement; closed = onClose; $('stitle').textContent = title; $('inside').replaceChildren(...inside); $('shade').hidden = false; $('sheet').scrollTop = 0; $('sheet').focus(); }
export function close() { if ($('shade').hidden) return; $('shade').hidden = true; back?.focus?.({ preventScroll: true }); back = null; const f = closed; closed = null; f?.(); }
export const isOpen = () => !$('shade').hidden;
$('shut').onclick = close; $('shade').addEventListener('pointerdown', e => { if (e.target === $('shade')) close(); });
addEventListener('keydown', e => { if (e.key === 'Escape') close(); if (e.key === 'Tab' && isOpen()) { const all = [...$('sheet').querySelectorAll('button:not(:disabled), [tabindex="0"]')], at = all.indexOf(document.activeElement); if (all.length && (e.shiftKey ? at <= 0 : at === all.length - 1)) { e.preventDefault(); all.at(e.shiftKey ? -1 : 0).focus(); } } });

/** Where a thing came from: the first try at the top, what it is now at the end. */
export function family(sim, which, work, today) {
  const all = sim.line(which, work).reverse(); if (!all.length) return false; const first = all[0], last = all.at(-1);
  // Long lines keep their beginning, their end, and every step you touched.
  const keep = all.filter((w, i) => all.length < 9 || i < 2 || i >= all.length - 4 || w.praised || w.scolded || w.carved || w.given || w.dreamt || w.tool && all.findIndex(o => o.tool === w.tool) === i), rows = []; let before = -1;
  for (const w of keep) {
    const i = all.indexOf(w); if (i > before + 1) rows.push(el('li', { cls: 'soft' }, `${i - before - 1} more step${i - before > 2 ? 's' : ''}`)); before = i;
    const you = [w.given && ['You shaped it', ''], w.dreamt && ['You sent it in a dream', ''], w.praised && ['You praised it', ''], w.carved && ['You carved it in stone', ''], w.scolded && ['You scolded it', ' bad']].filter(Boolean).map(([t, bad]) => el('span', { cls: `you${bad}` }, t)), ago = today - w.day;
    const other = i && all[i - 1].maker !== w.maker, made = sim.work(which, w.work), tool = w.tool > 0 && sim.work(which, w.tool);
    rows.push(el('li', {}, pic(made, `Made of ${words.madeOf(made)}`), el('div', {}, el('b', {}, `${cap(words.name(w.maker))} ${i === 0 ? 'made the first one' : other ? `changed what ${words.name(all[i - 1].maker)} had made` : 'changed it again'}`), el('p', { cls: 'soft' }, `Made of ${words.madeOf(made)}, ${words.DOINGS[w.doing].plain}. ${words.gave(w.gave, w.doing)}. ${ago < 1 ? 'Today' : ago === 1 ? 'Yesterday' : `${ago} days ago`}.`), tool && el('div', { cls: 'tool' }, pic(tool, `A thing of ${words.madeOf(tool)}`), el('small', {}, `Shaped with this, a thing of ${words.madeOf(tool)}`)), ...you)));
  }
  const makers = new Set(all.map(w => w.maker)).size, yours = all.some(w => w.praised || w.carved || w.given);
  open(`Where it came from`, [el('p', {}, all.length === 1 ? first.given ? 'You shaped this yourself. They had nothing to do with it.' : first.dreamt ? `${cap(words.name(first.maker))} saw this in the dream you sent.` : `Nobody showed ${words.name(first.maker)} this. It started from nothing.` : `${all.length} steps by ${makers === 1 ? 'one person' : `${makers} people`}, from ${words.madeOf(sim.work(which, first.work))} to this. ${yours ? 'You had a hand in it.' : 'You never touched any of these steps.'}`), el('ol', { cls: 'line' }, ...rows)]); return last;
}

/** Side by side: who they are, how they spend their days, and the best thing each has for it. */
export function peoples(sim, which, today, go, carve, pair) {
  // At most two fit side by side. With more, the two largest come first, and a tap brings in another.
  const many = sim.homes(which).map((_, t) => sim.folk(which).filter(p => p.tribe === t).length), T = pair ?? [...many.keys()].sort((a, b) => many[b] - many[a] || a - b).slice(0, 2).sort(), living = [...many.keys()].filter(t => many[t] || T.includes(t));
  const picks = living.length > 2 && el('div', { cls: 'picks' }, ...living.filter(t => !T.includes(t)).map(t => { const b = el('button', { cls: 'edge', onclick: () => peoples(sim, which, today, go, carve, [T[1], t].sort()) }, el('span', { cls: 'dot', style: { background: COLOURS[t] } }), `Show ${words.tribe(t)}`); return b; }));
  const says = T.map(t => Object.fromEntries(sim.words(which, t).filter(w => w.use > 1).map(w => [w.doing, w]))), shared = Object.values(says[0]).filter(w => says[1][w.doing]?.sound === w.sound).length, known = says.map(s => new Set(Object.values(s).map(w => w.sound)).size);
  const word = (t, d) => { const w = says[t][d]; if (!w) return ''; const text = `“${words.spell(w.sound)}”`; if (which) return el('span', { cls: 'word' }, text); const b = el('button', { cls: 'word', onclick: () => { close(); carve(w.sound, T[t], d); } }, text); b.setAttribute('aria-label', `${text}, the word of ${words.tribe(T[t])}: carve it somewhere`); return b; };
  const all = T.map(t => sim.tribe(which, t)), named = t => el('h3', {}, el('span', { cls: 'dot', style: { background: COLOURS[T[t]] } }), cap(words.tribe(T[t]).slice(4)));
  const share = all.map(t => { const sum = t.spent.reduce((a, b) => a + b, 0) || 1; return [...t.spent].map(v => v / sum); }), most = Math.max(0.01, ...share.flat());
  const doings = share[0].map((_, d) => d).sort((a, b) => Math.max(share[0][b], share[1][b]) - Math.max(share[0][a], share[1][a])).filter(d => words.DOINGS[d] && share.some(s => s[d] > 0.005));
  const apart = share[0].reduce((s, v, d) => s + Math.abs(v - share[1][d]), 0) / 2, thing = (t, d) => { const b = sim.best(which, T[t], d); if (!b.thing) return el('td', { cls: 'p' }); const k = el('button', { onclick: () => family(sim, which, b.number, today) }, pic(b.thing)); k.setAttribute('aria-label', `The best thing ${words.tribe(T[t])} have ${words.DOINGS[d].plain}: see where it came from`); return el('td', { cls: 'p' }, k); };
  const bar = (t, d) => { const you = all[t].yours[d], like = you > 0.12 ? 'you taught them' : you < -0.12 ? 'you put them off it' : ''; return el('td', { cls: 'b' }, el('div', { style: { width: `${share[t][d] / most * 100}%`, background: COLOURS[T[t]] } }), like && el('small', {}, like), word(t, d)); };
  const creeds = [0, 1].map(t => sim.creed(which, T[t]).filter(b => Math.abs(b.how) > 0.12 && (b.god || b.cue)).sort((a, b) => b.god - a.god || b.many - a.many).slice(0, 3));
  const head = d => { const h = el('th', { scope: 'row' }), i = el('span', { cls: 'ico' }); i.innerHTML = DOING[d]; h.append(i, cap(words.DOINGS[d].short)); return h; };
  const w = winter.when(sim, which), facts = t => el('p', {}, all[t]?.people ? `${many[T[t]]} people. ${words.trusts(all[t].trust)}. ${w.winter || w.to < 60 ? `${winter.outlook(sim, which, T[t])} ${winter.clad(sim, which, [T[t]]).text}` : ''}` : `Nobody is left. ${lost(t)}`);
  const lost = t => { const own = sim.tales(which).filter(o => o.what === 1 && o.tribe === T[t]), end = own.at(-1)?.day ?? 0, why = words.cause(own.filter(o => o.day > end - 30)); return why && `Most of the last died ${why}.`; };
  const spots = t => { const s = sim.spots(which, T[t]), good = s.filter(x => x.feels > 0).length, bad = s.length - good, say = (n, w) => n ? `${w} ${n} place${n > 1 ? 's' : ''}` : ''; return el('p', { cls: 'soft' }, s.length ? `They ${[say(good, 'love').replace(/$/, good ? good > 1 ? ' (gold rings)' : ' (gold ring)' : ''), say(bad, 'shun').replace(/$/, bad ? bad > 1 ? ' (dark rings)' : ' (dark ring)' : '')].filter(Boolean).join(' and ')} because of you.` : ''); };
  const gone = all.some(t => !t.people), so = gone ? '' : sim.step(which) < 28800 ? 'It is too early to tell them apart.' : apart > 0.3 ? 'They live very different lives by now.' : apart > 0.15 ? 'They live more and more differently.' : 'They still live much the same way.';
  open(living.length > 2 ? `${['Three', 'Four'][living.length - 3]} peoples` : 'Two peoples', [picks, el('div', { cls: 'two' }, named(0), named(1), facts(0), facts(1), spots(0), spots(1)), el('p', { style: { marginBottom: '10px' } }, so), creeds.some(c => c.length) && el('div', { cls: 'two creed' }, ...creeds.map((c, t) => el('div', {}, el('b', {}, c.length ? 'They believe' : ''), ...c.map(b => el('p', {}, `${cap(words.belief(b))}. `, el('span', { cls: 'soft' }, b.god ? '' : words.right(b))))))), el('p', { cls: 'soft', style: { marginBottom: '8px' } }, `How they spend their days. Tap a thing to see where it came from.${known[0] + known[1] ? ` They made up the words themselves${known[0] && known[1] ? `: ${shared ? `${shared} mean${shared > 1 ? '' : 's'} the same to both` : 'none is the same for both'}` : ''}. One word can mean several things. Tap a word to carve it.` : ''}`),
    el('table', {}, el('tbody', {}, ...doings.map((d, i) => el('tr', { hidden: i > 4 }, thing(0, d), bar(0, d), head(d), bar(1, d), thing(1, d))))), doings.length > 5 && el('button', { cls: 'edge', style: { width: '100%', marginTop: '8px' }, onclick: e => { for (const r of $('inside').querySelectorAll('tr')) r.hidden = false; e.target.remove(); } }, `Show ${doings.length - 5} more`), !gone && el('div', {}, el('h3', { style: { marginTop: '18px' } }, 'What each has worked out'), el('p', { cls: 'soft' }, 'Nobody told them. The land says whether it is so.'), science(sim, which, T, doings)), el('div', { cls: 'two', style: { marginTop: '14px', marginBottom: 0 } }, ...[0, 1].map(t => el('button', { cls: 'edge', disabled: !all[t].people, onclick: () => { close(); go(T[t]); } }, `Go to ${words.tribe(T[t])}`)))]);
}

/** First what came of what you did, then what happened, newest first. Better ways of one people on one day share a line. */
export function story(sim, which, today, yours, go) {
  const lit = new Set(), moved = new Map(), days = new Map(), at = (day, key, make) => { const d = days.get(day) ?? days.set(day, new Map()).get(day); d.set(key, make(d.get(key))); };
  for (const t of sim.tales(which)) {
    const them = words.tribe(t.tribe), They = cap(them), n = o => (o?.n ?? 0) + 1;
    if (t.what === 0) at(t.day, `born${t.tribe}`, o => ({ n: n(o), rank: 1, text: o ? `${They} had ${n(o)} children.` : `${words.name(t.with)} of ${them} had a child, ${words.name(t.who)}.` }));
    else if (t.what === 1) at(t.day, `died${t.tribe}|${t.with}|${t.god}`, o => ({ n: n(o), rank: 5, you: t.god, text: o ? `${n(o)} of ${them} died ${words.cause([t])}${t.god ? ', by your hand' : ''}.` : `${words.name(t.who)} of ${them} died ${words.cause([t])}${t.god ? ', by your hand' : ''}.` }));
    else if (t.what === 2) at(t.day, `better${t.tribe}`, o => { const ways = new Set([...o?.ways ?? [], words.DOINGS[t.with].like]); return { ways, rank: 0, text: `${They} got better at ${words.list([...ways])}.` }; });
    else if (t.what === 3) at(t.day, 'met', () => ({ rank: 2, text: `${They} and ${words.tribe(t.with)} came near each other.` }));
    else if (t.what === 4 && t.day - (moved.get(t.tribe) ?? -99) < 15) continue; // a people looking for food moves every few days
    else if (t.what === 9) at(t.day, `left${t.tribe}`, () => ({ rank: 6, text: `${words.tale(t)}.` }));
    else if (t.what === 7 || t.what === 6 && lit.has(t.tribe)) continue; // fires come and go all day, only the first is a story
    else at(t.day, `${t.what}|${t.tribe}`, () => ({ rank: t.what === 4 ? (moved.set(t.tribe, t.day), 3) : (t.what === 6 && lit.add(t.tribe), 5), text: `${words.tale(t)}.` }));
  }
  const when = day => day >= today ? 'Today' : day === today - 1 ? 'Yesterday' : `${today - day} days ago`;
  const rows = [...days].sort((a, b) => b[0] - a[0]).map(([day, all]) => el('li', {}, el('span', { cls: 'when' }, when(day)), el('div', {}, ...[...all.values()].sort((a, b) => b.rank - a.rank).map(o => el('p', { cls: o.rank > 4 ? 'big' : o.rank < 2 ? 'soft' : '' }, o.text, o.you ? el('span', { cls: 'you bad' }, 'You') : '')))));
  const mine = yours.slice(0, 6).map(o => el('li', {}, el('button', { onclick: () => { if (o.work) return family(sim, which, o.work, today); close(); go(o); } }, badge(o), el('span', {}, o.text))));
  const w = winter.when(sim, which), ahead = !sim.folk(which).length ? 'Nobody is left.' : w.winter ? `Winter, ${w.left} more day${w.left > 1 ? 's' : ''}.` : `Winter comes ${winter.days(w.to)}.`, past = winter.account(sim, which);
  open('The story so far', [el('p', { id: 'ahead' }, el('b', {}, `${ahead} `), w.winter || w.to < 60 ? winter.outlooks(sim, which) : w.lived > 90 ? '' : 'Nobody here has seen one yet.'), past.length && el('h3', {}, 'What winter did'), ...past.map(o => el('p', { cls: 'toll' }, el('span', { cls: 'dot', style: { background: COLOURS[o.tribe] } }), `${o.text} ${o.fed ?? ''}`)), el('h3', {}, 'Because of you'), mine.length ? el('ul', { id: 'because-you' }, ...mine) : el('p', { cls: 'soft' }, sim.deeds(which) ? 'Nothing has come of it yet. Look again in a few days.' : 'Nothing yet. Praise, carve or use your powers, and come back in a few days to see what became of it.'), el('h3', { style: { marginTop: '18px' } }, 'What happened'), rows.length ? el('ul', { id: 'story' }, ...rows) : el('p', { cls: 'soft' }, 'Nothing worth telling yet.')]);
}
const badge = o => { const e = el('span', { cls: `badge ${o.good ? '' : 'bad'}` }); e.innerHTML = o.act === 5 ? POWERS.hand : o.act === 3 ? POWERS.heal : o.spot ? SPOT : DOING[o.doing] ?? POWERS.hand; return e; };

/** The few things that are not play. */
export function menu(items) { open('Menu', [el('div', { id: 'menu' }, ...items.filter(Boolean).map(([name, about, work, stay]) => { const b = el('button', { cls: 'edge', onclick: () => { if (!stay) close(); work(b); } }, name, el('small', {}, about)); return b; }))]); }
