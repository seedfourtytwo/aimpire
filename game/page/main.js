// The page: time, saving, and passing on what your hand did. The world itself is in the simulator.
import { openSimulator, LIVE, REPLAY, STEPS_PER_SECOND as RATE } from './world.js';
import { Chronicle } from './chronicle.js';
import { Keeping, LARGE } from './keeping.js';
import { Look } from './look.js';
import { Hand } from './hand.js';
import { Moments } from './moments.js';
import { Bubbles } from './bubbles.js';
import { Needs } from './need.js';
import { knownFor } from './standards.js';
import { Card } from './card.js';
import { Sound } from './sound.js';
import { FAST, MENU, PAUSE, PLAY, POWERS } from './icons.js';
import { because, behind, tradition } from './because.js';
import { story } from './story.js';
import * as sheets from './sheets.js';
import { Mind } from './mind.js';
import * as away from './away.js';
import { Dreams } from './dreams.js';
import { Rites, meetings } from './rites.js';
import { Dark } from './omen.js'; import { told as tied } from './flows.js'; import { ended } from './ended.js'; import { gone } from './remains.js'; import { parting } from './parting.js'; import { fed } from './fed.js'; import { Follow } from './follow.js'; import { pending } from './pending.js'; import { DEALS, SUN } from './icons.js';
import { LACKS } from './need.js';
import { ideas } from './ideas.js';
import { bench } from './shape.js';
import * as winter from './winter.js';
import * as words from './words.js'; import { Overwatch } from './overwatch.js';
import { Places } from './places.js';
import { beyond, glimpse, shore } from './shore.js';
import { about as aboutCairn } from './cairns.js';

const $ = id => document.getElementById(id), mood = document.body.classList, newSeed = () => crypto.getRandomValues(new Uint32Array(1))[0];
const write = id => text => { if ($(id).textContent !== text) $(id).textContent = text; };
let hush = 0; /** One line above the tools. It goes away by itself unless it has to stay. */
const say = (text, stay = false) => { write('say')(text); $('say').classList.remove('hint'); hush = stay ? Infinity : performance.now() + 4500 + text.length * 45; };

// What you are told at the start, one thing at a time. Each goes once you have done it.
const FIRST = [
  ['meet', 'Two peoples just woke up on this island. They know nothing, and in # days winter comes. Tap somebody to look into their head.'],
  ['touch', 'Praise what they tried, and they will build on it. Scold it, and they will leave it.'],
  ['take', 'Rest a finger on somebody, then drag, to pick them up. Whoever sees it will wonder what it meant.'],
  ['compare', 'Now and then, compare the peoples. What you teach makes them grow apart.'],
];
const TOOLS = [
  ['hand', 'Hand', 'Rest a finger on people, animals or stones, then drag. Let go while moving to throw.'],
  ['heal', 'Heal', 'Tap somebody to make them well.'],
  ['rain', 'Rain', 'Tap for a shower, or hold and lead a storm. Where it rains, things grow faster and fires go out.'],
  ['grow', 'Grow', 'Tap where plants should spring up.'],
  ['raise', 'Raise', 'Hold the land or the sea to pull the ground up. Tap Raise again to dig instead.'],
  ['bolt', 'Bolt', 'Tap where lightning should strike. It burns, and it can kill.'],
  ['give', 'Give', 'Shape a thing and give it to them.'],
  ['stone', 'Stone', 'Tap where a stone should fall. Mind who stands there. Tap Stone again for a star.'],
];

const LOOKS = 'first-land-looks'; // where names and pictures are kept, apart from the land itself
const WEATHER = { rain: 'shower', grow: 'grove', bolt: 'bolt' }; // the power, and how it is drawn

async function unpack(text) {
  const packed = Uint8Array.from(atob(text.trim()), c => c.charCodeAt(0));
  return new Response(new Blob([packed]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
}

async function start() {
  const code = await unpack($('sim').textContent); let sim = await openSimulator(code), look;
  try { look = new Look($('view')); } catch (e) { console.error(e); return say('This land needs 3D graphics, and this browser didn’t start them. Try the link in Chrome.', true); }

  let which = LIVE, speed = 1, over = false, stopped = true, broken = false, before = null, age = 0, beat = 0;
  const keeping = new Keeping({ bytes: () => sim.save(), warn: write('warn'), lost: () => { quiet(); stopped = true; mood.add('elsewhere'); mood.remove('replay'); $('bar').hidden = true; say('Your land is open in another tab.', true); } });

  // Buttons appear where others just were, so a second tap could hit something never meant. After a press that
  // changes the buttons, all of them rest until no tap has come for a moment.
  let rest = 0;
  const calm = (work, changes = true) => (...a) => { const now = performance.now(), early = now < rest; if (early || changes) rest = now + 600; if (!early && !mood.contains('waking')) { work(...a); if (changes) requestAnimationFrame(() => { rest = Math.max(rest, performance.now() + 600); }); } };
  const press = (id, work, changes) => { $(id).onclick = calm(work, changes); };

  // The first few minutes.
  let learnt = {}; try { learnt = JSON.parse(localStorage.getItem('first-land-learnt')) ?? {}; } catch { /* a browser that keeps nothing starts from the first hint */ }
  const learn = what => { if (learnt[what]) return; learnt[what] = 1; try { localStorage.setItem('first-land-learnt', JSON.stringify(learnt)); } catch { /* shown again next time */ } };
  const hint = () => {
    const [what, text] = FIRST.find(([k]) => !learnt[k]) ?? [], w = winter.when(sim, LIVE); if (!what) return;
    return (sim.step(LIVE) > 5 * DAY ? text.replace('Two peoples just woke up on this island. They know nothing', 'They work everything out by themselves') : text).replace('in # days winter comes', winter.nature(sim, LIVE) === 'mild' ? 'winters are mild here' : w.winter ? 'it is winter' : `winter comes ${winter.days(w.to)}`);
  };
  // The first one stays until it is done. The others go after a while and come back later.
  const hinted = {}, times = {}, idle = () => { if (!stopped && which === LIVE && !sim.folk(LIVE).length) return say('Nobody is left on this land. The menu has what can come next.', true); const h = which === LIVE && !stopped && hint(), now = performance.now(); if (h && (!learnt.meet || !(now - hinted[h] < 60000))) { hinted[h] ??= now; if (now - hinted[h] > 60000) { hinted[h] = now; times[h] = (times[h] ?? 0) + 1; } if (times[h] > 1) return write('say')(''); say(h, !learnt.meet); $('say').classList.add('hint'); } else write('say')(''); };

  // What the days bring.
  let paused = false, left = 0, seen = -1, form = -1, flying = false;
  const DAY = 240 * RATE, FLY = 240; // a day a second, if the device keeps up
  const SEASONS = ['spring', 'summer', 'autumn', 'winter'];
  const NEWS = { storm: 'A storm', flood: 'A flood', drought: 'A drought', wildfire: 'A wildfire', slide: 'Hillsides slid down', frost: 'Deep snow and hard frost', quake: 'The ground shook', lava: 'Lava runs from the mountain', blight: 'A sickness runs through the woods', seaice: 'The sea froze over', veil: 'Ash hides the sun', star: 'A star fell' };
  function almanac() {
    const s = sim.sky(which), hour = sim.hour(which), wet = look.dark > 0.3 ? 'the sun is dark' : look.heaven.showers.length ? 'your rain' : s.rain > 0.02 ? (s.heat < 1 ? 'snow' : s.rain > 0.12 ? 'heavy rain' : 'rain') : s.cloud > 0.6 ? 'clouds' : !look.still && look.day.light < 0.35 ? 'clear night' : 'sun', wind = Math.hypot(s.windX, s.windZ), d = seen % s.year;
    write('date')(`Year ${Math.floor((seen + s.year / 24) / s.year) - Math.round((seen - sim.step(which) / DAY) / s.year) + 1}, ${SEASONS[Math.floor((d + s.year / 24) / s.year * 4) % 4]}`);
    const n = sim.news(which).findLast(n => seen - n.day < 2 && NEWS[n.what]); const near = winter.sign(sim, which); write('day')(`${Math.round(look.still ? s.heat : hour.heat)}°, ${n ? NEWS[n.what].toLowerCase() : near || `${wet}${wind > 1.35 ? ', strong wind' : ''}`}`);
  }

  const today = () => Math.floor((sim.step(which) - 1) / DAY), sound = new Sound(), bubbles = new Bubbles($('over'), look), needs = new Needs($('over'), look), moments = new Moments(m => { sound.play('tap'); if (m.gone !== undefined) return void parting(sim, which, m.gone); if (m.at) { card.leave(); if (m.power) { const b = document.querySelector(`[data-power=${m.power}]`); b?.classList.add('asked'); setTimeout(() => b?.classList.remove('asked'), 15000); } return look.goTo(m.at[0], m.at[1], m.near ?? 34); } if (m.who === undefined) return home(m.tribe); const now = sim.why(which, m.who); if (m.work && now?.work !== m.work && sim.line(which, m.work).length) return sheets.family(sim, which, m.work, today()); if (!look.folk.places.has(m.who)) { home(m.tribe ?? 0); return say(`${words.name(m.who)} is gone.`); } card.meet(m.who); });
  const card = new Card({ hungry: t => whyHungry(t), look, sim: () => sim, which: () => which, say, learn, idle, changed: () => keeping.save(), today, bubbles, press, sound });
  const follow = new Follow({ look, sim: () => sim, which: () => which, say, meet: id => { const p = look.folk.all.find(q => q.id === id); if (!p) return; look.goTo(p.x, p.z, Math.min(look.away, 26)); card.meet(id); }, flying: () => flying, slow: () => slows() });
  const mind = new Mind({ meet: id => { card.meet(id); mind.look(id); }, sim: () => sim, which: () => which }); press('look', () => { const { id } = card; if (id !== null) { card.waits = false; mind.look(id); } }, false);
  // What the land does to them is worth a look, if there is still something to see.
  let across; /** Where the other shore lies, looked up once for each land. */
  moments.land = () => Object.entries({ flood: 'The water rises over the land.', wildfire: 'The dry land burns.', lava: 'Lava runs down the mountain.', slide: 'A hillside slid down.', star: 'A star fell from the sky.' }).flatMap(([what, text]) => { const n = sim.news(which).findLast(n => n.what === what && seen - n.day < 2), at = n && look.place(what); return at ? [{ key: `land${what}|${Math.floor(n.day / 5)}`, at, worth: 9, text: [text, ' Tap to see it.'] }] : []; }).concat(which === LIVE ? glimpse(across ??= shore(sim.land(LIVE)) ?? false, sim.step(LIVE) / DAY, sim.homes(LIVE).some(beyond)) : [], needs.news, look.standards.news, look.works.news, places.news, dreams.news, rites.news, flying ? [] : rites.asks, look.gifts.news.map(n => ({ ...n, thing: sim.work(which, n.gift) })));
  moments.yours = () => yours(); look.heard = (what, force) => sound.play(what, 0.3 + force); moments.shown = m => { sound.play('moment'); if (m.gone !== undefined) slows(); };
  // Notices what nobody foresaw. Time stands still while it asks, and goes on as it did before.
  let went = false, settled = 0; const overwatch = new Overwatch({ sim: () => sim, which: () => which, look, bubbles, say: t => say(t), hold: on => { if (on) { went = flying || resume > 0; fly(false); pause(true); sound.play('moment'); } else { pause(false); if (went) fly(true); } }, save: o => keeping.save({ [LOOKS]: new TextEncoder().encode(JSON.stringify(o)) }), changed: () => { look.works.key = look.gifts.key = look.folk.kept = ''; for (const s of look.folk.places.values()) s.key = ''; look.folk.clothes.clear(); moment = -1; } });
  const rites = new Rites(), dreams = new Dreams(), places = new Places(); let mine = [], mineAt = -1; /** What came of your deeds, worked out twice a day. */
  const yours = () => { const now = `${which}|${Math.floor(sim.step(which) / DAY * 2)}|${sim.deeds(which)}`; if (now !== mineAt) { mineAt = now; mine = because(sim, which, today(), DAY); } return mine; };
  const home = t => { const h = sim.homes(which)[t]; if (h) { card.leave(); look.goTo(h[0], h[1], 30); } };

  // Your hand and its powers.
  let thrown = null, later = null, fell = null; // who or what is in the air because of you, what to say once your hand is empty, and a stone on its way
  const hand = new Hand($('view'), look, {
    sim: () => sim, can: () => !stopped && which === LIVE,
    on: {
      tap: (t, p, x, y) => { if (stopped) return; if (t?.person !== undefined) return card.meet(t.person); const c = t?.stone !== undefined && sim.carvings(which).find(q => q.stone === t.stone); card.leave(); if (c) { sheets.family(sim, which, c.work, Math.floor((sim.step(which) - 1) / DAY)); } else { const known = look.standards.at(x, y) ?? (p && (look.gifts.at(p) ?? look.stars.at(p, h => words.tribe(sim.homes(which).findIndex(o => o[0] + 2.6 === h.x))))); if (known) return say(known); const two = look.ties.at(x, y); if (two) return say(tied(look.ties, two, words, sim.between(which, ...two), sim.between(which, two[1], two[0]))); const s = p && look.pantry.near(p), n = s && Math.round(s.age); if (s) say(`Food put by, ${s.many > 1 ? 'the most of it ' : ''}by ${words.name(s.maker)}: enough for ${Math.max(1, Math.round(s.food / 1.5))} meal${s.food < 2.25 ? '' : 's'}, ${n < 1 ? 'fresh from today' : `${s.many > 1 ? 'up to' : 'about'} ${n} day${n > 1 ? 's' : ''} old`}.`); else tellSpot(p, x, y); } },
      take: t => { thrown = t; pause(false); sound.play('take'); card.leave(); fly(false); learn('take'); say(t.person !== undefined ? `${words.name(t.person)} is in your hand. Set them down gently, or let go while moving to throw.` : 'Let go while moving to throw.', true); },
      drop: () => { sound.play('throw'); keeping.save(); say(later ?? ''); if (!later) idle(); later = null; },
      power: (name, t, p, held) => {
        if (name === 'give') { if (!give(p)) return; }
        else if (name === 'heal') { if (t?.person === undefined) return say(paused ? 'Nobody there. Tap right on somebody.' : 'Nobody there. Tap closer to somebody, or stop time first.'); sim.heal(t.person); look.folk.touch(t.person, true); sound.play('heal'); }
        else if (name === 'word') { if (!p || p.y <= 0.05 || Math.max(Math.abs(p.x), Math.abs(p.z)) > look.half) return say('Tap a place on dry land.', true); if (Array.isArray(hand.word)) { const x = Math.min(p.x, look.half - 2.4); sim.carveWord([x, p.z], hand.word[0]); sim.carveWord([x + 2.2, p.z], hand.word[1]); sound.play('carve'); say(`“${hand.word.map(words.spell).join(' ')}” is carved here. Watch what those who come by take it for.`); } else { sim.carveWord([p.x, p.z], hand.word); sound.play('carve'); say(`“${words.spell(hand.word)}” is carved here. Whoever knows the word may take it as a hint.`); } wield('hand'); }
        else if (p && name === 'stone') { if (sim.things(LIVE) >= 300) return say('The land is full: 300 stones is the most it holds.'); const r = look.half - 1.5; if (Math.abs(p.x) > r || Math.abs(p.z) > r) return; sim.stone([p.x, Math.max(0, p.y) + 14, p.z]); say('A stone falls from the sky.'); fell = { stone: sim.things(LIVE) - 1, at: performance.now() + 3200 }; }
        else if (p && name === 'rain' && held) { const r = look.half - 1.5, at = [p.x, p.z].map(v => Math.max(-r, Math.min(r, v))), was = sim.sky(LIVE).bolt; sim.lead(at); const sky = sim.sky(LIVE), side = look.side; look.heaven.lead(...at); if (sky.bolt >= 0 && sky.bolt !== was) { look.heaven.bolt(sky.bolt % side * look.gap - look.half, Math.floor(sky.bolt / side) * look.gap - look.half); sound.play('bolt'); } else if (!look.heaven.heard || performance.now() - look.heaven.heard > 1400) { look.heaven.heard = performance.now(); sound.play('shower'); } look.country.show(sim.cover(LIVE), { ...sky, bolt: -1 }); slows(); return keeping.save(); }
        else if (p && (name === 'raise' || name === 'dig')) { if (Math.max(Math.abs(p.x), Math.abs(p.z)) > look.half - 1) return say('That is too far out.'); sim[name]([p.x, p.z]); form = sim.shaped(LIVE); look.shape(sim.land(LIVE), true); look.country.show(sim.cover(LIVE), sim.sky(LIVE)); look.rumble(p.x, p.z); slows(); return keeping.save(); }
        else if (p && name === 'star') { const waits = sim.starWaits(LIVE); if (waits) return say(`No star will come for another ${waits} day${waits > 1 ? 's' : ''}.`); if (p.y <= 0.05 || Math.max(Math.abs(p.x), Math.abs(p.z)) > look.half - 2) return say('Tap dry land, or the sea swallows it.'); if (!sim.starCan(LIVE, p.x, p.z)) return say('It can’t fall there. Tap another place.'); if (!calling || Math.hypot(calling.x - p.x, calling.z - p.z) > 6 || performance.now() > calling.until) { calling = { x: p.x, z: p.z, until: performance.now() + 9000 }; return say('Here? Tap the same place once more, and it falls.', true); } calling = null; sim.star([p.x, p.z]); if (!sim.starWaits(LIVE)) return say('It can’t fall there. Tap another place.'); wield('hand'); starry(); form = sim.shaped(LIVE); setTimeout(() => { if (which === LIVE) { look.shape(sim.land(LIVE), true); look.country.show(sim.cover(LIVE), sim.sky(LIVE)); } }, 1100); say('A star falls. What lies there is hard, and there is not much of it.'); }
        else if (!p && name !== 'heal') return say('Tap the land itself.');
        else if (name === 'grow' && p.y <= 0.02) return say('Nothing grows in the sea. Tap dry land.');
        else if (p && WEATHER[name]) { const at = [p.x, p.z].map(v => Math.max(1.5 - look.half, Math.min(look.half - 1.5, v))); sim[name](at); look.heaven[WEATHER[name]](...at); sound.play(WEATHER[name] === 'grove' ? 'grow' : WEATHER[name]); look.country.show(sim.cover(LIVE), sim.sky(LIVE)); }
        else return; slows(); if (paused && name !== 'heal' && name !== 'word' && name !== 'give') say('Time stands still. This happens as soon as you let it go on.', true); keeping.save();
      },
    },
  });
  // A thing you shaped, waiting for the place where you set it down.
  const shape = () => { if (!sim.folk(LIVE).length) return idle(); const best = sim.homes(LIVE).flatMap((_, t) => look.folk.all.some(p => p.tribe === t) ? [...words.DOINGS.keys()].sort((a, b) => sim.tribe(LIVE, t).spent[b] - sim.tribe(LIVE, t).spent[a]).map(d => ({ d, b: sim.best(LIVE, t, d) })).filter(o => o.b.thing).slice(0, 2).map(o => ({ thing: o.b.thing, label: `Start from what ${words.tribe(t)} use ${words.DOINGS[o.d].plain}` })) : []); bench(sim, LIVE, sim.homes(LIVE).map((_, t) => t).filter(t => look.folk.all.some(p => p.tribe === t)), best, cells => { hand.gift = cells; wield('give'); say('Now tap where to set it down, close to a home.', true); }); };
  /** Who may come for a gift, if anybody. Only a people whose land has all of it can make anything of it. */
  const hopes = g => {
    const near = sim.homes(which).map((h, t) => ({ t, far: Math.hypot(h[0] - g.x, h[1] - g.z) })).filter(o => look.folk.all.some(q => q.tribe === o.t)).sort((a, b) => a.far - b.far)[0]; if (!near) return 'Nobody is left to find it.';
    const from = sim.work(which, g.work)?.kinds.reduce((n, k) => n | k.from, 0) ?? 0, not = words.STUFFS.filter((_, n) => from >> n & 1 && !(sim.lands(which)[near.t] >> n & 1)), who = words.tribe(near.t);
    return near.far > 20 ? 'Nobody lives close, so it may be a while before somebody finds it.' : not.length ? `But ${who} have no ${words.list(not)} on their land, so it means nothing to them.` : `${who.replace('the', 'The')} will come and look when they have time.`;
  }; look.gifts.hopes = g => hopes(g);
  const give = p => {
    if (!hand.gift) { shape(); return false; } if (!p || p.y <= 0.05) { say('Tap a place on dry land.', true); return false; }
    const had = sim.gifts(LIVE).at(-1)?.work;
    sim.give([p.x, p.z], hand.gift); if (sim.gifts(LIVE).at(-1)?.work === had) { say('It can’t lie here. Tap another place.', true); return false; }
    hand.gift = null; wield('hand'); sound.play('heal'); const g = sim.gifts(LIVE).at(-1); look.gifts.show(sim.gifts(LIVE), w => sim.work(LIVE, w), sim.step(LIVE) / DAY); say(`It lies there. ${hopes(g)}`); return true;
  };
  const wield = name => { hand.power = name; const sky = $('tools').querySelector('[data-power=star]'); if (sky && name !== 'star') { sky.dataset.power = 'stone'; sky.innerHTML = POWERS.stone; sky.append('Stone'); } for (const b of $('tools').children) b.setAttribute('aria-pressed', b.dataset.power === name); };
  let calling = null; $('tools').replaceChildren(...TOOLS.map(([name, label, about]) => { const b = document.createElement('button'); b.innerHTML = POWERS[name]; b.append(label); b.dataset.power = name; b.onclick = () => { if (name === 'give' && which === LIVE && !stopped) return shape(); if (name === 'raise') return mould(b); if (name === 'stone' && hand.power === 'stone') return star(b, true); if (name === 'stone') star(b, false); wield(name); say(about); }; return b; })); wield('hand');
  const star = (b, on) => { calling = null; b.dataset.power = on ? 'star' : 'stone'; b.innerHTML = POWERS[on ? 'star' : 'stone']; b.append(on ? 'Star' : 'Stone'); if (on) { wield('star'); const waits = sim.starWaits(LIVE); say(waits ? `No star will come for another ${waits} day${waits > 1 ? 's' : ''}.` : 'Tap where a star should fall. It brings iron, and kills whoever stands right there. None will come for 30 days after that.'); } };
  /** One button for both ways: a second tap turns raising into digging and back. */
  const mould = b => { const to = hand.power === 'raise' ? 'dig' : 'raise'; b.dataset.power = to; b.innerHTML = POWERS[to]; b.append(to === 'dig' ? 'Dig' : 'Raise'); wield(to); say(to === 'dig' ? 'Hold the ground to press it down. Where it gets lower than the sea, the sea comes in.' : TOOLS.find(t => t[0] === 'raise')[2]); };
  const carveWord = (sound, t, d) => { hand.word = sound; wield('word'); home(t); say(Array.isArray(sound) ? `Tap where to carve “${sound.map(words.spell).join(' ')}”. ${words.tribe(t)[0].toUpperCase() + words.tribe(t).slice(1)} will read it as ${d}.` : `Tap where to carve “${words.spell(sound)}”. To ${words.tribe(t)} it means ${words.DOINGS[d].like}.`, true); };
  const quiet = () => { hand.letGo(); card.leave(); sheets.close(); };

  const starry = () => look.stars.show(sim.stars(which), sim.iron(which), sim.homes(which), sim.day(which));
  let resume = 0; /** Time slows down so you see how they take what you did, and then goes on as fast as before. */
/** After an act of yours days stop flying for a moment, and then go on. */
  const slows = () => { const flew = flying || resume > 0; if (flying) fly(false); if (flew) resume = performance.now() + 7000; };
  const fly = on => { flying = on; resume = 0; if (on) { pause(false); card.waits = false; } $('fly').setAttribute('aria-label', on ? 'Slower' : 'Faster'); $('fly').setAttribute('aria-pressed', on); };
  press('fly', () => { hand.letGo(); fly(!flying); if (flying) { left = today(); say('About a day a second.'); } else say(words.meanwhile(sim.tales(LIVE).filter(t => t.day >= left), today() - left)); }, false);
  const tell = () => { card.leave(); story(sim, which, today(), yours(), o => { if (o.who !== undefined) card.meet(o.who); else if (o.spot) look.goTo(o.spot.x, o.spot.z, 26); else home(o.tribe); }); }; press('state', tell, false); press('tale', tell, false);
  const pause = on => { paused = on; $('pause').innerHTML = on ? PLAY : PAUSE; $('pause').setAttribute('aria-pressed', on); $('pause').setAttribute('aria-label', on ? 'Let time go on' : 'Stop time'); }; pause(false);
  press('pause', () => { hand.letGo(); fly(false); pause(!paused); resume = 0; say(paused ? 'Time stands still. You can still look, praise, heal and carve.' : ''); if (!paused) idle(); }, false); addEventListener('keydown', e => { if (e.key === ' ' && !sheets.isOpen() && document.activeElement?.tagName !== 'BUTTON') { e.preventDefault(); $('pause').click(); } });
  press('compare', () => { learn('compare'); card.leave(); sheets.peoples(sim, which, Math.floor((sim.step(which) - 1) / DAY), home, carveWord, t => ideas(sim, which, t, today()), undefined, unlearn, whyHungry); idle(); }, false);

  /** Two who meet stand face to face, and a small sign says what one did to the other. */
  const dealt = new Map(); function strangers() {
    const now = performance.now(); for (const d of meetings(sim.deals(which), look.folk.all, dealt)) { bubbles.add(d.who, DEALS[d.deed], d.deed < 3); look.folk.faces(d.who, d.to?.id); strangers.on = [...strangers.on ?? [], { ...d, until: now + 2400 }]; }
    strangers.on = (strangers.on ?? []).filter(d => d.until > now); for (const d of strangers.on) if (!rites.now.has(d.who)) look.folk.rites = new Map([...look.folk.rites, [d.who, { moves: d.moves, left: 6 }]]);
  }
  const dark = new Dark({ button: $('sun'), veil: $('veil'), look, say, tales: () => sim.tales(LIVE).filter(t => t.what === 14), tell: all => { card.leave(); sound.play('moment'); sheets.meant(all); if (resume) resume = performance.now() + 1500; }, act: () => { sim.darken(); say(paused ? 'Time stands still. This happens as soon as you let it go on.' : 'The sun goes dark. Everybody looks up.'); sound.play('dark'); slows(); if (resume) resume = performance.now() + 60000; card.leave(); if (look.away < 40) look.closer = 46; keeping.save(); } }); $('sun').innerHTML = `${SUN}<span>Darken the sun</span>`;
  let moment = -1, told = '';
  const refresh = () => {
    const m = Math.floor((sim.step(which) - 1) / 120); if (m !== moment) { moment = m; look.animals.show(sim.beasts(which), sim.remains(which), which === REPLAY ? speed : flying ? FLY : 1); look.still = which === REPLAY ? speed > 8 : flying; look.burn(sim.fires(which), sim.hour(which)); look.works.show(sim.standing(which)); look.gifts.show(sim.gifts(which), w => sim.work(which, w), sim.step(which) / DAY); starry(); look.pantry.show(sim.stores(which), id => sim.keeps(which, id)); look.folk.clothes.show(sim.dressed(which), id => sim.wears(which, id)); }
    const day = sim.day(which); if (day !== seen) { seen = day; if (sim.shaped(which) !== form) { form = sim.shaped(which); look.shape(sim.land(which)); } look.country.show(sim.cover(which), sim.sky(which)); almanac(); }
    for (let i = look.stones.length; i < sim.things(which); i++) look.addStone(sim.shape(which, i));
    look.move(sim.poses(which)); const air = sim.flung(which); look.folk.air(air); look.animals.air(air); people();
  };
  /** People move ten times a second, so more often would show nothing new. */
  function people(now = performance.now()) { if (now < people.next) return; people.next = now + 90; look.folk.show(sim.folk(which), id => sim.holds(which, id)); needs.show(look.folk.all); }
  people.next = 0;
  const show = (w, same) => { which = w; if (!same) { hand.gift = null; if (hand.power === 'give') wield('hand'); } alarm.fill(-99); counts.homes = null; moment = -1; people.next = 0; quiet(); bubbles.clear(); needs.clear(); moments.clear(); across = undefined; dreams.clear(); places.clear(); rites.clear(); seen = sim.day(w); form = sim.shaped(w); look.show(sim.land(w), sim.cover(w), sim.sky(w)); refresh(); almanac(); counts(); told = lastSign(); const alive = sim.folk(w)[0]?.tribe ?? 0, h = sim.homes(w)[alive]; if (h && w === LIVE) { look.goTo(h[0], h[1], 34); look.aim.copy(look.focus); } };

  /** What they lived through while nobody watched. */
  const meantime = async () => { const days = away.due(); if (!days) return ''; say('Catching up with your land…', true); const text = await away.live(sim, days); away.note(); return text; };
  /** A land that came with the page, if one did. */
  const given = async () => { const e = document.getElementById('given'); return e ? new Uint8Array(await unpack(e.textContent)) : undefined; };
  /** Open the last land, or begin one. */
  async function wake() {
    mood.add('waking'); mood.remove('elsewhere', 'replay'); $('bar').hidden = true; stopped = true;
    const { land = await given(), before: old, looks } = await keeping.open(LOOKS); let drew; try { drew = JSON.parse(new TextDecoder().decode(looks)); } catch { /* nothing was named yet */ } before = old ?? null;
    const back = !!land && sim.open(land); let text = back ? `Welcome back. Your land is as you left it, with ${sim.folk(LIVE).length} people.${(n => n ? ` ${n} of them ${n > 1 ? 'are' : 'is'} failing.` : '')(sim.folk(LIVE).filter(p => !p.carried && p.strength < 0.6).length)}` : '';
    if (land && !back && await keeping.setAside(land)) text = 'aside';
    if (!back) sim.begin(newSeed());
    if (text === 'aside') { const now = sim.save(); text = `${[4, 5, 6, 7].some(i => land[i] !== now[i]) ? 'The rules of the world have changed since your last visit' : 'Your last land couldn’t be opened'}, so this is a new land. The old one is set aside.`; }
    // Made under other rules, so it could never be brought back from the menu.
    if (before) { const now = sim.save(); if ([4, 5, 6, 7].some(i => before[i] !== now[i])) { const old = before; before = null; await keeping.setBeforeAside(old); } }
    if (sim.holding()) sim.drop(); // the page was closed with something in the hand
    if (back) text = await meantime() || text; const pal = back ? follow.back() : (follow.clear(), ''); if (back) text += `${pal}${(open => open && ` ${open}`)(pending(sim, LIVE))}`;
    overwatch.begin(drew); settled = performance.now() + 9000; mood.remove('waking'); stopped = false; show(LIVE); const at = back && away.view(sim.seed()); if (at) { look.goTo(...at); look.aim.copy(look.focus); } if (text) say(text); else idle(); if (!sim.folk(LIVE).length) idle(); keeping.save();
  }
  press('here', wake);
  let kept = 0; setInterval(() => { const large = keeping.size > 1e6; // people remember a lot
    if (!stopped && !document.hidden) { away.note(); if (which === LIVE) away.keepView(sim.seed(), look.focus, look.away); }
    if (!stopped && !document.hidden && (!large || ++kept % (keeping.size > LARGE ? 10 : 4) === 0)) keeping.save(); }, 4000);
  addEventListener('visibilitychange', () => { if (document.hidden) { if (!stopped) { hand.letGo(); keeping.save(null, true); away.note(); } return; }
    if (stopped || which !== LIVE || paused || !away.due()) return;
    quiet(); stopped = true; mood.add('waking'); meantime().then(text => { mood.remove('waking'); stopped = false; show(LIVE, true); if (text) say(text); else idle(); keeping.save(); }, e => { console.error(e); stopped = broken = true; keeping.ready = false; mood.remove('waking'); mood.add('broken'); say('The world stopped by mistake.', true); }); });

  // A new land. Until you touch it, the same button brings the old one back, so a slip costs nothing.
  const untouched = () => before && sim.deeds(LIVE) === 0;
  async function fresh() {
    if (broken) { mood.add('waking'); sim = await openSimulator(code); broken = false; return wake(); }
    quiet();
    if (untouched()) { const now = sim.save(); if (!sim.open(before)) return say('The old land couldn’t be opened.'); before = null; keeping.swap(now); overwatch.begin(); show(LIVE); say(`Your old land is back.${follow.back()}`); }
    else { before = sim.save(); sim.begin(newSeed()); keeping.swap(before); overwatch.begin(); show(LIVE); follow.back(); say('A new land. The menu brings your old one back until you do something here.'); }
  }
  // Watching it again: the simulator starts over and is handed the same deeds. Nothing was filmed.
  function again() {
    quiet(); fly(false); chronicle.clear(); sim.replayBegin(); speed = Math.max(1, sim.step(LIVE) / RATE / 24); over = false; mood.add('replay'); $('bar').hidden = false;
    show(REPLAY); say(`From the first moment. This is not a film: the world lives it all again${sim.step(LIVE) > DAY * 20 ? ', so a long history takes minutes' : ''}.`, true);
  }
  $('fly').innerHTML = FAST; $('more').insertAdjacentHTML('afterbegin', MENU);
  press('more', () => { quiet(); if (broken) return fresh(); sheets.menu([['New under the sun', 'What they made that nobody foresaw, and who names it.', () => overwatch.list()], [sound.off ? 'Turn sound on' : 'Turn sound off', 'Sea, weather, birds, and what your hand does.', () => sound.toggle()], sim.homes(LIVE).length && !sim.folk(LIVE).length && ['What can come next', sim.wakes(LIVE) ? 'Nobody is left. Let new people wake here, or look back.' : 'Nobody is left. Look back, or go on to another land.', epitaph], ['Watch it all again', 'The whole history of your land, from its first moment.', calm(again)], which === LIVE && look.folk.all.length && (g => g && ['Those who are gone', 'How long they were a people, and what of them goes on in the others.', () => parting(sim, LIVE, g.tribe)])(gone(sim.tales(LIVE)).find(g => !look.folk.all.some(p => p.tribe === g.tribe))), [untouched() ? 'Bring my old land back' : 'New land', untouched() ? 'You have not touched this one yet.' : 'Another island with two new peoples. You can still go back until you touch it.', calm(fresh)]].filter(Boolean)); }, false);
  press('now', () => { mood.remove('replay'); $('bar').hidden = true; show(LIVE); idle(); });
  const finish = () => { over = true; const same = sim.digest(REPLAY) === sim.digest(LIVE); say(same ? 'It ended exactly as your land is now. Every stone and every person, to the last digit.' : 'It ended differently. That should never happen, so please tell Claude.', true); };

  let spots = []; /** Places a people loves or shuns, and what you did there. */
  const tellSpot = (p, x, y) => {
    const far = s => Math.hypot(s.x - p.x, s.z - p.z), hit = s => { const q = look.onScreen(s.x, look.marks.top(s), s.z); return p && far(s) < 2.2 || q && Math.hypot(q[0] - x, q[1] - y) < 26; }, near = spots.filter(s => s.sign && hit(s)).sort((a, b) => p ? far(a) - far(b) : 0); if (!near.length) { const made = p && look.works.at(p), heap = look.cairns.at(p, x, y); return heap ? say(aboutCairn(heap, sim.creeds(which), sim.step(which) / DAY)) : made ? say(made) : undefined; }
    // Each people once, with its nearest place. Two may see the same one differently.
    const all = near.filter((s, i) => near.findIndex(o => o.tribe === s.tribe) === i), lines = [true, false].map(good => { const own = all.filter(s => s.feels > 0 === good); if (!own.length) return ''; const n = today() - Math.floor(own[0].sign.step / DAY), who = words.list(own.map(s => words.tribe(s.tribe))); return `${who[0].toUpperCase()}${who.slice(1)} ${good ? 'like to be here' : 'shun this place'}: you ${words.past(own[0].sign)} here ${n < 1 ? 'today' : n === 1 ? 'yesterday' : `${n} days ago`}.`; });
    say(lines.filter(Boolean).join(' '));
  };
  /** When nobody is left, an account of the land and what can come next. It opens by itself once, and from the menu after that. */
  const epitaph = () => { fly(false); card.leave(); return ended(sim, LIVE, yours().filter(o => !o.quiet).map(o => o.text), { wake: sim.wakes(LIVE) && calm(wakeNew), again: calm(again), fresh: calm(fresh), story: tell, old: untouched() }); };
  const wakeNew = () => { const had = sim.homes(LIVE).length; sim.wake(); if (!sim.folk(LIVE).length) return idle(); pause(false); learnt.meet = 0; refresh(); counts(); home(had); say(`${words.tribe(had).replace('the', 'The')} and ${words.tribe(had + 1)} woke up. They know nothing of those before them.`, true); sound.play('moment'); keeping.save(); };
  const whyHungry = (t, back) => fed(sim, which, t, unlearn, back);
  /** A people forgets what it thinks you want of a doing. */
  const unlearn = (t, d) => { sim.forget(t, d); sound.play('tap'); keeping.save(); say(`${words.tribe(t).replace('the', 'The')} no longer care what you think of ${words.DOINGS[d].like.replace(/^(a|an) /, '')}. What they like or dread of their own stays.`); };
  /** How many people there are. A tap goes to them. */
  function counts() {
    const all = look.folk.all, homes = sim.homes(which), many = homes.map((_, t) => all.filter(p => p.tribe === t).length), poor = winter.danger(sim, which), key = `${many}|${poor}`;
    if (key !== counts.key) { counts.key = key; if (homes.length && !all.length && which === LIVE) { idle(); epitaph(); rest = performance.now() + 1500; } $('tribes').replaceChildren(...many.map(String).map((n, t) => { const b = document.createElement('button'), dot = document.createElement('span'); dot.className = 'dot'; dot.style.background = words.COLOURS[t]; if (beyond(homes[t])) { dot.classList.add('over'); b.title = 'They live across the water'; } b.append(dot, `${words.tribe(t).slice(4)} ${n === '0' ? 'gone' : n}`); b.hidden = homes.length > 2 && n === '0'; b.classList.toggle('danger', poor.includes(t)); b.setAttribute('aria-label', `Go to ${words.tribe(t)}, ${n} ${n === '1' ? 'person' : 'people'}${poor.includes(t) ? ', in danger this winter' : ''}`); b.onclick = () => n === '0' && parting(sim, which, t) || home(t); return b; })); }
    // A people that moves takes your eyes along, if they were on its home.
    homes.forEach((h, t) => { const was = counts.homes?.[t]; if (was && which === LIVE && Math.hypot(h[0] - was[0], h[1] - was[1]) > 3 && Math.hypot(look.focus.x - was[0], look.focus.z - was[1]) < 9 && !hand.holding && look.folk.chosen === null && all.some(p => p.tribe === t)) look.goTo(h[0], h[1], look.away); }); counts.homes = homes;
    look.folk.keep(homes.map((h, t) => !many[t] ? [1e9, 1e9] : h), (t, d) => sim.best(which, t, d));
    look.marks.carved(sim.carvings(which), w => sim.work(which, w)); look.marks.words(sim.carvedWords(which), words.spell); almanac(); danger(); const acts = sim.signs(which); needs.watch(all, homes, acts, sim.tales(which), sim.step(which) / DAY); spots = homes.flatMap((_, t) => many[t] ? sim.spots(which, t).map(s => ({ ...s, tribe: t, sign: behind(acts, all, t, s) })) : []); look.marks.spots(spots); look.standards.show(homes, homes.map((_, t) => many[t] ? sim.tribe(which, t) : null), sim.step(which) / DAY, (t, d) => tradition(sim.tribe(which, t), all, d, sim.step(which) / DAY)); look.works.watch(sim.standing(which), t => many[t] > 0, (t, d) => sim.tribe(which, t)?.yours[d] > 0.12, sim.step(which) / DAY); places.watch(sim.standing(which), homes, many, sim.step(which) / DAY); look.middens.show(sim.heaps(which)); look.cairns.show(sim.cairns(which)); look.cairns.names(sim.creeds(which)); look.ties.show(homes, [...many.keys()].filter(t => many[t]), (a, b) => sim.between(which, a, b)); if (which === LIVE && !learnt.ties && !flying && look.ties.lines.some(l => l.size > 0.15)) { learn('ties'); say('The dots between two homes show what goes from one people to the other: gold is given, red is taken. Tap them to read more.'); }
  }
  /** While days fly past, a people that is dying brings them to a halt, so nobody is lost before you can look. */
  const alarm = [-99, -99, -99, -99];
  /** What of their way of eating goes back to you. It says what is so, not that it is why they starve. */
  const yoursToo = t => { const all = sim.tribe(LIVE, t); if (!all) return ''; const top = [2, 3, 4, 5, 6, 7].sort((a, b) => all.spent[b] - all.spent[a])[0], off = [2, 3, 4, 5, 6].filter(d => d !== top && all.yours[d] < -0.1).sort((a, b) => all.yours[a] - all.yours[b])[0]; return off !== undefined ? ` You once put them off ${words.DOINGS[off].like}.` : all.yours[top] > 0.12 ? ` They keep to ${words.DOINGS[top].like}, and they like it because of you.` : ''; };
  function danger() {
    if (!flying || which !== LIVE) return; const all = look.folk.all;
    for (const t of sim.homes(LIVE).keys()) { const own = all.filter(p => p.tribe === t), weak = own.filter(p => p.strength < 0.6), lost = sim.tales(LIVE).filter(o => o.what === 1 && o.tribe === t && o.with < 3 && !o.god && o.day > today() - 2).length; if (!own.length || lost < 2 && (weak.length < 3 || weak.length * 2 < own.length) || seen - alarm[t] < 20) continue; alarm[t] = seen; const n = [0, 1, 2].map(k => (weak.length ? weak : own).reduce((s, p) => s + p.wants[k], 0)), worst = n.indexOf(Math.max(...n)); fly(false); home(t); say(`${words.tribe(t).replace('the', 'The')} are dying of ${['thirst', 'hunger', 'cold'][worst]}, so time slows down for a moment. You could heal them, make rain or let plants grow.${worst === 1 ? yoursToo(t) : ''}`); if (worst === 1) { const b = Object.assign(document.createElement('button'), { className: 'word', textContent: 'Why?' }); b.onclick = () => whyHungry(t); $('say').append(' ', b); } resume = performance.now() + 15000; return; }
  }
  /** Every throw and every stone gets an answer, also when nobody saw it. */
  function answer() {
    if (fell && performance.now() > fell.at) { const m = look.stones[fell.stone]?.position; fell = null; if (m) say(look.height(m.x, m.z) < 0 ? 'The stone lies in the sea.' : 'The stone lies still. Nobody made anything of it.'); }
    if (thrown?.person !== undefined && !hand.holding && !look.folk.flung.has(thrown.person)) { const p = look.folk.all.find(q => q.id === thrown.person); thrown = null; if (p) say(`${words.name(p.id)} is ${p.strength < 0.7 ? 'hurt' : look.height(p.x, p.z) < 0 ? 'in the water' : 'back on their feet'}, and ${words.trust(p.trust)}.`); }
  }
  /** While your land is lived again, its big events are told as they come. */
  const chronicle = new Chronicle(); function caption() { const text = chronicle.next(sim.tales(REPLAY), work => sim.line(REPLAY, work), performance.now()); if (!text) return; say(text, true);
    // Look where it happened: at whoever did it if they are still there, and at the home of their people if not.
    const { who, tribe } = chronicle.told, p = look.folk.all.find(p => p.id === who), h = sim.homes(REPLAY)[tribe]; if (p) look.goTo(p.x, p.z, 26); else if (h) look.goTo(h[0], h[1], 30); }
  /** Tell what everybody made of your last act, as soon as somebody saw it. */
  // While time stands still, several acts carry the same moment, so the place tells them apart, and the last of two alike counts.
  const signKey = s => `${s.step}|${s.act}|${s.on}|${s.x}|${s.z}`, lastSign = () => { const s = sim.signs(which).at(-1); return s ? signKey(s) : ''; };
  function signs() {
    const all = sim.signs(which), from = all.findLastIndex(s => signKey(s) === told), fresh = all.slice(from + 1).filter(s => s.act > 1); if (!all.length) return; told = signKey(all.at(-1)); if (which !== LIVE) return;
    for (const s of fresh) { bubbles.sign(s); if (s.act === 5) sound.play('death'); else if (s.act === 4) sound.play('ouch'); const text = words.sign(s); if (!text) continue; if (hand.holding) later = text; else { say(text); fell = null; if (thrown?.person === s.on) thrown = null; } }
    answer();
  }

  let then = performance.now(), owed = 0;
  function pass(dt) {
    if (!over || which === LIVE) owed += dt * RATE * (which === REPLAY ? speed : flying ? FLY : 1);
    let steps = Math.floor(owed); owed -= steps;
    const until = performance.now() + (which === REPLAY ? 24 : 12); // never let the world freeze the screen; a slow phone just runs slower
    while (steps > 0) {
      const some = Math.min(steps, Math.min(60, Math.max(1, Math.ceil((which === REPLAY ? speed : flying ? FLY : 1) / 4)))); steps -= some;
      if (which === LIVE) sim.pass(some); else if (!sim.replayPass(some)) { refresh(); finish(); owed = 0; break; }
      refresh(); if (performance.now() > until) { owed = 0; break; }
    }
  }
  function frame(now) {
    requestAnimationFrame(frame);
    const dt = Math.min(0.1, (now - then) / 1000); then = now; const reading = (sheets.isOpen() || card.waits || paused) && which === LIVE;
    if (!stopped && !reading) try { pass(dt); } catch (e) {
      console.error(e); hand.holding = null; quiet(); stopped = broken = true; keeping.ready = false; mood.remove('replay'); $('bar').hidden = true; mood.add('broken'); return say('The world stopped by mistake.', true);
    }
    if (!broken) mood.remove('broken');
    if (reading && !stopped) people(); // whoever is healed while time stands still gets up at once
    look.draw(over && which === REPLAY ? 1 : owed, dt, which === LIVE ? hand.holding?.target.stone ?? null : null); bubbles.draw(dt); follow.draw(); needs.draw(id => bubbles.all.some(b => b.who === id)); hand.draw(dt, { shows: !stopped && which === LIVE });
    if (now > hush && !stopped) { hush = Infinity; idle(); }
    if (resume && now > resume && !hand.holding && look.folk.chosen === null && !sheets.isOpen()) { resume = 0; if (!paused && !stopped && which === LIVE) fly(true); }
    if (now > age && !broken && !stopped) {
      age = now + 200; overwatch.watch(now > settled && !paused && !hand.holding && !sheets.isOpen() && look.folk.chosen === null && !mind.open, now); card.show(); follow.watch(); if (mind.open && card.id !== mind.who) card.id === null ? mind.close() : (card.waits = false, mind.look(card.id)); mind.show(); dreams.watch(sim, which, sim.step(which) / DAY); rites.watch(sim, which, look.folk.all, sim.step(which) / DAY); look.folk.rites = rites.now; look.folk.voices = new Set(sim.voices(which).map(v => v.who)); if (!flying) strangers(); dark.watch(sim.omen(which), which === LIVE); if (sim.gazing(which)) look.folk.rites = new Map(look.folk.all.filter(p => !p.carried).map(p => [p.id, { moves: [0, 0, 0], left: 6 }])); if (!flying) for (const r of rites.begun) bubbles.add(r.who, LACKS[r.lack]); signs(); if (!flying && which === LIVE && look.away < 60) bubbles.read(sim.readings(which)), bubbles.call([...sim.shouts(which), ...sim.calls(which)], words.spell, sound, look.folk.chosen), bubbles.pairs(sim.pairsRead(which), r => say(`${words.name(r.who)} reads “${words.spell(r.sound)} ${words.spell(r.then)}” ${r.took < 0 ? 'and has no idea what it is' : `and takes it for ${words.thing(r.took)}${r.went ? ', and goes there' : ''}`}.`)); const s = sim.sky(which); sound.air({ rain: s.rain, wind: Math.hypot(s.windX, s.windZ), light: look.day.light, fires: look.blaze.all.length, near: Math.max(0, Math.min(1, (45 - look.away) / 30)) }); if (++beat % 5 === 0) { counts(); if (which === REPLAY) caption(); if (which === LIVE && !reading) moments.look(sim, which, look.folk, mood.contains('meet') || !!hand.holding, flying); }
      if (which === REPLAY) $('fill').style.width = `${sim.step(REPLAY) / Math.max(1, sim.step(LIVE)) * 100}%`;
    }
  }
  // For checks from outside: what is on the screen, without looking at it.
  window.land = { overwatch, knownFor, get followed() { return follow.now?.id ?? null; }, meet: id => { look.goTo(look.folk.all.find(p => p.id === id).x, look.folk.all.find(p => p.id === id).z, 26); card.meet(id); }, deals: () => sim.deals(which), get stores() { return look.pantry.all.map(s => look.onScreen(s.x, Math.max(0, look.height(s.x, s.z)), s.z)); }, get stones() { return sim.things(which); }, get deeds() { return sim.deeds(LIVE); }, get untouched() { return !!untouched(); }, where: id => { const h = look.folk.head(id); return h && look.onScreen(...h); }, carve: (x, y) => { hand.word = 7; wield('word'); hand.on.power('word', null, look.ground(x, y)); }, get carved() { return sim.carvedWords(LIVE).length; }, get people() { return look.folk.all.map(p => p.id); }, get step() { return sim.step(which); } };
  await wake(); requestAnimationFrame(frame);
}

start().catch(e => { console.error(e); say('The land didn’t wake up. Reload the page to try again.', true); });
