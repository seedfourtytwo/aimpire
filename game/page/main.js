// The page: time, your hand, saving, and watching it again.
import { openSimulator, LIVE, REPLAY, STEPS_PER_SECOND as RATE } from './world.js';
import { keeper } from './keeper.js';
import { Look } from './look.js';

const $ = id => document.getElementById(id), NAME = 'first-land';
const say = text => { $('say').textContent = text; };
const newSeed = () => crypto.getRandomValues(new Uint32Array(1))[0];

async function unpack(text) {
  const packed = Uint8Array.from(atob(text.trim()), c => c.charCodeAt(0));
  return new Response(new Blob([packed]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
}

async function start() {
  const sim = await openSimulator(await unpack($('sim').textContent)), look = new Look($('view'));
  let keeps = true, changed = false, saving = false;
  let kept; try { kept = await keeper.fetch(NAME); } catch { keeps = false; }
  const back = !!kept && sim.open(new Uint8Array(kept));
  if (kept && !back) keeper.keep(`${NAME}-before`, kept).catch(() => {}); // made by an older version: set aside, never overwritten
  if (!back) sim.begin(newSeed());

  let which = LIVE, speed = 1, over = false;
  const show = w => { which = w; look.show(sim.land(w)); refresh(); };
  const refresh = () => { for (let i = look.stones.length; i < sim.things(which); i++) look.addStone(sim.shape(which, i)); look.move(sim.poses(which)); };

  // Saving. Only here, and only through the keeper.
  async function save() {
    if (!keeps || !changed || saving) return;
    saving = true; changed = false;
    try { await keeper.keep(NAME, sim.save()); } catch { keeps = false; say('This browser won’t keep your land after you close it.'); }
    saving = false;
  }
  setInterval(save, 4000);
  addEventListener('visibilitychange', () => { if (document.hidden) { letGo(); save(); } });

  // Your hand. A finger on a stone holds it; anywhere else it turns the land.
  const fingers = new Map(); let holding = null, last = '';
  const carry = e => {
    const p = look.spot(e.clientX, e.clientY, holding.high); if (!p) return;
    const r = look.half - 1.5, to = [Math.max(-r, Math.min(r, p.x)), holding.high, Math.max(-r, Math.min(r, p.z))].map(v => Math.round(v * 50) / 50), key = to.join();
    if (key !== last) { last = key; sim.carry(to); }
  };
  const letGo = () => { if (!holding) return; holding = null; sim.drop(); changed = true; save(); };
  $('view').addEventListener('pointerdown', e => {
    $('view').setPointerCapture(e.pointerId); fingers.set(e.pointerId, [e.clientX, e.clientY]);
    if (which !== LIVE || fingers.size > 1) return letGo();
    const thing = look.pick(e.clientX, e.clientY, e.pointerType === 'mouse' ? 12 : 34); if (thing === null) return;
    const s = look.stones[thing].position; holding = { id: e.pointerId, thing, high: Math.max(s.y, look.height(s.x, s.z)) + 2.6 }; last = '';
    sim.lift(thing); carry(e); changed = true; say('Let go while moving to throw it.');
  });
  $('view').addEventListener('pointermove', e => {
    const was = fingers.get(e.pointerId); if (!was) return; const at = [e.clientX, e.clientY];
    if (holding?.id === e.pointerId) carry(e);
    else if (fingers.size === 2) { const other = [...fingers].find(([id]) => id !== e.pointerId)[1], far = p => Math.hypot(p[0] - other[0], p[1] - other[1]); look.zoom(far(was) / Math.max(20, far(at))); }
    else if (!holding) look.swing(at[0] - was[0], at[1] - was[1]);
    fingers.set(e.pointerId, at);
  });
  for (const k of ['pointerup', 'pointercancel']) $('view').addEventListener(k, e => { fingers.delete(e.pointerId); if (holding?.id === e.pointerId) letGo(); });
  $('view').addEventListener('wheel', e => { e.preventDefault(); look.zoom(Math.exp(e.deltaY * 0.001)); }, { passive: false });
  $('view').addEventListener('keydown', e => { const k = { ArrowLeft: [-14, 0], ArrowRight: [14, 0], ArrowUp: [0, 14], ArrowDown: [0, -14] }[e.key]; if (k) { e.preventDefault(); look.swing(...k); } });

  $('stone').onclick = () => {
    if (sim.things(LIVE) >= 300) return say('The land is full: 300 stones is the most it holds.');
    const a = Math.random() * 6.283, r = Math.random() * 9; sim.stone([Math.cos(a) * r, 15, Math.sin(a) * r]); changed = true; refresh();
  };

  // Watching it again: the simulator starts over and is handed the same deeds. Nothing was filmed.
  $('again').onclick = () => {
    letGo(); sim.replayBegin(); speed = Math.max(1, sim.step(LIVE) / RATE / 24); over = false;
    document.body.classList.add('replay'); $('now').textContent = 'Back to your land'; $('bar').hidden = false;
    say(`From the first moment${speed > 1.05 ? `, ${speed < 10 ? speed.toFixed(1) : Math.round(speed)} times faster` : ''}. This is not a film: the world lives it all again.`); show(REPLAY);
  };
  $('now').onclick = () => { document.body.classList.remove('replay'); $('bar').hidden = true; say(HINT); show(LIVE); };
  const finish = () => {
    over = true; const same = sim.digest(REPLAY) === sim.digest(LIVE);
    say(same ? `It ended exactly as your land is now. All ${sim.things(LIVE)} stones, to the last digit.` : 'It ended differently. That should never happen, so please tell Claude.');
  };

  let sure = 0;
  $('fresh').onclick = () => {
    if (!sure) { $('fresh').textContent = 'Lose this land?'; sure = setTimeout(() => { sure = 0; $('fresh').textContent = 'New land'; }, 4000); return; }
    clearTimeout(sure); sure = 0; $('fresh').textContent = 'New land'; letGo(); sim.begin(newSeed()); changed = true; show(LIVE); save(); say(HINT);
  };

  const HINT = 'Drag a stone to lift it. Drag the land to look around.';
  const lived = () => { const s = Math.floor(sim.step(which) / RATE), m = Math.floor(s / 60); return `${m ? `${m} min ` : ''}${s % 60} s`; };
  let then = performance.now(), owed = 0, told = 0;
  function frame(now) {
    requestAnimationFrame(frame);
    const dt = Math.min(0.1, (now - then) / 1000); then = now;
    if (!over || which === LIVE) owed += dt * RATE * (which === REPLAY ? speed : 1);
    let steps = Math.floor(owed); owed -= steps;
    const until = performance.now() + 12; // never let the world freeze the screen; a slow phone just runs slower
    while (steps > 0) {
      const some = Math.min(steps, which === REPLAY ? Math.max(1, Math.ceil(speed / 4)) : 1); steps -= some;
      if (which === LIVE) sim.pass(some); else if (!sim.replayPass(some)) { refresh(); finish(); owed = 0; break; }
      refresh(); if (performance.now() > until) { owed = 0; break; }
    }
    look.draw(over && which === REPLAY ? 1 : owed, dt, which === LIVE ? holding?.thing ?? null : null);
    if (now > told) { told = now + 250; $('count').textContent = `${sim.things(which)} stones, ${lived()} old`; if (which === REPLAY) $('fill').style.width = `${sim.step(REPLAY) / Math.max(1, sim.step(LIVE)) * 100}%`; if (which === LIVE) changed = true; }
  }
  show(LIVE); say(back ? 'Welcome back. Your land is as you left it.' : kept ? 'The world has new rules since your last visit, so this is a new land. The old one is set aside.' : HINT);
  document.body.classList.remove('waking'); requestAnimationFrame(frame);
  if (!keeps) say('This browser won’t keep your land after you close it.');
}

start().catch(e => { console.error(e); say('This land needs 3D graphics, and this browser didn’t start them. Try the link in Chrome.'); });
