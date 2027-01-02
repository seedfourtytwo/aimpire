// Two pages to read in peace: where a thing came from, and how the two peoples compare.
import { meaning } from './omen.js';
import { science } from './mind.js';
import { picture } from './things.js';
import { held, line, tally } from './rites.js';
import * as words from './words.js';
import * as winter from './winter.js';
import { DOING, POWERS, SPOT } from './icons.js';
import { chain } from './chain.js';
import { beyond } from './shore.js';
import { place, says as home } from './places.js';
import { holds } from './cairns.js';
import { guesses, reads } from './guess.js';

const $ = id => document.getElementById(id), { COLOURS } = words;
export const el = (tag, props = {}, ...inside) => { const { cls, style, ...rest } = props, e = Object.assign(document.createElement(tag), rest); if (cls) e.className = cls; if (style) Object.assign(e.style, style); e.append(...inside.filter(x => x !== null && x !== undefined && x !== '' && x !== false)); return e; };
export const pic = (thing, label = '') => { const c = el('canvas', { cls: 'pic', width: 143, height: 143 }); c.setAttribute('role', 'img'); c.setAttribute('aria-label', label); picture(c, thing); return c; };
const cap = s => s[0].toUpperCase() + s.slice(1);
/** A part of a page that opens at a tap. `inside` is made only then, because some of it takes the simulator a while. What is open stays open when the page is drawn again. */
const unfolded = new Set();
const fold = (title, hint, inside) => { const e = el('details', { cls: 'fold' }, el('summary', {}, title, el('small', {}, hint))), fill = () => { if (e.childElementCount === 1) e.append(...[inside()].flat()); }; if (unfolded.has(title)) { e.open = true; fill(); } e.addEventListener('toggle', () => { unfolded[e.open ? 'add' : 'delete'](title); if (e.open) fill(); }); return e; };

let back = null, closed = null, since = 0; // when it opened: a tap beside it just then was meant for the land
export function open(title, inside, onClose) { inside = inside.filter(Boolean); back = back ?? document.activeElement; closed = onClose; if ($('shade').hidden) since = performance.now(); $('stitle').textContent = title; $('inside').replaceChildren(...inside); $('shade').hidden = false; $('sheet').scrollTop = 0; $('sheet').focus(); }
export function close() { if ($('shade').hidden) return; $('shade').hidden = true; back?.focus?.({ preventScroll: true }); back = null; const f = closed; closed = null; f?.(); }
export const isOpen = () => !$('shade').hidden;
$('shut').onclick = close; $('shade').addEventListener('pointerdown', e => { if (e.target === $('shade') && performance.now() - since > 1200) close(); });
addEventListener('keydown', e => { if (e.key === 'Escape') close(); if (e.key === 'Tab' && isOpen()) { const all = [...$('sheet').querySelectorAll('button:not(:disabled), summary, [tabindex="0"]')].filter(e => e.offsetParent), at = all.indexOf(document.activeElement); if (all.length && (e.shiftKey ? at <= 0 : at === all.length - 1)) { e.preventDefault(); all.at(e.shiftKey ? -1 : 0).focus(); } } });

/** Where a thing came from: the first try at the top, what it is now at the end. */
export function family(sim, which, work, today, as, back) {
  const all = sim.line(which, work).reverse(); if (!all.length) return false; const first = all[0], last = all.at(-1);
  // Long lines keep their beginning, their end, and every step you touched.
  const keep = all.filter((w, i) => all.length < 9 || i < 2 || i >= all.length - 4 || w.praised || w.scolded || w.carved || w.found || w.given || w.dreamt || w.tool && all.findIndex(o => o.tool === w.tool) === i), rows = []; let before = -1;
  const by = n => { const l = sim.line(which, n).reverse(); return l.length ? words.owned(words.inventor(l, l.at(-1).doing), l.at(-1).doing, undefined) : ''; }; // whose tool
  for (const w of keep) {
    const i = all.indexOf(w); if (i > before + 1) rows.push(el('li', { cls: 'soft' }, `${i - before - 1} more step${i - before > 2 ? 's' : ''}`)); before = i;
    const you = [w.given && ['You shaped it', ''], w.dreamt && ['You sent it in a dream', ''], w.praised && ['You praised it', ''], w.carved && ['You carved it in stone', ''], w.scolded && ['You scolded it', ' bad']].filter(Boolean).map(([t, bad]) => el('span', { cls: `you${bad}` }, t)), ago = today - w.day;
    const other = i && all[i - 1].maker !== w.maker, made = sim.work(which, w.work), tool = w.tool > 0 && sim.work(which, w.tool);
    rows.push(el('li', {}, pic(made, `Made of ${words.madeOf(made)}`), el('div', {}, el('b', {}, w.found ? w.maker === words.LOST ? 'It was left behind, and nobody has made anything of it' : `${cap(words.name(w.maker))} found it lying there and worked out a use` : `${cap(words.name(w.maker))} ${i === 0 ? 'made the first one' : other ? `changed what ${words.name(all[i - 1].maker)} had made` : 'changed it again'}`), el('p', { cls: 'soft' }, `Made of ${words.madeOf(made)}, ${words.DOINGS[w.doing].plain}. ${words.gave(w.gave, w.doing)}. ${ago < 1 ? 'Today' : ago === 1 ? 'Yesterday' : `${ago} days ago`}.`), tool && el('div', { cls: 'tool' }, pic(tool, `A thing of ${words.madeOf(tool)}`), el('small', {}, `Shaped with ${by(w.tool) || 'this'}, of ${words.madeOf(tool)}`)), ...you)));
  }
  const makers = new Set(all.filter(w => w.maker !== words.LOST).map(w => w.maker)).size, yours = all.some(w => w.praised || w.carved || w.given || w.dreamt);
  open(cap(words.owned(words.inventor(all, as ?? last.doing), as ?? last.doing)), [el('p', {}, all.length === 1 ? first.given ? 'You shaped this yourself. They had nothing to do with it.' : first.dreamt ? `${cap(words.name(first.maker))} saw this in the dream you sent.` : `Nobody showed ${words.name(first.maker)} this. It started from nothing.` : `${all.length} steps by ${makers === 1 ? 'one person' : `${makers} people`}, from ${words.madeOf(sim.work(which, first.work))} to this. ${yours ? 'You had a hand in it.' : 'You never touched any of these steps.'}`), el('ol', { cls: 'line' }, ...rows), back && el('button', { cls: 'edge', style: { width: '100%', marginTop: '10px' }, onclick: back }, 'Back')]); return last;
}

/** Side by side: who they are, how they spend their days, and the best thing each has for it. */
export function peoples(sim, which, today, go, carve, tree, pair, unlearn, hungry) {
  // At most two fit side by side. With more, the two largest come first, and a tap brings in another.
  const many = sim.homes(which).map((_, t) => sim.folk(which).filter(p => p.tribe === t).length), T = pair ?? [...many.keys()].sort((a, b) => many[b] - many[a] || a - b).slice(0, 2).sort(), living = [...many.keys()].filter(t => many[t] || T.includes(t));
  const picks = living.length > 2 && el('div', { cls: 'picks' }, ...living.filter(t => !T.includes(t)).map(t => { const b = el('button', { cls: 'edge', onclick: () => peoples(sim, which, today, go, carve, tree, [T[1], t].sort(), unlearn, hungry) }, el('span', { cls: 'dot', style: { background: COLOURS[t] } }), `Show ${words.tribe(t)}`); return b; }));
  const says = T.map(t => Object.fromEntries(sim.words(which, t).filter(w => w.use > 1).map(w => [w.doing, w]))), shared = Object.values(says[0]).filter(w => says[1][w.doing]?.sound === w.sound).length, known = says.map(s => new Set(Object.values(s).map(w => w.sound)).size);
  const word = (t, d) => { const w = says[t][d]; if (!w) return ''; const text = `“${words.spell(w.sound)}”`; if (which) return el('span', { cls: 'word' }, text); const b = el('button', { cls: 'word', onclick: () => { close(); carve(w.sound, T[t], d); } }, text); b.setAttribute('aria-label', `${text}, the word of ${words.tribe(T[t])}: carve it somewhere`); return b; };
  const all = T.map(t => sim.tribe(which, t)), named = t => el('h3', {}, el('span', { cls: 'dot', style: { background: COLOURS[T[t]] } }), cap(words.tribe(T[t]).slice(4)));
  const share = all.map(t => { const sum = t.spent.reduce((a, b) => a + b, 0) || 1; return [...t.spent].map(v => v / sum); }), most = Math.max(0.01, ...share.flat());
  const doings = share[0].map((_, d) => d).sort((a, b) => Math.max(share[0][b], share[1][b]) - Math.max(share[0][a], share[1][a])).filter(d => words.DOINGS[d] && share.some(s => s[d] > 0.005));
  const apart = share[0].reduce((s, v, d) => s + Math.abs(v - share[1][d]), 0) / 2, thing = (t, d) => { const b = sim.best(which, T[t], d); if (!b.thing) return el('td', { cls: 'p' }); const k = el('button', { onclick: () => family(sim, which, b.number, today, d) }, pic(b.thing)); k.setAttribute('aria-label', `The best thing ${words.tribe(T[t])} have ${words.DOINGS[d].plain}: see where it came from`); return el('td', { cls: 'p' }, k); };
  const bar = (t, d) => { const you = all[t].yours[d], like = you > 0.12 ? 'you taught them' : you < -0.12 ? 'you put them off it' : ''; return el('td', { cls: 'b' }, el('div', { style: { width: `${share[t][d] / most * 100}%`, background: COLOURS[T[t]] } }), like && el('small', {}, like), like && forgets(t, d), word(t, d)); };
  // What you taught can be taken back. Where you read from afar, as in a replay, it can not.
  const forgets = (t, d) => { if (which || !unlearn || !all[t].people) return ''; const b = el('button', { cls: 'word', onclick: () => { unlearn(T[t], d); const y = $('sheet').scrollTop; peoples(sim, which, today, go, carve, tree, pair, unlearn, hungry); $('sheet').scrollTop = y; } }, 'Let them forget'); b.setAttribute('aria-label', `Let ${words.tribe(T[t])} forget what you think of ${words.DOINGS[d].like}`); return b; };
  const rites = [0, 1].map(t => held(sim.customs(which, T[t])).filter(c => c.holds > 1).slice(0, 3));
  const creeds = [0, 1].map(t => sim.creed(which, T[t]).filter(b => Math.abs(b.how) > 0.12 && (b.god || b.cue)).sort((a, b) => b.god - a.god || b.many - a.many).slice(0, 3));
  const seen = [0, 1].map(t => sim.watched(which, T[t]));
  const marks = T.map(t => chain(sim, which, t));
  const own = [0, 1].map(t => sim.creeds(which).find(c => c.tribe === T[t])), same = own[0] && own[1] && own[0].name === own[1].name && Math.hypot(own[0].x - own[1].x, own[0].z - own[1].z) < 4;
  const head = d => { const h = el('th', { scope: 'row' }), i = el('span', { cls: 'ico' }); i.innerHTML = DOING[d]; h.append(i, cap(words.DOINGS[d].short)); return h; };
  const w = winter.when(sim, which), facts = t => el('p', {}, all[t]?.people ? `${many[T[t]]} people${beyond(sim.homes(which)[T[t]]) ? ', across the water' : ''}. ${words.trusts(all[t].trust)}. ${(v => v ? `They go by what ${words.name(v.who)} says. ` : '')(sim.voices(which).find(v => v.tribe === T[t]))}${w.winter || w.to < 60 ? `${winter.outlook(sim, which, T[t])} ${winter.clad(sim, which, [T[t]]).text}` : ''} ${home(place(sim.standing(which), sim.homes(which)[T[t]]), many[T[t]])}` : `Nobody is left. ${lost(t)}`);
  const lost = t => { const own = sim.tales(which).filter(o => o.what === 1 && o.tribe === T[t]), end = own.at(-1)?.day ?? 0, late = own.filter(o => o.day > end - 30), why = words.causes(late) && words.cause(late); return why && `Most of the last died ${why}.`; };
  const spots = t => { const s = sim.spots(which, T[t]), good = s.filter(x => x.feels > 0).length, bad = s.length - good, say = (n, w) => n ? `${w} ${n} place${n > 1 ? 's' : ''}` : ''; return el('p', { cls: 'soft' }, s.length ? `They ${[say(good, 'love').replace(/$/, good ? good > 1 ? ' (gold rings)' : ' (gold ring)' : ''), say(bad, 'shun').replace(/$/, bad ? bad > 1 ? ' (dark rings)' : ' (dark ring)' : '')].filter(Boolean).join(' and ')} because of you.` : ''); };
  const gone = all.some(t => !t.people), so = gone ? '' : sim.step(which) < 28800 ? 'It is too early to tell them apart.' : apart > 0.3 ? 'They live very different lives by now.' : apart > 0.15 ? 'They live more and more differently.' : 'They still live much the same way.';
  open(living.length > 2 ? `${['Three', 'Four', 'Five', 'Six'][living.length - 3] ?? 'Many'} peoples` : 'Two peoples', [picks, el('div', { cls: 'two' }, named(0), named(1), facts(0), facts(1), ...[0, 1].map(t => el('button', { cls: 'edge', onclick: () => tree(T[t]) }, 'Tree of ideas')), ...[0, 1].map(t => hungry ? el('button', { cls: 'edge', disabled: !all[t].people, onclick: () => hungry(T[t], () => peoples(sim, which, today, go, carve, tree, pair, unlearn, hungry)) }, 'How they are fed') : ''), spots(0), spots(1)), el('p', { style: { marginBottom: '10px' } }, so, gone ? '' : ` ${words.between(sim.between(which, T[0], T[1]), sim.between(which, T[1], T[0]), T)}`), el('p', { cls: 'soft', style: { marginBottom: '8px' } }, `How they spend their days. Tap a thing to see where it came from.${known[0] + known[1] ? ` They made up the words themselves${known[0] && known[1] ? `: ${shared ? `${shared} mean${shared > 1 ? '' : 's'} the same to both` : 'none is the same for both'}` : ''}. One word can mean several things. Tap a word to carve it.` : ''}`),
    el('table', {}, el('tbody', {}, ...doings.map((d, i) => el('tr', { hidden: i > 4 }, thing(0, d), bar(0, d), head(d), bar(1, d), thing(1, d))))), doings.length > 5 && el('button', { cls: 'edge', style: { width: '100%', marginTop: '8px' }, onclick: e => { for (const r of $('inside').querySelectorAll('tr')) r.hidden = false; e.target.remove(); } }, `Show ${doings.length - 5} more`), marks.some(Boolean) && fold('What you did to them', 'And what came of it', () => el('div', { cls: 'two creed' }, ...marks.map(m => el('div', {}, ...m ? m.links.map(l => el('p', {}, l)) : [el('p', { cls: 'soft' }, 'No deed of yours counts for them now.')])))), creeds.some(c => c.length) && fold('What they believe', creeds.flat().some(b => b.god) ? 'Some of it because of you' : 'And whether it is so', () => el('div', { cls: 'two creed' }, ...creeds.map((c, t) => el('div', {}, ...!c.length ? [el('p', { cls: 'soft' }, 'Nothing they share.')] : c.map(b => el('p', {}, `${cap(words.belief(b))}. `, el('span', { cls: 'soft' }, b.god ? '' : words.right(b)), b.god && b.doing < 11 && forgets(t, b.doing))))))), seen.some(g => g?.seen) && fold('What they expect of you', seen.map(g => g?.seen > 8 ? reads(g) : '').filter((t, i, all) => t && all.indexOf(t) === i).join('. ') || 'They are still getting to know you', () => el('div', { cls: 'two creed' }, ...seen.map(g => el('div', {}, el('p', {}, `${reads(g)}.`), ...guesses(g, sim.step(which)).map(p => el('p', { cls: 'soft' }, p)))))), own.some(Boolean) && fold('The place they hold to', same ? `“${words.spell(own[0].name)}”, the same for both` : own[0]?.name === own[1]?.name ? `“${words.spell(own[0].name)}”, at two different spots` : own.filter(Boolean).map(c => `“${words.spell(c.name)}”`).join(' and '), () => same ? el('p', {}, `${holds(own[0], sim.step(which) / 14400)} Among ${words.tribe(T[1])} it is ${own[1].hold} of ${own[1].of}.`.replace('grown ones', `grown ${words.tribe(T[0]).slice(4)}`)) : el('div', { cls: 'two creed' }, ...own.map(c => el('p', { cls: c ? '' : 'soft' }, c ? holds(c, sim.step(which) / 14400) : 'They have none.')))), rites.some(r => r.length) && fold('What they do in need', 'Their moves, and what came after', () => el('div', { cls: 'two creed' }, ...rites.map(all => el('div', {}, ...all.length ? all.map(c => el('p', {}, `${line(c)} `, el('span', { cls: 'soft' }, tally(c)))) : [el('p', { cls: 'soft' }, 'Nothing they all believe in.')])))),
    !gone && fold('What each has worked out', 'Nobody told them. The land says whether it is so', () => science(sim, which, T, doings)), el('div', { cls: 'two', style: { marginTop: '14px', marginBottom: 0 } }, ...[0, 1].map(t => el('button', { cls: 'edge', disabled: !all[t].people, onclick: () => { close(); go(T[t]); } }, `Go to ${words.tribe(T[t])}`)))]);
}

/** What an act of yours was about, as a small round picture. */
export const badge = o => { const e = el('span', { cls: `badge ${o.good ? '' : 'bad'}` }); e.innerHTML = o.act === 5 ? POWERS.hand : o.act === 3 ? POWERS.heal : o.spot ? SPOT : DOING[o.doing] ?? POWERS.hand; return e; };

/** What each people made of the dark sun. */
export function meant(tales) {
  open('What they made of it', [el('p', { cls: 'soft' }, 'Nobody told them. The surest of each people spoke, and the others listened or did not.'), ...tales.map(t => { const m = meaning(t); return el('div', { cls: 'creed', style: { marginTop: '12px' } }, el('h3', {}, el('span', { cls: 'dot', style: { background: COLOURS[t.tribe] } }), cap(words.tribe(t.tribe).slice(4))), el('p', { style: { fontSize: '18px' } }, `${words.name(t.who)} says that ${m.said}.`), el('p', { cls: 'soft' }, `${m.who} ${m.then}`)); })]);
}

/** The few things that are not play. */
export function menu(items) { open('Menu', [el('div', { id: 'menu' }, ...items.filter(Boolean).map(([name, about, work, stay]) => { const b = el('button', { cls: 'edge', onclick: () => { if (!stay) close(); work(b); } }, name, el('small', {}, about)); return b; }))]); }
