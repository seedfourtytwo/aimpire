// The page: time, your hand, new lands, and watching it again.
import { openSimulator, LIVE, REPLAY, STEPS_PER_SECOND as RATE } from './world.js';
import { Keeping } from './keeping.js';
import { Look } from './look.js';
import { picture } from './folk.js';
import * as words from './words.js';

const $ = id => document.getElementById(id), HINT = 'Tap somebody to see what they do and why.';
const write = id => text => { if ($(id).textContent !== text) $(id).textContent = text; }, say = write('say'), mood = document.body.classList;
const newSeed = () => crypto.getRandomValues(new Uint32Array(1))[0];

async function unpack(text) {
  const packed = Uint8Array.from(atob(text.trim()), c => c.charCodeAt(0));
  return new Response(new Blob([packed]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
}

async function start() {
  const code = await unpack($('sim').textContent); let sim = await openSimulator(code), look;
  try { look = new Look($('view')); } catch (e) { console.error(e); return say('This land needs 3D graphics, and this browser didn’t start them. Try the link in Chrome.'); }

  let which = LIVE, speed = 1, over = false, stopped = true, broken = false, before = null, age = 0, age2 = 0;
  const keeping = new Keeping({ bytes: () => sim.save(), warn: write('warn'), lost: () => { letGo(); leave(); stopped = true; mood.add('elsewhere'); mood.remove('replay'); $('bar').hidden = true; say('Your land is open in another tab.'); } });

  // Buttons appear where others just were, so a second tap could hit something never meant. After a press that
  // changes the buttons, all of them rest until no tap has come for a moment.
  let rest = 0;
  const press = (id, work, changes = true) => { $(id).onclick = () => { const now = performance.now(), early = now < rest; if (early || changes) rest = now + 600; if (!early && !mood.contains('waking')) { work(); if (changes) requestAnimationFrame(() => { rest = Math.max(rest, performance.now() + 600); }); } }; };

  // What the days bring, in words.
  let seen = -1, form = -1, flying = false;
  const DAY = 240 * RATE, FLY = 240; // a day a second, if the device keeps up
  const SEASONS = ['spring', 'summer', 'autumn', 'winter'], share = v => `${Math.max(1, Math.round(v * 100))}% of the land`;
  const TOLD = { storm: () => 'A storm', flood: n => `A flood covers ${share(n.size)}`, drought: n => `Drought: ${share(n.size)} is dry`, wildfire: n => `A wildfire burnt ${share(n.size)}`, slide: () => 'Hillsides slid down', frost: () => 'Deep snow and hard frost', quake: () => 'The ground shook', lava: () => 'Lava runs from the mountain' };
  const date = (day, year) => { const d = day % year; return `Year ${Math.floor(day / year) + 1}, ${SEASONS[Math.floor((d + year / 24) / year * 4) % 4]}`; };
  function almanac() {
    const s = sim.sky(which), wet = s.rain > 0.02 ? (s.heat < 1 ? 'snow' : s.rain > 0.12 ? 'heavy rain' : 'rain') : s.cloud > 0.6 ? 'clouds' : 'sun', wind = Math.hypot(s.windX, s.windZ);
    write('day')(`${date(seen, s.year)}: ${Math.round(s.heat)}°, ${wet}${wind > 1.35 ? ', strong wind' : ''}`);
    tell();
  }
  /** What the weather did and what happened to people, newest first. A name of somebody alive takes you there. */
  function tell() {
    const first = seen - Math.floor(Math.max(0, sim.step(which) - 1) / DAY), all = [...sim.news(which).map(n => ({ day: n.day, text: TOLD[n.what](n) })), ...sim.tales(which).map(t => ({ day: first + t.day, text: words.tale(t), who: t.what < 3 && look.folk.places.has(t.who) ? t.who : null }))];
    const told = all.filter(n => seen - n.day < 60).sort((a, b) => a.day - b.day).slice(-3).reverse().map(n => ({ ...n, text: `${n.text}, ${seen === n.day ? 'today' : `${seen - n.day} day${seen - n.day > 1 ? 's' : ''} ago`}` })), key = told.map(n => n.text + n.who).join('|');
    if (key === tell.key) return; tell.key = key;
    $('news').replaceChildren(...told.map(n => { const li = document.createElement('li'); if (n.who === null || n.who === undefined) li.textContent = n.text; else { const b = document.createElement('button'); b.textContent = n.text; b.onclick = () => { if (look.folk.places.has(n.who)) meet(n.who); }; li.append(b); } return li; }));
  }

  // The one you look at.
  let shown = '';
  function meet(id) { look.folk.chosen = id; shown = ''; if (look.away > 34) look.closer = 26; look.over = Math.max(look.tilt, 0.85); mood.add('meet'); $('card').hidden = false; say(''); card(); }
  function leave(why = HINT) { if (look.folk.chosen === null) return; look.folk.chosen = null; look.closer = 78; mood.remove('meet'); $('card').hidden = true; say(why); }
  function card() {
    const id = look.folk.chosen; if (id === null) return; const p = look.folk.all.find(q => q.id === id);
    if (!p) { const t = sim.tales(which).find(q => q.what === 1 && q.who === id); return leave(t ? `${words.tale(t)}.` : HINT); }
    const w = sim.why(which, id), [tried, because = '', still = ''] = words.last(w), lack = ['thirsty', 'hungry', 'cold'].filter((_, i) => p.wants[i] > 0.7).join(' and ');
    write('who')(`${words.name(id)} of ${words.tribe(p.tribe)}`); write('doing')(`${words.doing(p)}${lack ? ` Very ${lack}.` : ''}${p.strength < 0.5 ? ' Close to death.' : ''}`); write('tried')(p.carried ? p.age ? `${p.age} day${p.age > 1 ? 's' : ''} old.` : 'Born today.' : `Last: ${tried}`); write('because')(p.carried ? '' : `${because} ${still}`);
    const key = `${id}|${p.carried}|${w?.step}`; if (key !== shown) { shown = key; const thing = p.carried ? null : sim.made(which, id); $('hold').hidden = !thing; picture($('hold'), thing); $('hold').setAttribute('aria-label', thing ? `What they tried last, made of ${words.madeOf(thing)}` : ''); }
    $('praise').disabled = $('scold').disabled = !w || p.carried;
  }
  const touch = much => () => {
    const id = look.folk.chosen, w = id === null ? null : sim.why(LIVE, id); if (!w) return;
    sim.praise(id, much); look.folk.touch(id, much > 0); keeping.save(); const now = sim.why(LIVE, id), seen = w.watched ? ` ${w.watched} who watched took some of it in too.` : '';
    say(`${words.name(id)} now ${now.likes > 0.5 ? 'loves' : now.likes > 0.05 ? 'likes' : now.likes < -0.5 ? 'hates' : now.likes < -0.05 ? 'dislikes' : 'doesn’t mind'} ${words.DOINGS[w.doing].like}${much > 0 ? ' and will build on this one' : ''}.${seen}`);
  };
  const fly = on => { flying = on; $('fly').textContent = on ? 'Slow down' : 'Let days fly'; $('fly').setAttribute('aria-pressed', on); };
  press('praise', touch(900), false); press('scold', touch(-900), false); press('leave', () => leave());
  press('fly', () => { letGo(); fly(!flying); say(flying ? 'About a day a second. Watch the woods, the streams and the snow.' : HINT); }, false);

  let moment = -1;
  const refresh = () => { const m = Math.floor((sim.step(which) - 1) / 120); if (m !== moment) { moment = m; look.animals.show(sim.beasts(which), sim.remains(which), which === REPLAY ? speed : flying ? FLY : 1); look.still = which === REPLAY ? speed > 8 : flying; look.burn(sim.fires(which), sim.hour(which)); look.works.show(sim.standing(which), sim.homes(which)); } const day = sim.day(which); if (day !== seen) { seen = day; if (sim.shaped(which) !== form) { form = sim.shaped(which); look.shape(sim.land(which)); } look.country.show(sim.cover(which), sim.sky(which)); almanac(); } for (let i = look.stones.length; i < sim.things(which); i++) look.addStone(sim.shape(which, i)); look.move(sim.poses(which)); people(); };
  /** People move ten times a second, so more often would show nothing new. */
  function people(now = performance.now()) { if (now < people.next) return; people.next = now + 90; look.folk.show(sim.folk(which), id => sim.holds(which, id)); }
  people.next = 0;
  const show = w => { which = w; moment = -1; people.next = 0; leave(); seen = sim.day(w); form = sim.shaped(w); look.show(sim.land(w), sim.cover(w), sim.sky(w)); refresh(); almanac(); counts(); };

  /** Open the last land, or begin one. */
  async function wake() {
    mood.add('waking'); mood.remove('elsewhere', 'replay'); $('bar').hidden = true; stopped = true;
    const { land, before: old } = await keeping.open(); before = old ?? null;
    const back = !!land && sim.open(land); let text = back ? 'Welcome back. Your land is as you left it.' : HINT;
    if (land && !back && await keeping.setAside(land)) text = 'Your last land couldn’t be opened, so this is a new one. The old one is set aside.';
    if (!back) sim.begin(newSeed());
    // Made under other rules, so it could never be brought back from the button.
    if (before) { const now = sim.save(); if ([4, 5, 6, 7].some(i => before[i] !== now[i])) { const old = before; before = null; await keeping.setBeforeAside(old); } }
    if (sim.holding()) sim.drop(); // the page was closed with a stone in the hand
    mood.remove('waking'); show(LIVE); say(text); stopped = false; keeping.save();
  }
  press('here', wake);
  let kept = 0; setInterval(() => { const large = keeping.size > 1e6; // people remember a lot
    if (!stopped && !document.hidden && (!large || ++kept % 4 === 0)) keeping.save(); }, 4000);
  addEventListener('visibilitychange', () => { if (document.hidden && !stopped) { letGo(); keeping.save(); } });

  // Your hand. A finger on a stone holds it; anywhere else it turns the land.
  const view = $('view'), fingers = new Map(); let holding = null, last = '', tap = null;
  const carry = e => {
    const p = look.spot(e.clientX, e.clientY, holding.high); if (!p) return;
    const r = look.half - 1.5, to = [Math.max(-r, Math.min(r, p.x)), holding.high, Math.max(-r, Math.min(r, p.z))].map(v => Math.round(v * 50) / 50), key = to.join();
    if (key !== last) { last = key; sim.carry(to); }
  };
  const letGo = () => { if (!holding) return; holding = null; sim.drop(); keeping.save(); };
  view.addEventListener('contextmenu', e => e.preventDefault());
  view.addEventListener('pointerdown', e => {
    if (e.button !== 0) return;
    view.setPointerCapture(e.pointerId); fingers.set(e.pointerId, [e.clientX, e.clientY]);
    tap = null; if (stopped || fingers.size > 1) return letGo();
    const who = look.folk.pick(e.clientX, e.clientY, e.pointerType === 'mouse' ? 14 : 26); tap = { who, id: e.pointerId, x: e.clientX, y: e.clientY }; if (who !== null || which !== LIVE) return;
    const thing = look.pick(e.clientX, e.clientY, e.pointerType === 'mouse' ? 8 : 22); if (thing === null) return;
    const s = look.stones[thing].position; holding = { id: e.pointerId, thing, high: Math.max(s.y, look.height(s.x, s.z)) + 2.6 }; last = '';
    tap = null; leave(); fly(false); sim.lift(thing); carry(e); say('Let go while moving to throw it.');
  });
  view.addEventListener('pointermove', e => {
    const was = fingers.get(e.pointerId); if (!was) return; const at = [e.clientX, e.clientY];
    if (holding?.id === e.pointerId) carry(e);
    else if (fingers.size === 2) { const other = [...fingers].find(([id]) => id !== e.pointerId)[1], far = p => Math.max(20, Math.hypot(p[0] - other[0], p[1] - other[1])); look.zoom(far(was) / far(at)); }
    else if (!holding) look.swing(at[0] - was[0], at[1] - was[1]);
    fingers.set(e.pointerId, at);
  });
  for (const k of ['pointerup', 'pointercancel']) view.addEventListener(k, e => { fingers.delete(e.pointerId); if (holding?.id === e.pointerId) letGo(); if (tap?.id === e.pointerId && k === 'pointerup' && Math.hypot(e.clientX - tap.x, e.clientY - tap.y) < 10) { if (tap.who !== null) meet(tap.who); else leave(); } tap = null; });
  view.addEventListener('wheel', e => { e.preventDefault(); look.zoom(Math.exp(e.deltaY * 0.001)); }, { passive: false });
  view.addEventListener('keydown', e => { const k = { ArrowLeft: [-14, 0], ArrowRight: [14, 0], ArrowUp: [0, 14], ArrowDown: [0, -14] }[e.key]; if (k) { e.preventDefault(); look.swing(...k); } });

  press('stone', () => {
    if (sim.things(LIVE) >= 300) return say('The land is full: 300 stones is the most it holds.');
    const a = Math.random() * 6.283, r = Math.random() * 9; sim.stone([Math.cos(a) * r, 24, Math.sin(a) * r]); refresh(); keeping.save();
  }, false);

  // A new land. Until you touch it, the same button brings the old one back, so a slip costs nothing.
  const untouched = () => before && sim.deeds(LIVE) === 0;
  press('fresh', async () => {
    if (broken) { mood.add('waking'); sim = await openSimulator(code); broken = false; return wake(); }
    letGo();
    if (untouched()) { const now = sim.save(); if (!sim.open(before)) return say('The old land couldn’t be opened.'); before = null; keeping.swap(now); say('Your old land is back.'); }
    else { before = sim.save(); sim.begin(newSeed()); keeping.swap(before); say('A new land. Your old one is a tap away until you touch a stone here.'); }
    show(LIVE);
  });

  // Watching it again: the simulator starts over and is handed the same deeds. Nothing was filmed.
  press('again', () => {
    letGo(); leave(); fly(false); sim.replayBegin(); speed = Math.max(1, sim.step(LIVE) / RATE / 24); over = false;
    mood.add('replay'); $('bar').hidden = false;
    say(`From the first moment. This is not a film: the world lives it all again${sim.step(LIVE) > DAY * 20 ? ', so a long history takes minutes' : ''}.`); show(REPLAY);
  });
  press('now', () => { mood.remove('replay'); $('bar').hidden = true; say(HINT); show(LIVE); });
  const finish = () => {
    over = true; const same = sim.digest(REPLAY) === sim.digest(LIVE);
    say(same ? `It ended exactly as your land is now. Every stone and every person, to the last digit.` : 'It ended differently. That should never happen, so please tell Claude.');
  };

  const lived = () => { const s = Math.floor(sim.step(which) / RATE), m = Math.floor(s / 60), h = Math.floor(m / 60); return h ? `${h} h ${m % 60} min` : m ? `${m} min ${s % 60} s` : `${s} s`; };
  /** How many people there are, and what they have around their homes. */
  function counts() {
    const all = look.folk.all, homes = sim.homes(which), key = homes.map((_, t) => all.filter(p => p.tribe === t).length).join();
    if (key !== counts.key) { counts.key = key; if (homes.length && !all.length && which === LIVE) say('Nobody is left on this land. Watch it all again, or begin a new land.'); $('tribes').replaceChildren(...key.split(',').map((n, t) => { const s = document.createElement('span'), b = document.createElement('b'); b.style.background = ['#e2694f', '#7d97f0'][t]; s.append(b, `${words.tribe(t)[4]}${words.tribe(t).slice(5)}: ${n === '0' ? 'gone' : n}`); return s; })); }
    look.folk.keep(homes.map((h, t) => key.split(',')[t] === '0' ? [1e9, 1e9] : h), (t, d) => sim.best(which, t, d));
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
    const dt = Math.min(0.1, (now - then) / 1000); then = now;
    if (!stopped) try { pass(dt); } catch (e) {
      console.error(e); stopped = broken = true; keeping.ready = false; holding = null; leave(); mood.remove('replay'); $('bar').hidden = true;
      $('fresh').textContent = 'Go on from the last save'; return say('The world stopped by mistake.');
    }
    look.draw(over && which === REPLAY ? 1 : owed, dt, which === LIVE ? holding?.thing ?? null : null);
    if (now > age && !broken) {
      age = now + 200; card(); if (++age2 % 5 === 0) { counts(); tell(); } write('count')(`${sim.things(which)} stones, ${look.animals.tell()}${lived()} old`); write('fresh')(untouched() ? 'Bring my old land back' : 'New land');
      if (which === REPLAY) $('fill').style.width = `${sim.step(REPLAY) / Math.max(1, sim.step(LIVE)) * 100}%`;
    }
  }
  await wake(); requestAnimationFrame(frame);
}

start().catch(e => { console.error(e); say('The land didn’t wake up. Reload the page to try again.'); });
