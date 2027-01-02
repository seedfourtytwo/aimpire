// The one you look at: what they do, what they tried last and why, and what you can do about it.
import { WARM, when } from './winter.js';
import { picture } from './things.js';
import { bench } from './shape.js';
import * as sheets from './sheets.js';
import * as words from './words.js';
import { DOING } from './icons.js';

const $ = id => document.getElementById(id), write = (id, text) => { if ($(id).textContent !== text) $(id).textContent = text; };
const feels = v => v > 0.5 ? 'loves' : v > 0.05 ? 'likes' : v < -0.5 ? 'hates' : v < -0.05 ? 'dislikes' : 'doesn’t mind';

export class Card {
  constructor(o) {
    Object.assign(this, o); this.shown = '';
    this.press('praise', () => this.touch(900), false); this.press('scold', () => this.touch(-900), false); this.press('heal', () => this.heal(), false); this.press('carve', () => this.carve()); this.press('dream', () => this.dream(), false); this.press('leave', () => { this.leave(); this.idle(); });
    this.press('hungry', () => { const p = this.look.folk.all.find(q => q.id === this.id); if (p) this.hungry(p.tribe); }, false);
    this.press('family', () => { const w = this.why(); if (w?.grewFrom) sheets.family(this.sim(), this.which(), w.grewFrom, this.today(), w.doing); }, false);
  }
  get id() { return this.look.folk.chosen; }
  /** What they have in their hands, by the name of whoever found it. A thing nobody kept yet has none. */
  called(p) {
    const u = p.doing >= 0 && p.doing < 11 ? this.sim().uses(this.which(), p.id) : null, line = u ? this.sim().line(this.which(), u.work).reverse() : []; if (!line.length) return undefined;
    // Something made for another use keeps the name of that one: they fish from somebody's ladder.
    const as = line.some(o => o.doing === p.doing) ? p.doing : line.at(-1).doing, own = words.owned(words.inventor(line, as), as, p.id); return u.changed ? `a new version of ${own}` : own;
  }
  why() { return this.id === null ? null : this.sim().why(this.which(), this.id); }

  meet(id) { const { look } = this; look.folk.chosen = id; this.shown = ''; if (look.away > 30) look.closer = 24; document.body.classList.add('meet'); $('card').hidden = false; this.waits = this.which() === 0 && !!this.why() && !look.folk.all.find(p => p.id === id)?.carried; this.learn('meet'); this.idle(); this.show(); }
  leave() { this.waits = false; if (this.id === null) return; this.look.folk.chosen = null; document.body.classList.remove('meet'); $('card').hidden = true; }

  show() {
    const { id, look } = this; if (id === null) return; const sim = this.sim(), p = look.folk.all.find(q => q.id === id);
    if (!p) { const t = sim.tales(this.which()).find(q => q.what === 1 && q.who === id); this.leave(); return this.say(t ? `${words.tale(t)}.` : ''); }
    const w = this.why(), [tried, because = '', still = ''] = words.last(w, w && sim.made(this.which(), id), work => sim.line(this.which(), work)), lack = ['thirsty', 'hungry', 'cold'].filter((_, i) => p.wants[i] > 0.7).join(' and '), year = p.age === 1 ? 'day' : 'days';
    const season = when(sim, this.which()), chilly = season.winter || season.to <= 22;
    const title = `${words.name(id)} of ${words.tribe(p.tribe)}`, voice = sim.voices(this.which()).find(v => v.who === id), about = `${p.age} ${year} old, ${words.build(p.build) ? `${words.build(p.build)}, ` : ''}${words.trust(p.trust)}${voice ? `. ${voice.many} of ${words.tribe(p.tribe)} go by what they say` : ''}`; if (this.title !== title + about) { this.title = title + about; $('who').replaceChildren(title, Object.assign(document.createElement('small'), { textContent: about })); }
    write('doing', `${this.waits ? 'Time waits for you. ' : ''}${look.folk.flung.has(id) ? 'In the air!' : sim.gazing(this.which()) ? 'Looking up at the dark sun.' : words.doing(p, look.folk.things.get(id), this.called(p))}${lack ? ` Very ${lack}.` : ''}${chilly && !p.carried ? (warm => warm >= WARM ? ' Warmly dressed.' : ' Nothing warm on.')(sim.dressed(this.which()).find(d => d.who === id)?.warm ?? 0) : ''}${p.carried || p.strength < 0.9 ? '' : p.fat > 2 ? lack.includes('hungry') ? ' They have fat to live on for a while.' : ' Round and well fed.' : p.fat < 0.3 ? ' Thin: nothing to live on if food runs out.' : ''}${p.strength < 0.5 ? ' Close to death.' : p.strength < 0.9 ? ' Hurt or weak.' : ''}`);
    $('hungry').hidden = !(p.wants[1] > 0.7 && !p.carried && (sim.fare(this.which(), p.tribe)?.share ?? 1) < 0.97);
    const met = p.carried ? null : sim.dealt(this.which(), id); /* What praise would be about has to stand here. */
    write('tried', p.carried ? 'Learns by watching.' : met ? `Just ${words.DEALT[met.deed]} ${words.tribe(met.other)}.` : `Last: ${tried}`); write('because', p.carried ? '' : met ? 'Praise or scold them for that.' : `${because} ${still}`); const h = sim.hears(this.which(), id); write('heard', h ? words.heard(h) : ''); $('heard').hidden = !h; const all = sim.believes(this.which(), id), b = all.find(x => x.god && Math.abs(x.how) > 0.2) ?? all[0]; write('belief', b ? `Believes ${words.belief(b)}. ${b.god ? '' : words.right(b)}` : ''); $('belief').hidden = !b; $('family').hidden = p.carried || !w?.grewFrom;
    const key = `${id}|${p.carried}|${w?.step}|${met ? met.deed + 16 * met.other : ''}`; if (key !== this.shown) { if (this.shown.split('|')[0] === `${id}`) this.fresh = performance.now(); this.shown = key; const thing = p.carried ? null : sim.made(this.which(), id); $('hold').hidden = !thing?.cells.some(Boolean); picture($('hold'), thing); $('hold').setAttribute('aria-label', thing ? `What they tried last, made of ${words.madeOf(thing)}` : ''); $('carve').disabled = $('hold').hidden; }
    $('praise').disabled = $('scold').disabled = !w || p.carried || performance.now() - this.fresh < 600; $('heal').disabled = $('dream').disabled = p.carried;
  }

  touch(much) {
    const { id } = this, sim = this.sim(), w = this.why(), clear = sim.clear(this.which(), id); if (!w || performance.now() - this.fresh < 600) return; this.waits = false; // a tap meant for the try before this one is no praise for this one
    const met = sim.dealt(this.which(), id);
    if (met) { sim.praise(id, much); this.sound.play(much > 0 ? 'praise' : 'scold'); this.look.folk.touch(id, much > 0); this.learn('touch'); this.changed(); this.fresh = performance.now(); return this.say(`${words.name(id)} just ${words.DEALT[met.deed]} ${words.tribe(met.other)}, and will do that ${much > 0 ? 'more' : 'less'} readily now.${met.near ? ` ${met.near === 1 ? 'Somebody' : `${met.near} of their people`} nearby took it in too.` : ''}`); }
    sim.praise(id, much); this.sound.play(much > 0 ? 'praise' : 'scold'); this.look.folk.touch(id, much > 0); this.bubbles.add(id, DOING[w.doing], much > 0); this.learn('touch'); this.changed(); const now = this.why(), who = words.name(id), them = w.watched ? ` ${w.watched} who watched took it in too.` : '';
    this.say(`${who} now ${feels(now.likes)} ${words.DOINGS[w.doing].like}${much > 0 && w.changed ? ' and will build on this one' : ''}.${them}${much > 0 && clear < 0.2 && sim.signs(0).filter(s => s.act === 0).length > 5 ? ' But you praise so much that it says little by now.' : ''}`);
  }
  heal() { const { id } = this; this.waits = false; this.sim().heal(id); this.sound.play('heal'); this.look.folk.touch(id, true); this.changed(); }

  /** Shape what they shall see in their sleep. Whether they try it is for their own brain to weigh. */
  dream() {
    const { id } = this, sim = this.sim(), p = this.look.folk.all.find(q => q.id === id), w = this.why(), who = words.name(id); if (!p || p.carried) return; const doing = w?.doing ?? 1, b = sim.best(0, p.tribe, doing);
    bench(sim, 0, [p.tribe], b.thing ? [{ thing: b.thing, label: `Start from what ${words.tribe(p.tribe)} use ${words.DOINGS[doing].plain}` }] : [], (cells, d) => {
      const had = sim.deeds(0); sim.dream(id, d, cells); if (sim.deeds(0) === had || !sim.dreams(0).some(o => o.who === id)) return this.say(`${who} could make nothing of that dream.`); this.waits = false; this.sound.play('heal'); this.look.folk.touch(id, true); this.changed();
      this.say(`${who} will see it in their mind. When they next want something better ${words.DOINGS[d].plain}, they weigh it against their own ideas.`);
    }, { title: `A dream for ${who}`, about: 'Draw what they shall see, from the side, and pick what it is for.', doing });
  }

  /** Into the nearest stone that carries nothing yet, or into a new one beside them. */
  carve() {
    const { id, look } = this, sim = this.sim(), s = look.folk.places.get(id), w = this.why(); if (!s || !w) return;
    const taken = new Set(sim.carvings(0).map(c => c.stone)), near = look.stones.map((m, i) => [Math.hypot(m.position.x - s.x, m.position.z - s.z), i]).filter(([d, i]) => d < 9 && !taken.has(i) && look.height(look.stones[i].position.x, look.stones[i].position.z) > 0).sort((a, b) => a[0] - b[0])[0];
    let stone = near?.[1]; if (stone === undefined) { const a = look.turn, x = s.x + Math.sin(a) * 3.4, z = s.z + Math.cos(a) * 3.4; stone = sim.things(0); sim.stone([x, Math.max(0, look.height(x, z)) + 1.3, z]); if (sim.things(0) === stone) return this.say('The land is full of stones. Carve into one that lies here already.'); }
    sim.carve(stone, id); this.sound.play('carve'); this.changed(); this.leave(); look.goTo(near ? look.stones[stone].position.x : s.x, near ? look.stones[stone].position.z : s.z, 22);
    if (!sim.carvings(0).some(c => c.stone === stone)) return this.say('There was nothing to carve yet.');
    this.say(`Carved in stone. Whoever comes by will see what ${words.name(id)} made ${words.DOINGS[w.doing].plain}, also long after ${words.name(id)} is gone.${w.gave[0] + w.gave[1] + w.gave[2] < 0 ? ' But it did them more harm than good.' : ''}`);
  }
}
