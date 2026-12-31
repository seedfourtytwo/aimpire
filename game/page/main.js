// The page: time, saving, and passing on what your hand did. The world itself is in the simulator.
import { openSimulator, LIVE, REPLAY, STEPS_PER_SECOND as RATE } from './world.js';
import { Keeping } from './keeping.js';
import { Look } from './look.js';
import { Hand } from './hand.js';
import { Moments } from './moments.js';
import { Bubbles } from './bubbles.js';
import { Card } from './card.js';
import { Sound } from './sound.js';
import { POWERS } from './icons.js';
import * as sheets from './sheets.js';
import * as words from './words.js';

const $ = id => document.getElementById(id), mood = document.body.classList, newSeed = () => crypto.getRandomValues(new Uint32Array(1))[0];
const write = id => text => { if ($(id).textContent !== text) $(id).textContent = text; };
let hush = 0; /** One line above the tools. It goes away by itself unless it has to stay. */
const say = (text, stay = false) => { write('say')(text); hush = stay ? Infinity : performance.now() + 4500 + text.length * 45; };

// What you are told at the start, one thing at a time. Each goes once you have done it.
const FIRST = [
  ['meet', 'Two peoples just woke up on this island. They know nothing. Tap somebody to look into their head.'],
  ['touch', 'Praise what they tried, and they will build on it. Scold it, and they will leave it.'],
  ['take', 'Drag somebody to pick them up. Whoever sees it will wonder what it meant.'],
  ['compare', 'Now and then, compare the two peoples. What you teach makes them grow apart.'],
];
const TOOLS = [
  ['hand', 'Hand', 'Drag people, animals and stones. Let go while moving to throw.'],
  ['heal', 'Heal', 'Tap somebody to make them well.'],
  ['rain', 'Rain', 'Tap where it should rain. It feeds the ground and puts out fires.'],
  ['grow', 'Grow', 'Tap where plants should spring up.'],
  ['bolt', 'Lightning', 'Tap where lightning should strike. It burns, and it can kill.'],
  ['stone', 'Stone', 'Tap where a stone should fall. Mind who stands there.'],
];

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
  const hint = () => FIRST.find(([k]) => !learnt[k])?.[1];
  // The first one stays until it is done. The others go after a while and come back later.
  const hinted = {}, idle = () => { const h = which === LIVE && !stopped && hint(), now = performance.now(); if (h && (!learnt.meet || !(now - hinted[h] < 60000))) { hinted[h] ??= now; if (now - hinted[h] > 60000) hinted[h] = now; say(h, !learnt.meet); } else write('say')(''); };

  // What the days bring.
  let seen = -1, form = -1, flying = false;
  const DAY = 240 * RATE, FLY = 240; // a day a second, if the device keeps up
  const SEASONS = ['spring', 'summer', 'autumn', 'winter'];
  const NEWS = { storm: 'A storm', flood: 'A flood', drought: 'A drought', wildfire: 'A wildfire', slide: 'Hillsides slid down', frost: 'Deep snow and hard frost', quake: 'The ground shook', lava: 'Lava runs from the mountain' };
  function almanac() {
    const s = sim.sky(which), hour = sim.hour(which), wet = look.heaven.showers.length ? 'your rain' : s.rain > 0.02 ? (s.heat < 1 ? 'snow' : s.rain > 0.12 ? 'heavy rain' : 'rain') : s.cloud > 0.6 ? 'clouds' : hour.light < 0.35 ? 'clear night' : 'sun', wind = Math.hypot(s.windX, s.windZ), d = seen % s.year;
    write('date')(`Year ${Math.floor(seen / s.year) + 1 - 2}, ${SEASONS[Math.floor((d + s.year / 24) / s.year * 4) % 4]}`);
    const n = sim.news(which).findLast(n => seen - n.day < 2 && NEWS[n.what]); write('day')(`${Math.round(hour.heat)}°, ${n ? NEWS[n.what].toLowerCase() : `${wet}${wind > 1.35 ? ', strong wind' : ''}`}`);
  }

  const sound = new Sound(), bubbles = new Bubbles($('over'), look), moments = new Moments(m => { sound.play('tap'); if (m.who !== undefined) card.meet(m.who); else home(m.tribe); });
  const card = new Card({ look, sim: () => sim, which: () => which, say, learn, idle, changed: () => keeping.save(), today: () => Math.floor((sim.step(which) - 1) / DAY), press, sound });
  look.heard = (what, force) => sound.play(what, 0.3 + force); moments.shown = () => sound.play('moment');
  const home = t => { const h = sim.homes(which)[t]; if (h) { card.leave(); look.goTo(h[0], h[1], 30); } };

  // Your hand and its powers.
  const hand = new Hand($('view'), look, {
    sim: () => sim, can: () => !stopped && which === LIVE,
    on: {
      tap: t => { if (stopped) return; if (t?.person !== undefined) return card.meet(t.person); const c = t?.stone !== undefined && sim.carvings(which).find(q => q.stone === t.stone); card.leave(); if (c) { sheets.family(sim, which, c.work, Math.floor((sim.step(which) - 1) / DAY)); } },
      take: t => { sound.play('take'); card.leave(); fly(false); learn('take'); say(t.person !== undefined ? `${words.name(t.person)} is in your hand. Set them down gently, or let go while moving to throw.` : 'Let go while moving to throw.', true); },
      drop: () => { sound.play('throw'); keeping.save(); idle(); },
      power: (name, t, p) => {
        if (name === 'heal') { if (t?.person === undefined) return say('Tap somebody to heal them.'); sim.heal(t.person); look.folk.touch(t.person, true); sound.play('heal'); }
        else if (name === 'word') { if (!p) return; sim.carveWord([p.x, p.z], hand.word); sound.play('carve'); say(`“${words.spell(hand.word)}” is carved here. Whoever knows the word may take it as a hint.`); wield('hand'); }
        else if (p && name === 'stone') { if (sim.things(LIVE) >= 300) return say('The land is full: 300 stones is the most it holds.'); const r = look.half - 1.5; if (Math.abs(p.x) > r || Math.abs(p.z) > r) return; sim.stone([p.x, Math.max(0, p.y) + 14, p.z]); }
        else if (p && WEATHER[name]) { const at = [p.x, p.z].map(v => Math.max(1.5 - look.half, Math.min(look.half - 1.5, v))); sim[name](at); look.heaven[WEATHER[name]](...at); sound.play(WEATHER[name] === 'grove' ? 'grow' : WEATHER[name]); look.country.show(sim.cover(LIVE), sim.sky(LIVE)); }
        else return; fly(false); keeping.save();
      },
    },
  });
  const wield = name => { hand.power = name; for (const b of $('tools').children) b.setAttribute('aria-pressed', b.dataset.power === name); };
  $('tools').replaceChildren(...TOOLS.map(([name, label, about]) => { const b = document.createElement('button'); b.innerHTML = POWERS[name]; b.append(label); b.dataset.power = name; b.onclick = () => { wield(name); say(about); }; return b; })); wield('hand');
  const carveWord = (sound, t, d) => { hand.word = sound; wield('word'); home(t); say(`Tap where to carve “${words.spell(sound)}”. To ${words.tribe(t)} it means ${words.DOINGS[d].like}.`, true); };
  const quiet = () => { hand.letGo(); card.leave(); sheets.close(); };

  const fly = on => { flying = on; write('fly')(on ? 'Slower' : 'Faster'); $('fly').setAttribute('aria-pressed', on); };
  press('fly', () => { hand.letGo(); fly(!flying); if (flying) say('About a day a second.'); }, false);
  press('compare', () => { learn('compare'); card.leave(); sheets.peoples(sim, which, Math.floor((sim.step(which) - 1) / DAY), home, carveWord); idle(); }, false);

  let moment = -1, told = '';
  const refresh = () => {
    const m = Math.floor((sim.step(which) - 1) / 120); if (m !== moment) { moment = m; look.animals.show(sim.beasts(which), sim.remains(which), which === REPLAY ? speed : flying ? FLY : 1); look.still = which === REPLAY ? speed > 8 : flying; look.burn(sim.fires(which), sim.hour(which)); look.works.show(sim.standing(which), sim.homes(which)); look.folk.clothes.show(sim.dressed(which), id => sim.wears(which, id)); }
    const day = sim.day(which); if (day !== seen) { seen = day; if (sim.shaped(which) !== form) { form = sim.shaped(which); look.shape(sim.land(which)); } look.country.show(sim.cover(which), sim.sky(which)); almanac(); }
    for (let i = look.stones.length; i < sim.things(which); i++) look.addStone(sim.shape(which, i));
    look.move(sim.poses(which)); const air = sim.flung(which); look.folk.air(air); look.animals.air(air); people();
  };
  /** People move ten times a second, so more often would show nothing new. */
  function people(now = performance.now()) { if (now < people.next) return; people.next = now + 90; look.folk.show(sim.folk(which), id => sim.holds(which, id)); }
  people.next = 0;
  const show = w => { which = w; moment = -1; people.next = 0; quiet(); bubbles.clear(); moments.clear(); seen = sim.day(w); form = sim.shaped(w); look.show(sim.land(w), sim.cover(w), sim.sky(w)); refresh(); almanac(); counts(); told = lastSign(); const alive = sim.folk(w)[0]?.tribe ?? 0, h = sim.homes(w)[alive]; if (h && w === LIVE) { look.goTo(h[0], h[1], 34); look.aim.copy(look.focus); } };

  /** Open the last land, or begin one. */
  async function wake() {
    mood.add('waking'); mood.remove('elsewhere', 'replay'); $('bar').hidden = true; stopped = true;
    const { land, before: old } = await keeping.open(); before = old ?? null;
    const back = !!land && sim.open(land); let text = back ? 'Welcome back. Your land is as you left it.' : '';
    if (land && !back && await keeping.setAside(land)) text = 'The rules of the world have changed since your last visit, so this is a new land. The old one is set aside.';
    if (!back) sim.begin(newSeed());
    // Made under other rules, so it could never be brought back from the menu.
    if (before) { const now = sim.save(); if ([4, 5, 6, 7].some(i => before[i] !== now[i])) { const old = before; before = null; await keeping.setBeforeAside(old); } }
    if (sim.holding()) sim.drop(); // the page was closed with something in the hand
    mood.remove('waking'); stopped = false; show(LIVE); if (text) say(text); else idle(); keeping.save();
  }
  press('here', wake);
  let kept = 0; setInterval(() => { const large = keeping.size > 1e6; // people remember a lot
    if (!stopped && !document.hidden && (!large || ++kept % 4 === 0)) keeping.save(); }, 4000);
  addEventListener('visibilitychange', () => { if (document.hidden && !stopped) { hand.letGo(); keeping.save(); } });

  // A new land. Until you touch it, the same button brings the old one back, so a slip costs nothing.
  const untouched = () => before && sim.deeds(LIVE) === 0;
  async function fresh() {
    if (broken) { mood.add('waking'); sim = await openSimulator(code); broken = false; return wake(); }
    quiet();
    if (untouched()) { const now = sim.save(); if (!sim.open(before)) return say('The old land couldn’t be opened.'); before = null; keeping.swap(now); show(LIVE); say('Your old land is back.'); }
    else { before = sim.save(); sim.begin(newSeed()); keeping.swap(before); show(LIVE); say('A new land. The menu brings your old one back until you do something here.'); }
  }
  // Watching it again: the simulator starts over and is handed the same deeds. Nothing was filmed.
  function again() {
    quiet(); fly(false); sim.replayBegin(); speed = Math.max(1, sim.step(LIVE) / RATE / 24); over = false; mood.add('replay'); $('bar').hidden = false;
    show(REPLAY); say(`From the first moment. This is not a film: the world lives it all again${sim.step(LIVE) > DAY * 20 ? ', so a long history takes minutes' : ''}.`, true);
  }
  press('more', () => { quiet(); if (broken) return fresh(); sheets.menu([[sound.off ? 'Turn sound on' : 'Turn sound off', 'Sea, weather, birds, and what your hand does.', () => sound.toggle()], ['Watch it all again', 'The whole history of your land, from its first moment.', calm(again)], [untouched() ? 'Bring my old land back' : 'New land', untouched() ? 'You have not touched this one yet.' : 'Another island with two new peoples. You can still go back until you touch it.', calm(fresh)]]); }, false);
  press('now', () => { mood.remove('replay'); $('bar').hidden = true; show(LIVE); idle(); });
  const finish = () => { over = true; const same = sim.digest(REPLAY) === sim.digest(LIVE); say(same ? 'It ended exactly as your land is now. Every stone and every person, to the last digit.' : 'It ended differently. That should never happen, so please tell Claude.', true); };

  /** How many people there are. A tap goes to them. */
  function counts() {
    const all = look.folk.all, homes = sim.homes(which), key = homes.map((_, t) => all.filter(p => p.tribe === t).length).join();
    if (key !== counts.key) { counts.key = key; if (homes.length && !all.length && which === LIVE) say('Nobody is left on this land. Begin a new one from the menu, or watch it all again.', true); $('tribes').replaceChildren(...key.split(',').map((n, t) => { const b = document.createElement('button'), dot = document.createElement('span'); dot.className = 'dot'; dot.style.background = ['#d2553f', '#4a68c4'][t]; b.append(dot, `${words.tribe(t)[4]}${words.tribe(t).slice(5)} ${n === '0' ? 'gone' : n}`); b.setAttribute('aria-label', `Go to ${words.tribe(t)}, ${n} people`); b.onclick = () => home(t); return b; })); }
    look.folk.keep(homes.map((h, t) => key.split(',')[t] === '0' ? [1e9, 1e9] : h), (t, d) => sim.best(which, t, d));
    look.marks.carved(sim.carvings(which), w => sim.work(which, w)); look.marks.words(sim.carvedWords(which), words.spell); almanac(); danger(); look.marks.spots(homes.flatMap((_, t) => sim.spots(which, t)));
  }
  /** While days fly past, a people that is dying brings them to a halt, so nobody is lost before you can look. */
  const alarm = [-99, -99];
  function danger() {
    if (!flying || which !== LIVE) return; const all = look.folk.all;
    for (const t of [0, 1]) { const own = all.filter(p => p.tribe === t), weak = own.filter(p => p.strength < 0.6); if (weak.length < 3 || weak.length * 2 < own.length || seen - alarm[t] < 6) continue; alarm[t] = seen; const n = [0, 1, 2].map(k => weak.reduce((s, p) => s + p.wants[k], 0)), worst = n.indexOf(Math.max(...n)); fly(false); home(t); say(`${words.tribe(t).replace('the', 'The')} are dying of ${['thirst', 'hunger', 'cold'][worst]}, so time slows down. You could heal them, make rain or let plants grow.`); return; }
  }
  /** Tell what everybody made of your last act, as soon as somebody saw it. */
  const signKey = s => `${s.step}|${s.act}|${s.on}`, lastSign = () => { const s = sim.signs(which).at(-1); return s ? signKey(s) : ''; };
  function signs() {
    const all = sim.signs(which), from = all.findIndex(s => signKey(s) === told), fresh = all.slice(from + 1).filter(s => s.act > 1); if (!all.length) return; told = signKey(all.at(-1)); if (which !== LIVE) return;
    for (const s of fresh) { bubbles.sign(s); if (s.act === 5) sound.play('death'); else if (s.act === 4) sound.play('ouch'); const text = words.sign(s); if (text && !hand.holding) say(text); }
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
    const dt = Math.min(0.1, (now - then) / 1000); then = now; const reading = sheets.isOpen() && which === LIVE;
    if (!stopped && !reading) try { pass(dt); } catch (e) {
      console.error(e); hand.holding = null; quiet(); stopped = broken = true; keeping.ready = false; mood.remove('replay'); $('bar').hidden = true; write('more')('Go on from the last save'); return say('The world stopped by mistake.', true);
    }
    if (!broken) write('more')('Menu');
    look.draw(over && which === REPLAY ? 1 : owed, dt, which === LIVE ? hand.holding?.target.stone ?? null : null); bubbles.draw(dt); hand.draw(dt, { shows: !stopped && which === LIVE });
    if (now > hush && !stopped) { hush = Infinity; idle(); }
    if (now > age && !broken && !stopped) {
      age = now + 200; card.show(); signs(); if (!flying && which === LIVE && look.away < 60) bubbles.call(sim.calls(which), words.spell, sound, look.folk.chosen); const s = sim.sky(which); sound.air({ rain: s.rain, wind: Math.hypot(s.windX, s.windZ), light: look.day.light, fires: look.blaze.all.length, near: Math.max(0, Math.min(1, (45 - look.away) / 30)) }); if (++beat % 5 === 0) { counts(); if (which === LIVE && !reading) moments.look(sim, which, look.folk, mood.contains('meet') || !!hand.holding, flying); }
      if (which === REPLAY) $('fill').style.width = `${sim.step(REPLAY) / Math.max(1, sim.step(LIVE)) * 100}%`;
    }
  }
  // For checks from outside: what is on the screen, without looking at it.
  window.land = { get stones() { return sim.things(which); }, get deeds() { return sim.deeds(LIVE); }, get untouched() { return !!untouched(); }, where: id => { const h = look.folk.head(id); return h && look.onScreen(...h); }, carve: (x, y) => { hand.word = 7; wield('word'); hand.on.power('word', null, look.ground(x, y)); }, get carved() { return sim.carvedWords(LIVE).length; }, get people() { return look.folk.all.map(p => p.id); }, get step() { return sim.step(which); } };
  await wake(); requestAnimationFrame(frame);
}

start().catch(e => { console.error(e); say('The land didn’t wake up. Reload the page to try again.', true); });
