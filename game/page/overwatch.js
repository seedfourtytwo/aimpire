// The Overwatcher: notices what nobody foresaw, stops the game to ask you, and keeps the names and pictures you agreed to. It never touches the world.
// It works without any bigger model. If you chose one in its settings, that one suggests the name, the picture and the look.
import { el, open } from './sheets.js';
import { picture, swatch } from './things.js';
import { novel, sources } from './novel.js';
import { Helper, aboutStuff, aboutThing } from './helper.js';
import * as drawn from './drawn.js';
import * as words from './words.js';

const BIG = 1.8, FIRST = 1.2, APART = 6; // how strange something must be to stop the game, the same for the first find on a land, and days between two
const KEY = 'first-land-overwatch', SHOW = 7; // seconds between two pictures over heads
const cap = s => s[0].toUpperCase() + s.slice(1), low = s => s[0].toLowerCase() + s.slice(1);
const wide = (style, ...a) => el('button', { cls: 'edge', style: { width: '100%', marginTop: '8px', ...style }, ...a[0] }, ...a.slice(1));
const ico = inner => { const e = el('span', { cls: 'badge' }); e.innerHTML = inner; return e; };

/** What to call a stuff as long as nobody named it. */
export const plainly = o => { const from = sources(o.stuff).slice(0, 2), made = from.join(' and '); return o.stuff.cooked > 0.5 ? `baked ${made}` : from.length > 1 ? `${made} mix` : `changed ${made}`; };
const title = o => o.kind === 'thing' ? words.owned({ maker: o.maker }, o.doing) : plainly(o);
/** The facts about a find, in words. Each of them is measured in the simulator. */
export function facts(o, today) {
  const ago = today - o.day, when = ago < 1 ? 'today' : ago === 1 ? 'yesterday' : `${ago} days ago`, who = o.maker > 4e9 ? 'somebody' : words.name(o.maker);
  if (o.kind === 'thing') return [`${cap(words.tribe(o.tribe))} have something ${words.DOINGS[o.doing].plain} that took ${o.steps} steps. The biggest leap was ${who === 'somebody' ? 'not theirs' : `${who}’s`}, ${when}.`, `It is made of ${words.madeOf(o.thing)}.`];
  const n = new Set(o.in.map(w => w.work)).size, all = sources(o.stuff), fire = o.stuff.cooked > 0.5, did = all.length > 1 ? fire ? 'mixed and baked' : 'mixed' : fire ? 'baked' : 'changed';
  // "It is harder and stronger than anything in it. It burns better than that too."
  const than = ' than anything in it', is = o.gains.filter(g => /^(harder|stronger)/.test(g)), does = o.gains.filter(g => !is.includes(g)), bare = is.map(g => g.replace(than, '')), water = bare.includes('stronger in water') && bare.includes('stronger');
  return [`${cap(who)} ${did} ${words.list(all)} ${when} and got a stuff that lies nowhere on the land.`, is.length && `It is ${words.list(bare.filter(b => !water || b !== 'stronger in water'))}${than}${water ? ', also when wet' : ''}.`, ...does.map(g => `It ${g}.`), `${cap(words.list(o.tribes.map(words.tribe)))} have it in ${n > 1 ? `${n} things` : 'one thing'}, ${words.list(o.uses.slice(0, 3).map(d => words.DOINGS[d].plain))}.`].filter(Boolean);
}

export class Overwatch {
  /** `hold(on)` stops time and lets it go on, `save(library)` keeps what was decided. */
  constructor({ sim, which, look, bubbles, hold, save, changed, say }) { Object.assign(this, { sim, which, look, bubbles, hold, save, changed, say }); this.helper = new Helper(); this.stops = true; try { this.stops = localStorage.getItem(KEY) !== '0'; } catch { /* it asks */ } this.lands = []; this.finds = []; this.passed = new Set(); this.notes = []; }

  /** Another land, with what was kept for it. `kept` is what the keeper had, by the number of each land. */
  begin(kept = this.lands) { this.lands = Array.isArray(kept) ? kept : []; const own = this.lands.find(l => l.seed === this.sim().seed()); drawn.load(own); this.passed = new Set(own?.passed); this.notes = own?.notes ?? []; this.last = own?.last ?? -Infinity; this.at = -1; this.finds = []; }
  keep() { const { stuffs, things } = drawn.all(), seed = this.sim().seed(); this.lands = [{ seed, stuffs, things, passed: [...this.passed].slice(-200), notes: this.notes, last: Number.isFinite(this.last) ? this.last : undefined }, ...this.lands.filter(l => l.seed !== seed)].slice(0, 3); this.save(this.lands); }

  known(o) { return o.kind === 'stuff' ? drawn.stuffOf(o.stuff) : drawn.all().things.find(t => t.key === o.key); }
  day() { return this.sim().step(this.which()) / 14400; }
  /** What goes by one name already is one find. */
  search() { const seen = new Set(); this.finds = novel(this.sim(), this.which(), this.look.folk.all).filter(o => { const own = o.kind === 'stuff' && this.known(o)?.key; return !own || !seen.has(own) && seen.add(own); }); }

  /** Looks around once a day of theirs. `free` is false while you are busy with something else. */
  watch(free, now = performance.now()) {
    const day = Math.floor(this.day()); if (day !== this.at) { this.at = day; this.search(); }
    if (now > (this.next ?? 0)) { this.next = now + SHOW * 1000; this.show(); }
    if (!free || !this.stops || this.which() || day - this.last < APART) return;
    const o = this.finds.find(f => f.worth > (this.last < 0 ? FIRST : BIG) && !this.passed.has(f.key) && !this.known(f)); if (o) { this.last = day; this.ask(o, true); }
  }
  /** Over the head of somebody who uses it, its picture. */
  show() {
    const own = this.look.folk.all.filter(p => p.state === 2).map(p => ({ id: p.id, icon: drawn.iconOf(this.look.folk.things.get(p.id)), at: this.look.onScreen(...(this.look.folk.head(p.id) ?? [0, -99, 0])) })).filter(p => p.icon && p.at && p.at[0] > 20 && p.at[0] < innerWidth - 20 && p.at[1] > 90 && p.at[1] < innerHeight * 0.75 && !this.bubbles.all.some(b => b.who === p.id));
    if (own.length && this.look.away < 60) { const p = own[Math.floor(this.at + own.length) % own.length]; this.bubbles.add(p.id, p.icon); }
  }

  /** The find, and what to call it. */
  ask(o, stopped = false, back = null) {
    const had = this.known(o), real = o.kind === 'stuff' ? words.natural(o.stuff) : null; let now = { name: had?.name ?? null, rgb: had?.rgb ?? null, grain: had?.grain ?? null, icon: had?.icon ?? null, parts: had?.parts ?? null, missing: '' };
    if (stopped) this.hold(true); let done = false; const end = () => { done = true; if (stopped) this.hold(false); };
    const face = el('canvas', { cls: 'pic', width: 264, height: 264, style: { width: '132px', height: '132px', background: 'none' } }), small = el('span', { cls: 'badge', style: { width: '64px', height: '64px' } }), field = el('input', { id: 'newname', type: 'text', maxLength: 28, value: now.name ?? title(o), autocomplete: 'off' }), told = el('p', { role: 'status', cls: 'soft', style: { minHeight: '1.35em' } });
    const draw = () => { if (o.kind === 'stuff') swatch(face, now.rgb ?? real, now.grain); else picture(face, o.thing, undefined, now.parts ?? undefined); small.hidden = !now.icon; small.innerHTML = now.icon ?? ''; if (now.icon) Object.assign(small.firstChild.style, { width: '40px', height: '40px' }); };
    const helps = wide({}, { onclick: () => this.help(o, real, got => { if (done) return; now = { ...now, ...Object.fromEntries(Object.entries(got).filter(([, v]) => v)) }; if (got.name) field.value = got.name; draw(); }, told, helps) }, '');
    const who = () => { helps.textContent = this.helper.name ? `Ask ${this.helper.name} for a name and a picture` : 'Choose who can name and draw it'; if (!this.helper.name) helps.onclick = () => { this.settings(() => this.ask(o, stopped, back)); if (stopped) this.hold(true); }; };
    const agree = () => { const name = drawn.name(field.value); if (!name) { told.textContent = 'A name of letters, please, two at least.'; return field.focus(); } this.settle(o, { ...now, name }); document.getElementById('shut').click(); this.say(`From now on it is “${name}”.`); };
    draw(); who(); field.onkeydown = e => { e.stopPropagation(); if (e.key === 'Enter') agree(); };
    open(stopped ? 'They are onto something' : cap(had?.name ?? title(o)), [el('div', { cls: 'find' }, face, small), ...facts(o, Math.floor(this.day())).map(t => el('p', { style: { marginBottom: '6px' } }, t)), el('label', { htmlFor: 'newname', style: { display: 'block', fontWeight: 600, marginTop: '10px' } }, 'What shall we call it?'), field, helps, told,
      el('div', { cls: 'acts' }, el('button', { cls: 'main', onclick: agree }, 'Call it that'), el('button', { cls: 'edge', onclick: () => { this.passed.add(o.key); this.keep(); back ? back() : document.getElementById('shut').click(); } }, back ? 'Back' : 'Leave it')),
      el('p', { cls: 'soft', style: { marginTop: '8px' } }, 'Names and pictures are for you. The people have their own words, and nothing in their world changes.'), stopped && el('button', { cls: 'word', onclick: () => { this.halt(false); document.getElementById('shut').click(); this.say('The game won’t stop for new things any more. The menu has them all.'); } }, 'Don’t stop the game for this')], end);
    if (this.helper.name && stopped && this.helper.asked) helps.click(); // once you have asked it yourself, it answers at once
  }

  async help(o, real, show, told, button) {
    button.disabled = true; told.textContent = `Waiting for ${this.helper.name}…`;
    try {
      const said = await this.helper.ask(o.kind === 'stuff' ? aboutStuff(o, real) : aboutThing(o)), got = o.kind === 'stuff' ? drawn.checkStuff(said, real) : drawn.checkThing(said, o.thing); show(got);
      if (got.missing) this.note(o, got.missing);
      const lacks = [!got.name && 'name', !got.icon && 'picture', o.kind === 'thing' && !got.parts && 'shape'].filter(Boolean); told.textContent = `${cap(this.helper.name)} suggests this.${lacks.length ? ` Its ${words.list(lacks)} didn’t fit what is really there, so ${lacks.length > 1 ? 'those stay' : 'that stays'} as before.` : ''} Change what you like.`;
    } catch (e) { told.textContent = `No suggestion: ${e.message}. You can name it yourself.`; }
    button.disabled = false; button.textContent = 'Ask for another one';
  }
  note(o, text) { if (!this.notes.some(n => n.text === text)) this.notes = [...this.notes, { text, about: title(o), by: this.helper.name, day: Math.floor(this.day()) }].slice(-20); this.keep(); }

  /** From here on it is called and drawn like this. */
  settle(o, { name, rgb, grain, icon, parts }) {
    if (o.kind === 'stuff') drawn.keepStuff({ key: o.key, of: [...o.stuff.of], cooked: o.stuff.cooked, from: o.stuff.from, name, rgb, grain, icon }); else drawn.keepThing({ key: o.key, print: drawn.print(o.thing), name, icon, parts });
    this.passed.delete(o.key); this.keep(); this.changed();
  }
  halt(on) { this.stops = on; try { localStorage.setItem(KEY, on ? '1' : '0'); } catch { /* asked again next time */ } }

  /** Everything new on this land, named or not. */
  list() {
    this.search(); const back = () => this.list(), row = o => { const own = this.known(o), c = el('canvas', { cls: 'pic', width: 120, height: 120 }); if (o.kind === 'stuff') swatch(c, own?.rgb ?? words.natural(o.stuff), own?.grain); else picture(c, o.thing); return el('li', {}, el('button', { onclick: () => this.ask(o, false, back) }, c, el('span', {}, el('b', {}, cap(own?.name ?? title(o))), el('small', {}, o.kind === 'stuff' ? `${o.gains[0] ? cap(o.gains[0]) : `A mix of ${words.list(sources(o.stuff))}`}` : `${o.steps} steps, ${words.DOINGS[o.doing].plain}`)), own?.icon && ico(own.icon))); }, [stuffs, things] = ['stuff', 'thing'].map(k => this.finds.filter(o => o.kind === k).slice(0, 12).map(row)), head = t => el('h3', { style: { marginTop: '14px' } }, t);
    open('New under the sun', [el('p', {}, stuffs.length + things.length ? 'Nobody put these into the game. The people made them out of what lies around.' : 'Nothing yet that wasn’t here before. It takes them a while.'), stuffs.length > 0 && head('New stuffs'), el('ul', { cls: 'finds' }, ...stuffs), things.length > 0 && head('Inventions'), el('ul', { cls: 'finds' }, ...things), this.notes.length > 0 && head('Ideas for the game'), this.notes.length > 0 && el('p', { cls: 'soft' }, 'Guesses of the model about what the world can’t do yet. None of them changes anything.'), el('ul', { cls: 'mine' }, ...this.notes.map(n => el('li', {}, `${n.text} `, el('span', { cls: 'soft' }, `(${cap(n.by)}, about ${n.about})`)))), wide({}, { onclick: () => this.settings(back) }, 'Settings of the Overwatcher')]);
  }

  async settings(back) {
    const { helper } = this, all = await helper.choices(), pick = (id, label, about) => { const b = el('button', { cls: 'edge choice', onclick: () => { helper.choose({ who: id }); this.settings(back); } }, el('b', {}, label), el('span', {}, about)); b.setAttribute('aria-pressed', helper.set.who === id); return b; };
    const own = helper.set.who === 'own' && ['address', 'model'].map(k => { const i = el('input', { type: 'text', value: helper.set[k], id: `own${k}`, onchange: () => helper.choose({ [k]: i.value.trim() }) }); i.onkeydown = e => e.stopPropagation(); return el('label', {}, cap(k), i); });
    const stop = el('button', { cls: 'edge choice', onclick: () => { this.halt(!this.stops); this.settings(back); } }, el('b', {}, this.stops ? 'It stops the game and asks you' : 'It never stops the game'), el('span', {}, this.stops ? 'When something is really new, at most once in six of their days. Tap to turn this off.' : 'New things only go on its list. Tap to let it ask you.')); stop.setAttribute('aria-pressed', this.stops);
    open('The Overwatcher', [el('p', {}, 'It watches for things nobody foresaw. It can name and draw them, and it never changes the world.'), stop, el('h3', { style: { marginTop: '14px' } }, 'Who suggests names and pictures'), pick(null, 'Nobody', 'You name things, and they look as their stuffs look.'), ...all.map(h => pick(h.id, h.label, h.about)), ...(own || []), !all.some(h => h.id === 'own') && el('p', { cls: 'soft', style: { marginTop: '8px' } }, 'A model on your own computer, such as Qwen, can’t be reached from a page on claude.ai. It works when the game runs on your computer.'), wide({}, { onclick: back }, 'Back')]);
  }
}
