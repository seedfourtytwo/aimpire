// Uses the built page like a person would and checks that no land is ever lost. Needs Playwright; `node try.mjs`.
import { createRequire } from 'node:module';
import http from 'node:http';
import fs from 'node:fs';
import { openSimulator, LIVE } from './world.js';
import { Needs } from './need.js';
import { due, live, waits } from './away.js';
import { when } from './winter.js';
import { Chronicle, idea, place, since } from './chronicle.js';
import { annals, complete } from './annals.js';
import { Dreams } from './dreams.js';
import { Dark, meaning } from './omen.js';
import { flows, told as flown } from './flows.js';
import { heirs, life } from './life.js';
import { Keeping, LARGE } from './keeping.js';
import { chain, news as chains } from './chain.js';
import { beyond, glimpse, shore } from './shore.js';
import { loudest, outlived, told, truth, wrong } from './legends.js';
import * as words from './words.js';
import * as drawn from './drawn.js';
import { novel } from './novel.js';
import { Helper, read } from './helper.js';
import { Places, place as site, says as home } from './places.js';
import { about, pieces } from './cairns.js';
import { pending } from './pending.js';
import { account } from './account.js';
import { lasts, reading } from './fare.js';
import { gone, part as known } from './remains.js';
import { Rites, held, meetings, now, pleas, tally } from './rites.js';
import { verdict } from './verdict.js';
import { calls } from './calls.js';
import { Works } from './works.js';
import { between, cellsOf, knowing, usable, whole } from './cells.js';
import { Gifts, use } from './gifts.js';
import { between as stand, causes, inventor, last, meanwhile, owned } from './words.js';
import { grow } from './tree.js';
import { tradition } from './because.js';
const { chromium } = createRequire(import.meta.url)('playwright');
const html = fs.readFileSync(new URL('dist/index.html', import.meta.url));
const server = http.createServer((_, r) => r.setHeader('content-type', 'text/html').end(html)).listen(0), URL_ = `http://localhost:${server.address().port}/`;
const browser = await chromium.launch({ args: ['--use-gl=swiftshader', '--enable-unsafe-swiftshader'] });
let bad = 0; const ok = (name, good, ...got) => { if (!good) bad++; console.log(good ? 'ok  ' : 'FAIL', name, good ? '' : JSON.stringify(got)); };
const text = (p, id) => p.textContent('#' + id), stones = p => p.evaluate(() => land.stones), untouched = p => p.evaluate(() => land.untouched), wait = ms => new Promise(r => setTimeout(r, ms));
const open = async (c, setup) => { const p = await c.newPage(); p.on('pageerror', e => ok('no page error', false, e.message)); if (setup) await p.addInitScript(setup); await p.goto(URL_); return awake(p); };
const awake = async p => { await p.waitForFunction(() => !document.body.classList.contains('waking') && window.land?.stones, null, { timeout: 15000 }); return p; };
const add = async (p, n) => { await p.click('[data-power=stone]'); for (let i = 0; i < n; i++) await p.mouse.click(120 + i * 25, 420); await p.click('[data-power=hand]'); await wait(400); }, menu = async (p, name) => { await p.click('#more'); await p.locator('#menu button', { hasText: name }).click(); }, going = p => p.evaluate(() => document.getElementById('say').textContent), reload = async p => { await p.reload(); await awake(p); };
const grab = async p => { for (let i = 0; i < 60; i++) { const [x, y] = await p.evaluate(() => land.people.map(land.where).find(q => q && q[0] > 40 && q[0] < 350 && q[1] > 140 && q[1] < 580)?.map(Math.round) ?? [0, 0]).then(q => [q[0], q[1] + 20]); if (!x) { await wait(200); continue; } await p.mouse.move(x, y); await p.mouse.down(); await p.mouse.move(x + 12, y); if (/go while moving/.test(await text(p, 'say'))) return [x, y]; await p.mouse.up(); } throw Error('nothing to hold'); };
const db = (p, f, arg) => p.evaluate(`new Promise((yes, no) => { const r = indexedDB.open('aimpire', 1); r.onsuccess = () => { const t = r.result.transaction('worlds', 'readwrite'), s = t.objectStore('worlds'); const q = (${f})(s, ${JSON.stringify(arg ?? null)}); t.oncomplete = () => { r.result.close(); yes(q?.result); }; t.onerror = () => no(t.error); }; })`);
const text_ = p => text(p, 'say'), fresh = () => browser.newContext({ viewport: { width: 390, height: 800 }, hasTouch: true });

/** Meet the first one who is in sight. */
const meet = async p => { for (let i = 0; i < 30 && !await p.isVisible('#card'); i++) { const at = await p.evaluate(() => land.people.map(land.where).find(q => q && q[0] > 30 && q[0] < innerWidth - 30 && q[1] > 150 && q[1] < 560)); if (at) await p.mouse.click(at[0], at[1] + 20); await wait(150); } };

const tests = {
  async 'the Overwatcher checks what a model says'() {
    const kind = (from, of) => ({ of, cooked: 0, foul: 0, from }), wood = kind(1024, [0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5, 0]), stone = kind(1, [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), cells = Array(121).fill(0); for (const x of [2, 3, 4, 5, 6]) cells[x] = 1; cells[17 + 1] = 2; const axe = { kinds: [wood, stone], cells };
    const good = [{ stuff: 1, form: 'rod', x: 4.5, y: 0.5, long: 5, thick: 1, turn: 0 }, { stuff: 2, form: 'lump', x: 7.5, y: 1.5, long: 1, thick: 1, turn: 0 }];
    ok('a fair drawing passes', drawn.checkThing({ name: ' Stone  Axe ', parts: good, icon: ['M4 20L16 8', 'M12 4L20 12'] }, axe).parts?.length === 2 && drawn.name(' Stone  Axe ') === 'stone axe');
    ok('a drawing of another thing does not', !drawn.shape([{ ...good[0], x: 9, y: 9 }], axe) && !drawn.shape([{ ...good[0], thick: 9 }, good[1]], axe) && !drawn.shape(good.map(p => ({ ...p, stuff: 2 })), axe) && !drawn.shape([{ ...good[0], x: NaN }], axe) && !drawn.shape('no', axe));
    ok('only plain lines get into a picture', ['M1 1"/><script>x</script>', 'm1 1l3 3', 'M1 1L900 2', 'L3 3', 'M1', '', 7, null, 'M1 1L3 url(x)'].every(d => drawn.stroke(d) === null) && drawn.icon(['M1 1L2 2']) === null && drawn.icon(['M3 12A9 9 0 0 1 21 12Z'])?.includes('<path'));
    ok('a name is a few words', ['<b>x</b>', 'x', '1234', 'a'.repeat(40), null, 'a; b'].every(n => drawn.name(n) === null));
    ok('a colour stays close to the real one', drawn.colour('#ffffff', [20, 20, 20]).join() === '75,75,75' && drawn.colour('red', [1, 2, 3]) === null);
    ok('an answer wrapped in words is still read', read('<think>{no}</think>Sure! {"name":"x y"} there').name === 'x y');
    // A model on your own computer, as Ollama, llama.cpp and LM Studio answer.
    let asked; const own = http.createServer((q, r) => { let b = ''; q.on('data', c => b += c).on('end', () => { asked = { url: q.url, ...JSON.parse(b) }; r.end(JSON.stringify({ choices: [{ message: { content: '{"name":"sea bread"}' } }] })); }); }).listen(0); await wait(50);
    globalThis.location ??= { protocol: 'http:' }; const h = new Helper(); Object.assign(h.set, { who: 'own', address: `http://localhost:${own.address().port}/`, model: 'small' });
    ok('a model on your computer is asked', (await h.ask('hello')).name === 'sea bread' && asked.url === '/v1/chat/completions' && asked.model === 'small' && asked.messages[0].content === 'hello', asked); own.close();
    ok('and if it is gone, that is said', await h.ask('x').catch(e => e.message) === 'it can’t be reached');
  },
  async 'the Overwatcher leaves the world alone'() {
    const wasm = fs.readFileSync(new URL('../target/wasm32-unknown-unknown/release/aimpire_web.wasm', import.meta.url)), sim = await openSimulator(wasm); sim.begin(12); for (let d = 0; d < 24; d++) sim.pass(14400);
    const was = sim.digest(LIVE), all = novel(sim, LIVE, sim.folk(LIVE)), o = all.find(f => f.kind === 'stuff'); ok('they made something new within weeks', !!o && o.strange > 0.3, all.length); ok('looking changes nothing', sim.digest(LIVE) === was);
    const p = await open(await fresh()), { overwatch } = await p.evaluate(() => ({ overwatch: !!land.overwatch })), found = o => p.evaluate(o => { const w = land.overwatch, [s] = w.sim().stuffs(), k = { ...s.kinds[0], cooked: 1, from: 1 << 11 }, t = { ...s, kinds: [k] }; window.find = { kind: 'stuff', key: 'x|0', stuff: k, traits: Array(10).fill(1), gains: ['harder than anything in it'], in: [{ work: 1 }], uses: [3], tribes: [0], maker: 5, day: 0, worth: 9 }; window.held = t; w.ask(window.find, true); return true; }, o);
    await found(); await wait(900); ok('it says what was found', overwatch && /baked reed.*harder than anything in it/.test(await text(p, 'inside')), await text(p, 'inside')); const at = await p.evaluate(() => land.step); await wait(400); ok('time waits for your answer', await p.evaluate(() => land.step) === at);
    const deeds = await p.evaluate(() => land.deeds); await p.fill('#newname', 'night reed'); await p.getByText('Call it that').click(); await wait(700);
    ok('time goes on', await p.evaluate(() => land.step) > at); ok('a name is no deed', await p.evaluate(() => land.deeds) === deeds); await wait(500); await reload(p);
    ok('the name is still there later', await p.evaluate(() => land.overwatch.lands[0]?.stuffs[0]?.name) === 'night reed');
  },
  async 'moves against a lack'() {
    const c = { lack: 0, moves: [1, 1, 3], by: 1, first: 2, last: 9, times: 9, came: 4, god: 2, kind: 0, holds: 5 }, r = { who: 1, lack: 0, led: true, moves: [1, 1, 3], left: 13 }, folk = [1, 2, 3].map(id => ({ id, tribe: 0, x: id, z: 0 }));
    ok('the tally is counted, and says what came from you', tally(c) === 'Done 9 times. It rained after 4 of them, twice because of you.' && tally({ ...c, times: 1, came: 0 }) === 'Done once. Nothing came of it yet.', tally(c));
    ok('a people does one thing for each lack', held([c, { ...c, holds: 6, by: 2 }, { ...c, lack: 2, holds: 0 }]).map(o => o.by).join() === '2');
    ok('first they walk there, then each move has its time', now(r) === null && now({ ...r, left: 11.5 }).move === 1 && now({ ...r, left: 1 }).move === 3);
    let god = 2, on = [1, 2, 3].map(who => ({ ...r, who, led: who === 1 })); const sim = { rites: () => on, customs: () => [{ ...c, god }] }, w = new Rites(); w.watch(sim, 0, folk, 5);
    ok('three who beg are worth a look', w.asks.length === 1 && /^3 of the Reds bow twice and turn round\./.test(w.asks[0].text.join('')) && /They want rain/.test(w.asks[0].text[1]) && !w.news.length, w.asks[0]?.text); on = on.map(r => ({ ...r, left: -1 })); w.watch(sim, 0, folk, 5.1); ok('also shortly after', w.asks.length === 1);
    god = 3; w.watch(sim, 0, folk, 5.2); ok('your answer is told, and nobody asks for it any more', w.news.length === 1 && /You answered the Reds/.test(w.news[0].text[0]) && !w.asks.length, w.news[0]?.text);
    w.news = []; w.watch(sim, 0, [...folk, { id: 9, tribe: 2, x: 0, z: 0 }], 5.3); ok('a people that splits off brings no old news', !w.news.length, w.news);
  },
  async 'the dark sun'() {
    const t = (w, many, of) => meaning({ with: w, work: many * 256 + of }), b = { classList: { add() {}, remove() {}, toggle() {} }, hidden: true }, said = [], did = [];
    ok('a blessing and a blame are told apart', /to bless the Blues/.test(t(16 + 1 + 32, 3, 5).said) && /because of the Blues/.test(t(16 + 1, 3, 5).said) && /3 of 5/.test(t(1, 3, 5).who) && /Nobody else/.test(t(1, 1, 5).who), t(17, 3, 5));
    const d = new Dark({ button: b, veil: { style: { setProperty() {} } }, look: {}, say: x => said.push(x), act: () => did.push(1), tales: () => heard, tell: all => told.push(...all) }), heard = [{ day: 1 }], told = [], now = { strong: 0.1, takes: 0.33, left: 0, dark: 0, can: false };
    d.watch(now, true); ok('no button while few care', b.hidden); d.watch({ ...now, strong: 0.5, can: true }, true); ok('it awakens and says so', !b.hidden && said.length === 1, said);
    d.press(9000); ok('the first tap only asks', !did.length); d.press(9500); ok('the second does it', did.length === 1 && b.hidden); d.watch(now, true); const early = told.length; heard.push({ day: 30 }, { day: 30 }); d.watch(now, true); d.watch(now, true); ok('what they made of it is shown once, all together', !early && told.length === 2, told); d.watch({ ...now, strong: 0.5, can: true }, false); ok('never in a replay', b.hidden);
  },
  async 'two who meet'() {
    const folk = [{ id: 1, tribe: 0, x: 0, z: 0 }, { id: 2, tribe: 1, x: 9, z: 0 }, { id: 3, tribe: 1, x: 2, z: 0 }], seen = new Map(), all = [{ who: 1, other: 1, deed: 3, step: 60 }, { who: 2, other: 0, deed: 0, step: 60 }], once = meetings(all, folk, seen);
    ok('what one does to another is shown, and letting be is not', once.length === 1 && once[0].to.id === 3, once); const two = (x, y, p, q) => stand({ feels: x, lately: p }, { feels: y, lately: q }, [0, 1]), none = [0, 0, 0, 0, 0];
    ok('nobody is said to like whom they dislike', !/like/.test(two(-0.1, -0.7, none, none)) && /like/.test(two(0.5, -0.3, none, none)), two(-0.1, -0.7, none, none));
    ok('each other only where both do it', /the Reds take their things/.test(two(0, 0, [0, 0, 0, 5, 0], none)) && /take each other/.test(two(0, 0, [0, 0, 0, 5, 0], [0, 0, 0, 2, 0])), two(0, 0, [0, 0, 0, 5, 0], none));
    ok('only once', !meetings(all, folk, seen).length && meetings([{ ...all[0], step: 99 }], folk, seen).length === 1);
  },
  async 'a dream you send'() {
    const sim = all => ({ dreamt: () => all.map((a, i) => ({ number: i + 1, who: 3, doing: 1, end: 1, better: 0, ...a })) }), d = new Dreams(), text = () => d.news.map(n => n.text.join('')).join();
    d.watch(sim([{}]), 0, 1); ok('what ended before you came is no news', !d.news.length); d.watch(sim([{}, { better: 0.4 }, { end: 0 }, { better: -0.5 }, { end: 2, doing: 10 }]), 0, 1);
    ok('every dream is told as it ended', d.news.length === 4 && /Lying under cover with it gave more/.test(text()) && /let your dream go/.test(text()) && /gave less/.test(text()) && /shows only later/.test(text()), text());
    ok('a verdict never says better where it gave less', /little to get/.test(verdict(0.2, 0.4, -0.2)) && /saw it coming/.test(verdict(0.3, 0.35)) && /no better/.test(verdict(0.3, 0)) && /worse/.test(verdict(0.3, -0.4)));
    ok('most means more than half', causes([{ with: 1 }, { with: 1 }, { with: 3 }]) === ', most of hunger' && causes([{ with: 1 }, { with: 3 }]) === '' && causes([{ with: 1 }, { with: 1 }]) === ' of hunger');
    const p = await open(await fresh()); await meet(p); await p.click('#dream'); await p.click('#sheet .acts button:nth-child(2)'); await p.focus('.board'); await p.keyboard.press(' '); const was = await p.evaluate(() => land.deeds); await p.click('#sheet .main'); await wait(200); ok('it is sent from the card', await p.evaluate(() => land.deeds) === was + 1 && /will see it in their mind/.test(await text_(p)), await text_(p));
  },
  async 'the history of a land'() {
    const t = (what, day, who = 1, more = {}) => ({ what, day, who, tribe: 0, with: 0, work: 0, ...more }), c = new Chronicle(), all = [t(6, 1), t(0, 2), t(4, 3)], none = () => [];
    ok('the gravest comes first, one at a time', /first fire/.test(c.next(all, none, 0)) && c.next([...all, t(5, 9)], none, 100) === '' && /Day 10: The last of the Reds/.test(c.next([...all, t(5, 9)], none, 9000)) && c.next([...all, t(5, 9)], none, 19000) === '');
    const o = (work, maker, doing, food) => ({ work, maker, doing, gave: [0, food, 0], day: 0 }), said = c.next([t(2, 20, 7, { with: 2, work: 3 })], () => [o(3, 7, 2, 1), o(2, 5, 5, 0.5), o(1, 5, 5, 0.1)], 30000); ok('an idea is told with what it came from', /turned \w+’s ladder into a raft/.test(said), said);
    const s = annals([t(0, 1), t(0, 2), t(6, 3), t(6, 4), t(2, 5, 7, { with: 2, work: 3 }), t(1, 40, 7, { with: 3 }), t(1, 41, 8, { with: 1, god: true })], () => [o(3, 7, 2, 1)], { began: 10, year: 120 }), lines = s.map(x => x.lines.map(l => l.text).join(' '));
    ok('the chronicle goes season by season, newest first', s.map(x => x.title).join() === 'Year 1, summer,Year 1, spring' && /first fire. \w+ of the Reds thought of a raft.$/.test(lines[1]) && s[1].sum === '2 children were born.', s);
    const c2 = complete([t(0, 1, 7)], [{ doing: 2, line: [o(3, 7, 2, 1)] }, { doing: 2, line: [o(4, 99, 2, 1)] }], []); ok('leaps that made the present are told, if it is known whose they were', c2.length === 2 && c2.some(x => x.what === 2 && x.who === 7), c2);
    const c3 = complete([t(0, 1, 7, { tribe: 2 }), t(9, 9, 7, { tribe: 2, with: 0 })], [{ doing: 2, line: [{ ...o(3, 7, 2, 1), day: 4 }] }], []); ok('whoever left later belonged to the old people before', c3.find(x => x.what === 2).tribe === 0, c3); ok('your dream is yours in the story', /made the raft you sent in a dream/.test(idea(t(2, 1, 7, { with: 2 }), [{ ...o(3, 7, 2, 1), dreamt: true }], new Set())));
    ok('whoever left something behind is remembered, and what you did is not hidden', /and left them the raft/.test(lines[0]) && /by your hand/.test(lines[0]), lines[0]);
    ok('it finds its place again when old tales are forgotten', since([all[1], all[2], t(1, 5)], place(all)).length === 1 && since(all, '').length === 3 && since([t(9, 9)], place(all)).length === 1);
  },
  async 'a tree of ideas'() {
    const o = (work, maker, doing, food, day, more = {}) => ({ work, maker, doing, gave: [0, food, 0], day, ...more }), a = [o(1, 1, 0, 0.3, 0), o(2, 2, 2, 0.4, 3), o(3, 3, 2, 1.4, 9), o(4, 4, 2, 1.5, 20)], b = [...a.slice(0, 2), o(5, 5, 6, 0.5, 8, { praised: true }), o(6, 6, 6, 0.6, 9)];
    ok('a thing is named after its biggest leap, in what it is used for', inventor(a, 2).maker === 3 && inventor(b, 6).maker === 5 && inventor(a, 7).maker === 4 && /raft$/.test(owned(a[2], 2)) && /^your roof$/.test(owned({ maker: 4294967295 }, 1)));
    const t = grow([{ line: a }, { line: [o(9, 9, 1, 1, 1)] }, { line: b }]), at = w => t.nodes.find(n => n.o.work === w);
    ok('what grew from one idea stays together', t.order.join() === '0,2,1' && at(2).kids.length === 2 && at(2).y === 0.5 && t.roots.length === 2, t.order); ok('gold begins where you had a hand in it', !at(2).gold && !at(4).gold && at(5).gold && at(6).gold);
    const long = grow([{ line: Array.from({ length: 20000 }, (_, i) => o(i + 1, 1, 0, 1, i)) }]); ok('a very long line is no trouble', long.nodes.length === 20000);
  },
  async 'while you were away'() {
    const H = 3600e3; ok('a day for every hour, ten at most', due(9 * H, 5.5 * H) === 3 && due(99 * H, H) === 10 && due(H, 2 * H) === 0 && due(H, 0) === 0 && due(H, NaN) === 0);
    const at = (day, folk) => ({ folk: () => folk, homes: () => [[0, 0], [9, 9]], sky: () => ({ year: 120 }), day: () => day, step: () => day * 14400 + 2 }), p = (tribe, strength) => ({ tribe, strength, carried: false }), well = [p(0, 1), p(0, 1), p(1, 1)];
    ok('time waits for winter, and for a people in danger', waits(at(20, well)) === null && waits(at(20, [...well, p(0, 0.3), p(0, 0.3)])) === 'danger' && waits(at(20, [])) === 'gone', waits(at(20, well)));
    ok('the last one of a people is worth waiting for', waits(at(20, [...well.slice(0, 2), p(1, 0.3)])) === 'danger');
    const gone = meanwhile([{ what: 6, tribe: 0, with: 0 }, { what: 0, tribe: 0 }, { what: 0, tribe: 0 }, { what: 6, tribe: 1, with: 1 }, { what: 1, tribe: 2, with: 1, day: 3 }, { what: 5, tribe: 2 }], 4); ok('the gravest news comes first', /^In 4 days: The Golds are gone, of hunger. The Reds brought fire home. The Blues made fire. Story/.test(gone), gone);
    const sim = await openSimulator(fs.readFileSync(new URL('../target/wasm32-unknown-unknown/release/aimpire_web.wasm', import.meta.url))); for (let seed = 5; seed < 12; seed++) { sim.begin(seed); while (when(sim, LIVE).to > 5) sim.pass(14400); if (!waits(sim)) break; /* a land where nobody is in danger just then */ } const was = sim.day(LIVE), told = await live(sim, 10, async () => {}, 60000), why = waits(sim);
    ok('they never go into winter alone', why !== null && sim.day(LIVE) - was < 6 && /While you were away/.test(told), why, was, sim.day(LIVE), told);
    const q = await open(await fresh(), () => { if (!sessionStorage.away) { sessionStorage.away = 1; return; } if (!sessionStorage.back) { sessionStorage.back = 1; localStorage.setItem('first-land-left', Date.now() - 3.1 * 3600e3); } }); await wait(4600); const step = await q.evaluate(() => land.step);
    await reload(q); await q.waitForFunction(() => /While you were away/.test(document.getElementById('say').textContent), null, { timeout: 30000 }); ok('three hours are three days', Math.abs((await q.evaluate(() => land.step) - step) / 14400 - 3) < 0.1, await text(q, 'say'));
    ok('and they are counted once', await q.evaluate(() => Date.now() - +localStorage.getItem('first-land-left')) < 60000);
  },
  async 'a thing you shape and give'() {
    const many = cells => { const a = new Uint8Array(121); for (const [x, y, s] of cells) a[y * 11 + x] = s; return a; };
    ok('a quick finger leaves no gaps', JSON.stringify(between([0, 0], [3, 1])) === '[[0,0],[1,0],[2,1],[3,1]]', between([0, 0], [3, 1]));
    ok('only what hangs together can be given', whole(many([[0, 0, 1], [1, 0, 2]])) && !whole(many([[10, 0, 1], [0, 1, 1]])) && !whole(many([])));
    ok('a changed stuff becomes what it was first, and water none', [...cellsOf({ cells: [0, 1, 2], kinds: [{ from: 1 << 3 }, { from: 1 << 17 }] })].join() === '0,4,0' && usable([1 << 17 | 1 << 2, 1 << 5], 19).join() === '2,5');
    ok('only who has all of it can make sense of it', knowing([6, 2], [0, 1], [0, 2, 3]).join() === '0' && knowing([6, 2], [0, 1], [2]).length === 2);
    const u = (doing, better, gave) => ({ who: 3, tribe: 0, doing, better, gave, day: 1 }); ok('what came of it is told as it was', /gave warmth, better than all they had for lying/.test(use(u(1, 0.4, [0, 0, 1]))) && /already have something better/.test(use(u(1, -0.4, [0, 0, 1]))) && /food but left them colder, no more/.test(use(u(2, 0, [0, 1, -0.2]))) && /gave nothing and tired/.test(use(u(1, -1, [0, -1, 0]))) && /Nothing came/.test(use(u(1, 0, [0, 0, 0]))));
    const w = { doing: 1, changed: true, grewFrom: 5, treasured: true, gave: [0, 0, 1], better: 0.2, need: 0, puzzled: 0, liking: 0, belief: 0, shownBy: null }, roof = { cells: [1], kinds: [{ from: 1 << 10 }] }, says = line => last(w, roof, () => line)[0];
    ok('praise is only told of where there was some', /what you gave them/.test(says([{}, { given: true }])) && /what you praised/.test(says([{ praised: true }, { given: true }])) && !/you/.test(says([{}, {}])), says([{}, {}]));
    const g = Object.assign(Object.create(Gifts.prototype), { known: null, news: [] }); g.watch([{ work: 1, uses: [u(1, 0.4, [0, 0, 1])] }], 1); const before = g.news.length; g.watch([{ work: 1, uses: [u(1, 0.4, [0, 0, 1]), u(2, 0.4, [0, 1, 0])] }], 1); ok('only what is new is news', before === 0 && g.news.length === 1, g.news);
    const p = await open(await fresh()); await p.click('[data-power=give]'); await p.click('#sheet .acts button:nth-child(2)'); ok('nothing drawn cannot be given', await p.isDisabled('#sheet .main')); const r = await p.locator('.board').boundingBox(), at = (x, y) => [r.x + (x + 0.5) * r.width / 11, r.y + r.height - (y + 0.5) * r.height / 11];
    for (const [a, b] of [[[2, 0], [2, 4]], [[2, 4], [8, 4]], [[8, 3], [8, 0]]]) { await p.mouse.move(...at(...a)); await p.mouse.down(); await p.mouse.move(...at(...b)); await p.mouse.up(); if (a[1] === 4) { await p.mouse.move(...at(5, 8)); await p.mouse.down(); await p.mouse.up(); ok('a floating part is said', /hangs in the air/.test(await text(p, 'inside')) && await p.isDisabled('#sheet .main')); await p.click('#sheet .acts button:nth-child(1)'); } }
    await p.click('#sheet .main'); await menu(p, 'New land'); await wait(700); await p.mouse.click(195, 380); await wait(300); ok('a waiting gift never touches a new land', await untouched(p)); if (await p.isVisible('#card')) await p.click('#leave'); await p.click('#pause'); await p.click('[data-power=give]'); await p.click('#sheet .acts button:nth-child(2)'); await p.focus('.board'); await p.keyboard.press('ArrowUp'); await p.keyboard.press(' '); await p.keyboard.press('ArrowDown'); await p.keyboard.press(' '); ok('it can be drawn without a pointer', await p.isEnabled('#sheet .main'));
    const was = await p.evaluate(() => land.deeds); await p.click('#sheet .main'); await p.mouse.click(195, 380); await wait(300); ok('a shaped thing is set down', await p.evaluate(() => land.deeds) === was + 1 && /It lies there/.test(await text(p, 'say')) && !await p.isVisible('#sheet'), await text(p, 'say'));
  },
  async 'what a people is known for'() {
    const p = await open(await fresh()), got = await p.evaluate(() => land.knownFor([{ spent: [50, 20, 20, 5, 5], yours: [0, 0, 0.3, 0, 0] }, { spent: [50, 20, 5, 5, 20], yours: [0, 0, 0, 0, 0] }, null]).map(k => k && [k.doing, k.yours]));
    ok('each sign shows what sets a people apart, golden if it is yours', JSON.stringify(got) === '[[2,true],[4,false],null]', got);
    const none = await p.evaluate(() => land.knownFor([{ spent: [5, 5, 5, 5, 5], yours: [0, 0, 0, 0, 0] }, { spent: [5, 5, 5, 5, 5], yours: [0, 0, 0, 0, 0] }])); ok('peoples who live alike have no sign', none.every(k => k === null), none);
    const t = { first: [-1, 10], last: [-1, 20] }, at = ages => tradition(t, ages.map(age => ({ age })), 1, 60.5);
    ok('a habit has outlived them only when nobody living was there', !at([39, 40]).outlived && at([39, 12]).outlived && at([5]).days === 50.5 && !at([]).outlived && tradition(t, [], 0, 60) === null, [at([39, 40]), at([39, 12])]);
    ok('the first words are whole', /^Two peoples just woke up on this island\. They know nothing, and (winter comes in \d+ days|winters are mild here)\. Tap/.test(await p.evaluate(() => document.getElementById('say').textContent)), await p.evaluate(() => document.getElementById('say').textContent));
  },
  async 'who needs you now'() {
    const p = (id, tribe, age = 20, more = {}) => ({ id, tribe, age, carried: false, strength: 1, ...more }), land = (folk, day, warm = []) => ({ folk: () => folk, sky: () => ({ year: 120 }), day: () => day, step: () => day * 14400 + 2, homes: () => [[0, 0], [9, 9]], dressed: () => warm.map(who => ({ who, warm: 0.8 })), why: () => ({ doing: 9 }) });
    const reds = [1, 2, 3, 4, 5].map(id => p(id, 0)), said = (...a) => calls(land(...a), 0).map(c => c.text.join('')), t = (name, got, good) => ok(name, good.test(got.join('|')), got);
    t('whoever dresses warmly before winter is pointed out', said(reds, 60, [2]), /^\w+ put something warm on. Only 1 of 5 Reds is dressed for the cold. Praise it now, and more may do it.$/); t('but not in spring, and not once most do', [...said(reds, 20, [2]), ...said(reds, 60, [1, 2, 3])], /^$/);
    t('the last of a people are told', said([...reds, p(8, 1, 110), p(9, 1, 115)], 20), /^Only 2 of the Blues are left. All of them are too old to have children.$/); t('and why no child comes', said([...Array(39)].map((_, i) => p(i, 0)).concat(p(40, 1)), 20), /^Only 1 of the Blues is left. One is enough here to have a child, but the island is full/);
  },
  async 'what they built'() {
    const w = Object.assign(Object.create(Works.prototype), { great: null, news: [], all: [] }), s = (id, long) => ({ id, x: 0, z: 0, doing: 1, long, since: 9, step: [1.63, 0], tribe: 0, works: 5, thing: { cells: [1], kinds: [{ from: 1 }] } }), watch = (all, t = 0) => w.watch(all, () => t !== null, () => true, 5);
    watch([s(1, 5)]); ok('what stood when the land was opened is no news', !w.news.length); watch([s(1, 5), s(2, 3)]); watch([s(1, 5), s(2, 4.2)]); watch([s(1, 5), s(2, 4.3)]); ok('what has grown large is told once', w.news.length === 1 && /^The \w+ keep building. Something for lying under, most of it their work, is 4 times as long as one person makes it. They like doing that because of you.$/.test(w.news[0].text.join('')), w.news);
    watch([s(3, 6)], null); ok('ruins are nobody\'s news', w.news.length === 1);
    w.all = [s(1, 6)]; ok('a tap finds it along its whole length, and not before it', [0, 4, 8].every(x => /^Made for lying under, of .*6 times as long/.test(w.at({ x, z: 0.5 }))) && !w.at({ x: -2.5, z: 0 }) && !w.at({ x: 4, z: 2.5 }), w.at({ x: 8, z: 0.5 }));
  },
  async 'news of who came through'() {
    const body = (strength, n, lack = 1, tribe = 0) => Array.from({ length: n }, (_, id) => ({ id, tribe, strength, wants: [0, 1, 2].map(k => strength < 0.6 && k === lack ? 1 : 0.1) })), home = [[0, 0]], act = (act, x = 4) => [{ act, step: 2 * 14400, x, z: 0, on: null }], dead = n => Array(n).fill({ what: 1, tribe: 0, with: 1, god: false, day: 5 });
    const after = ({ signs = [], tales = [], left = 8, homes = home, more = [] }) => { const n = new Needs(); n.watch(body(0.4, 8).concat(more), homes, [], [], 4); n.watch([...body(0.4, 2, 2), ...body(1, 5)], homes, [], [], 5); n.watch(body(1, left).concat(more), homes, signs, tales, 6); if (n.news.length) return 'too early'; n.watch(body(1, left).concat(more), homes, signs, tales, 9.5); return n.news.map(x => x.text.join('')).join(); };
    const t = (name, got, good) => ok(name, good.test(got), got);
    t('help is told, also from before the trouble was seen', after({ signs: act(9) }), /feet again. 8 of them were failing from hunger. Lately you made food grow by their home.$/);
    t('nothing is claimed that does not fit the need', after({ signs: act(7) }), /from hunger.$/); t('nor for the people next door', after({ signs: act(9, 8), homes: [[0, 0], [10, 0]], more: body(1, 2, 1, 1) }), /from hunger.$/);
    t('who left is not called lost', after({ left: 3 }), /feet again. 8 of them were failing from hunger.$/); t('heavy losses are no good news', after({ tales: dead(7), left: 1 }), /^Hunger has let go of the \w+. 7 of them died, 1 is left.$/);
  },
  async 'new land, by slip'() {
    const p = await open(await fresh()); await add(p, 4);
    await p.click('#more'); await p.locator('#menu button', { hasText: 'New land' }).dblclick(); await wait(700); ok('a double tap on New land counts once', await stones(p) === 16 && await untouched(p), await stones(p)); await reload(p); await wait(300);
    ok('the way back survives a reload', await untouched(p)); await menu(p, 'Bring my old land back'); await wait(700); ok('and brings the old land back', await stones(p) === 20, await stones(p));
  },
  async 'tapping twice where buttons change'() {
    const p = await open(await fresh()); await add(p, 4); await menu(p, 'Watch it all again'); await wait(900);
    const b = await p.locator('#now').boundingBox(); for (let i = 0; i < 2; i++) { await p.touchscreen.tap(b.x + b.width / 2, b.y + b.height / 2); await wait(90); }
    // On a very slow screen the taps come far enough apart to count as two presses, and the second starts another replay. That costs nothing.
    if (await p.isVisible('#now')) { await wait(1500); await p.click('#now'); }
    await p.waitForFunction(() => land.stones === 20, null, { timeout: 5000 }).catch(() => {}); ok('a double tap on Back to your land keeps the land', await stones(p) === 20 && !await untouched(p), await stones(p));
  },
  async 'after a crash'() {
    const p = await open(await fresh(), () => { const real = WebAssembly.instantiate; WebAssembly.instantiate = async (...a) => { const r = await real(...a), e = r.instance.exports; return { instance: { exports: { ...e, pass: n => { if (window.crash) { window.crash = false; throw Error('crash'); } e.pass(n); } } } }; }; });
    await add(p, 4); await menu(p, 'New land'); await wait(900); await add(p, 2); await p.evaluate(() => { window.crash = true; }); await p.waitForFunction(() => /by mistake/.test(document.getElementById('say').textContent));
    await p.evaluate(() => { const f = document.getElementById('more'); f.click(); setTimeout(() => f.click(), 40); setTimeout(() => f.click(), 200); }); await wait(1500);
    ok('it goes on from the last save', await stones(p) === 18, await stones(p)); const size = await db(p, "s => ({ r: s.get('first-land-before'), get result() { return this.r.result?.length; } })"); ok('and the land before is still whole', size > 10000, size);
  },
  async 'two tabs'() {
    const c = await fresh(), a = await open(c), b = await open(c); await add(b, 8); await a.bringToFront(); await wait(4800);
    ok('the older tab steps back', /another tab/.test(await text(a, 'say')), await text(a, 'say')); await b.close(); await a.click('#here'); await a.waitForFunction(() => land.stones === 24, null, { timeout: 5000 }).catch(() => {}); ok('and takes over with the newer land', await stones(a) === 24, await stones(a));
  },
  async 'closing at once'() {
    const p = await open(await fresh()); await add(p, 5); await reload(p); ok('stones dropped just before a reload are kept', await stones(p) === 21, await stones(p));
    await grab(p); await wait(4600); await p.goto('about:blank'); await p.goto(URL_); await awake(p); await wait(2500); await menu(p, 'Watch it all again');
    await p.waitForFunction(() => /ended/.test(document.getElementById('say').textContent), null, { timeout: 45000 }); ok('closed with something in the hand, the replay still matches', /exactly/.test(await text(p, 'say')), await text(p, 'say'));
  },
  async 'a damaged save'() {
    const p = await open(await fresh()); await add(p, 2); await p.goto('about:blank'); const q = await p.context().newPage(); await q.route('**/*', r => r.fulfill({ body: 'x' })); await q.goto(URL_);
    await db(q, "s => { s.get('first-land').onsuccess = e => { const b = e.target.result; b[b.length >> 1] ^= 4; s.put(b, 'first-land'); }; }"); await q.close(); await p.goto(URL_); await awake(p);
    ok('it is set aside and said so', /set aside/.test(await text(p, 'say')), await text(p, 'say')); const keys = await db(p, 's => s.getAllKeys()'); ok('it is still there', keys.some(k => k.startsWith('unopened')), keys);
  },
  async 'people'() {
    const p = await open(await fresh()); await wait(9000); await meet(p); ok('tapping somebody shows who they are', await p.isVisible('#card') && /of the (Red|Blue)s/.test(await text(p, 'who')), await text(p, 'who'));
    await p.waitForFunction(() => !document.getElementById('praise').disabled, null, { timeout: 60000 }); await p.click('#praise'); await wait(300); ok('praise is answered', / now (likes|loves|dislikes|doesn’t mind) /.test(await text(p, 'say')), await text(p, 'say'));
    await p.click('#heal'); await wait(300); if (await p.isEnabled('#carve')) { await p.click('#carve'); await wait(900); ok('carving is answered', /Carved in stone/.test(await text(p, 'say')), await text(p, 'say')); } else await p.click('#leave');
    await p.click('#pause'); const still = await p.evaluate(() => land.step); await wait(700); ok('a pause stops time', await p.evaluate(() => land.step) === still); await p.click('#pause'); await wait(600); ok('and lets it go on', await p.evaluate(() => land.step) > still); await p.click('#tale'); await wait(300); ok('the story opens', /Because of you[^]*What happened/.test(await text(p, 'sheet'))); await p.keyboard.press('Escape');
    for (const [x, y] of [[60, 300], [195, 330], [330, 420], [120, 500]]) { await p.mouse.click(x, y); await wait(60); } await wait(200); if (await p.isVisible('#card')) await p.click('#leave'); await wait(300);
    ok('looking away brings the tools back', !await p.isVisible('#card') && await p.isVisible('#tools')); await grab(p); await wait(700); await p.mouse.move(200, 300, { steps: 5 }); await p.mouse.up();
    await p.click('[data-power=stone]'); await wait(700); await p.click('[data-power=stone]'); await wait(700); { const was = await p.evaluate(() => land.deeds); await p.mouse.click(190, 420); await wait(300); const asked = await text(p, 'say'), early = await p.evaluate(() => land.deeds) > was; ok('a star asks before it falls', !early && /once more|dry land/.test(asked), asked); await p.mouse.click(190, 420); await wait(300); const said = await text(p, 'say'), came = await p.evaluate(() => land.deeds) > was; ok('a second tap on Stone calls a star', came ? /A star falls|saw you/.test(said) : /dry land/.test(said), said); } await p.click('[data-power=star]').catch(() => {}); await p.click('[data-power=hand]'); await wait(700);
    for (const power of ['rain', 'grow', 'bolt']) { const was = await p.evaluate(() => land.deeds); await p.click(`[data-power=${power}]`); await p.mouse.click(190, 420); await wait(200); ok(`${power} reaches the land`, await p.evaluate(() => land.deeds) > was); } { const hold = async () => { const was = await p.evaluate(() => land.deeds); await p.mouse.move(190, 420); await p.mouse.down(); await wait(1500); await p.mouse.up(); return await p.evaluate(() => land.deeds) - was; }; await p.click('[data-power=raise]'); ok('holding raises the ground on and on', await hold() > 2); await p.click('[data-power=raise]'); ok('a second tap digs instead', await p.isVisible('[data-power=dig]') && await hold() > 2); await p.click('[data-power=rain]'); ok('a storm follows the finger', await hold() > 2); } await wait(700); await p.click('#compare'); await wait(300); ok('the two peoples can be compared', /Reds[^]*Blues[^]*Take cover|Reds[^]*Blues[^]*Show/.test(await text(p, 'sheet'))); await p.keyboard.press('Escape'); await p.evaluate(() => land.carve(190, 420)); await wait(300); ok('a carved word reaches the land', await p.evaluate(() => land.carved) === 1);
    ok("all that counts as touching the land", !await untouched(p) && await p.evaluate(() => land.deeds) > 8);
    await reload(p); await wait(1500); await menu(p, 'Watch it all again'); await p.waitForFunction(() => /ended/.test(document.getElementById('say').textContent), null, { timeout: 60000 }); ok('all of it plays out the same again', /exactly/.test(await text(p, 'say')), await text(p, 'say'));
  },
  async 'a crash or another tab while meeting somebody'() {
    const c = await fresh(), p = await open(c, () => { const real = WebAssembly.instantiate; WebAssembly.instantiate = async (...a) => { const r = await real(...a), e = r.instance.exports; return { instance: { exports: { ...e, pass: n => { if (window.crash) { window.crash = false; throw Error('crash'); } e.pass(n); } } } }; }; });
    await meet(p); await wait(4600); await p.evaluate(() => { window.crash = true; }); await wait(800); ok('after a crash the way on is there', await p.isVisible('#more') && /by mistake/.test(await text(p, 'say')), await text(p, 'say'));
    await p.click('#more'); await wait(1200); await meet(p); const q = await open(c); await wait(4800); await p.bringToFront(); await p.waitForSelector('#here', { state: 'visible', timeout: 20000 }).catch(() => {}); ok('after a takeover too', await p.isVisible('#here') && /another tab/.test(await text(p, 'say')), await text(p, 'say')); await q.close();
  },
  async 'lands from older rules'() {
    const p = await open(await fresh()); await add(p, 2); await menu(p, 'New land'); await wait(700); await p.goto('about:blank'); const q = await p.context().newPage(); await q.route('**/*', r => r.fulfill({ body: 'x' })); await q.goto(URL_);
    await db(q, "s => { for (const k of ['first-land', 'first-land-before']) s.get(k).onsuccess = e => { const b = e.target.result; b[4] = 1; s.put(b, k); }; }"); await q.close(); await p.goto(URL_); await awake(p); await wait(600);
    const keys = await db(p, 's => s.getAllKeys()'); ok('both are kept aside', keys.filter(k => k.startsWith('unopened')).length === 2, keys); ok('and the menu does not offer one', !await untouched(p));
  },
  async 'a people that is gone'() {
    const sim = await openSimulator(fs.readFileSync(new URL('../target/wasm32-unknown-unknown/release/aimpire_web.wasm', import.meta.url))), left = () => sim.folk(LIVE).filter(q => q.tribe === 1); sim.begin(7);
    for (let i = 0; i < 400 && left().length; i++) { const q = left()[0]; sim.bolt([q.x, q.z]); sim.pass(120); } ok('nobody of the second people is left', !left().length, left().length);
    const c = await fresh(), p = await open(c); await p.goto('about:blank'); const q = await c.newPage(); await q.route('**/*', r => r.fulfill({ body: 'x' })); await q.goto(URL_); await db(q, '(s, b) => s.put(Uint8Array.from(b), "first-land")', [...sim.save()]); await q.close();
    await p.goto(URL_); await awake(p); const step = await p.evaluate(() => land.step); await wait(2500); ok('the land opens and time goes on', await p.evaluate(() => land.step) > step && !/didn’t wake/.test(await text(p, 'say')), await text(p, 'say'));
  },
  async 'a land where nobody is left'() {
    const sim = await openSimulator(fs.readFileSync(new URL('../target/wasm32-unknown-unknown/release/aimpire_web.wasm', import.meta.url))); sim.begin(7); for (let i = 0; i < 300; i++) sim.pass(960);
    const end = () => { for (let i = 0; i < 900 && sim.folk(LIVE).length; i++) { const q = sim.folk(LIVE)[0]; sim.bolt([q.x, q.z]); sim.pass(120); } }; end(); sim.wake(); ok('an age later there are others', sim.folk(LIVE).length === 16 && sim.gifts(LIVE).some(g => g.of >= 0)); end(); // the next ones are the fifth people at least
    const a = account(sim, LIVE); ok('the account is true', !sim.folk(LIVE).length && a.lived >= 16 && a.things.length > 0 && a.things.every(t => t.line.length), a);
    const c = await fresh(), p = await open(c); await p.goto('about:blank'); const q = await c.newPage(); await q.route('**/*', r => r.fulfill({ body: 'x' })); await q.goto(URL_); await db(q, '(s, b) => s.put(Uint8Array.from(b), "first-land")', [...sim.save()]); await q.close();
    await p.goto(URL_); await awake(p); await p.waitForSelector('#sheet'); ok('it opens by itself', /Nobody is left/.test(await text(p, 'stitle')), await text(p, 'stitle')); if (process.env.SHOTS) await p.screenshot({ path: `${process.env.SHOTS}/ended.png` });
    await wait(700); await p.click('.choice.gold'); await wait(900); const said = await text(p, 'say'), who = await p.evaluate(() => land.people); ok('new people wake, with a name of their own', /^The (Greens and the Roses|Roses and the Teals|Teals and the Greys) woke/.test(said) && who.length === 16, said, who.length); if (process.env.SHOTS) await p.screenshot({ path: `${process.env.SHOTS}/woke.png` });
    await wait(1500); ok('the land is still drawn', await p.evaluate(() => land.people.map(land.where).filter(Boolean).length) > 0); ok('the sheet stays away', !await p.isVisible('#sheet')); ok('and the gone ones leave the top bar', await p.locator('#tribes button:visible').count() === 2);
  },
  async 'a people forgets what you taught'() {
    const sim = await openSimulator(fs.readFileSync(new URL('../target/wasm32-unknown-unknown/release/aimpire_web.wasm', import.meta.url))); sim.begin(3); for (let i = 0; i < 180; i++) { sim.pass(960); const p = sim.folk(LIVE)[i % sim.folk(LIVE).length]; sim.praise(p.id, 1000); }
    const top = () => [...sim.tribe(LIVE, 0).yours].map((v, d) => [v, d]).sort((a, b) => b[0] - a[0])[0], [had, d] = top(); sim.forget(0, d); ok('the taste you taught is gone', had > 0.1 && Math.abs(sim.tribe(LIVE, 0).yours[d]) < 0.01, had, sim.tribe(LIVE, 0).yours[d]);
  },
  async 'how a people is fed'() {
    const spent = [0, 0, 8, 2, 0, 20, 0, 0, 0, 0, 0], yours = spent.map((_, d) => d === 5 ? 0.3 : 0), each = spent.map((n, d) => d === 5 ? 0.1 : d === 2 ? 0.5 : n ? 0.05 : null), r = reading({ share: 0.6, each }, { spent, yours });
    ok('what would feed them better is found', r.most.doing === 5 && r.better.doing === 2 && Math.abs(r.most.part - 2 / 3) < 1e-9, r); ok('and not from a try or two', !reading({ share: 0.6, each: each.map((v, d) => d === 2 ? 0.05 : d === 3 ? 2 : v) }, { spent: spent.map((n, d) => d === 3 ? 1 : n), yours }).better); ok('hours and days', lasts(0.5) === '12 hours' && lasts(1.5) === '1.5 days' && lasts(0) === 'nothing' && lasts(0.05) === '1 hour', lasts(0.05));
    const sim = await openSimulator(fs.readFileSync(new URL('../target/wasm32-unknown-unknown/release/aimpire_web.wasm', import.meta.url))); sim.begin(5); ok('nothing is said on the first day', sim.fare(LIVE, 0).share === null); for (let i = 0; i < 12 * 15; i++) sim.pass(960);
    for (const t of [0, 1]) { const f = sim.fare(LIVE, t); ok('a people that lives eats about what it uses', f.share > 0.5 && f.share < 1.1, f); ok('and no try gives less than nothing or a feast', f.each.every(v => v === null || v >= 0 && v < 20), [...f.each]); }
    // One people may live from bare hands, so three lands are asked, and each must have somebody who knows better.
    for (const seed of [5, 6, 7]) { if (seed > 5) { sim.begin(seed); for (let i = 0; i < 12 * 15; i++) sim.pass(960); } const best = [0, 1].map(t => Math.max(...sim.fare(LIVE, t).each)); ok('and the tries account for food', Math.max(...best) > 0.1, seed, best); }
  },
  async 'what goes from people to people'() {
    const did = { '0|1': [0, 3, 2, 0, 1], '1|0': [0, 0, 0, 4, 0], '0|2': [0, 2, 0, 0, 0] }, r = flows([0, 1, 2], (a, b) => ({ lately: did[`${a}|${b}`] ?? [0, 0, 0, 0, 0] }));
    ok('a gift goes to the other, what is taken comes to the taker', r.lines.length === 3 && r.lines.every(l => l.to !== l.from) && r.lines.filter(l => l.from === 0 && l.to === 1).length === 2 && r.lines.some(l => l.from === 0 && l.to === 2), r); ok('fights are told once', r.fights.length === 1, r.fights); const say = flown(r, [0, 1], { tribe: t => `the ${'ABC'[t]}s`, list: a => a.join(' and ') }, { feels: 0 }, { feels: 0 }); ok('every dot is put into words', /As gave something to the Bs/.test(say) && /Bs took something from the As/.test(say) && /fights/.test(say), say);
  },
  async 'several acts while time stands still'() {
    const p = await open(await fresh()); await wait(1500); await p.click('#pause'); await p.click('[data-power=grow]'); for (let i = 0; i < 3; i++) { await p.mouse.click(190, 420); await wait(120); } await p.click('[data-power=rain]'); await p.locator('#tribes button').nth(1).click(); await wait(700);
    ok('going to a people keeps the power in your hand', await p.getAttribute('[data-power=rain]', 'aria-pressed') === 'true'); await p.click('#pause'); await wait(2500); await p.click('#pause'); await wait(400); ok('the answer to them does not hide the next one', /Time stands still/.test(await text(p, 'say')), await text(p, 'say'));
  },
  async 'somebody to follow'() {
    const t = (day, what, who, w = 0, work = 0) => ({ day, tribe: 0, what, who, with: w, work, god: false }), tales = [t(3, 0, 20, 4), t(5, 0, 21, 4), t(20, 2, 20, 2, 9), t(40, 0, 30, 20), t(41, 0, 31, 20), t(50, 1, 31, 1), t(60, 1, 20, 3)], folk = [{ id: 21, age: 55 }, { id: 30, age: 20 }], l = life(tales, folk, 20);
    ok('a life is put together', l.born === 3 && l.parent === 4 && l.kids.length === 2 && l.kids[0].lives && !l.kids[1].lives && l.made.length === 1 && l.died.day === 60, l); ok('a child comes after them', heirs(tales, folk, 20).all[0].id === 30 && heirs(tales, [folk[0]], 20).all[0].id === 21 && heirs([tales[0], tales[1]], [folk[0]], 20).all[0].id === 21);
    const c = await fresh(), p = await open(c); await wait(1500); await meet(p); await p.click('#follow'); await wait(300); ok('you can follow somebody', /You follow/.test(await text(p, 'say')), await text(p, 'say')); const name = (await text(p, 'pal')).split(' ')[1].replace(',', ''); if (process.env.SHOTS) await p.screenshot({ path: `${process.env.SHOTS}/follow1.png` }); await p.click('#leave'); await wait(5000); if (process.env.SHOTS) await p.screenshot({ path: `${process.env.SHOTS}/follow2.png` });
    await p.reload(); await awake(p); await wait(700); ok('and still do after a reload', await p.isVisible('#pal') && (await text(p, 'pal')).includes(name), await text(p, 'pal')); await p.click('#pal'); await wait(500); ok('a tap goes to them', (await text(p, 'who')).startsWith(name), await text(p, 'who')); await p.click('#leave'); await wait(700);
    for (let i = 0; i < 40 && !await p.isVisible('#sheet'); i++) { await p.click('[data-power=bolt]'); const id = await p.evaluate(() => land.followed), at = id !== null && await p.evaluate(i => land.where(i), id); if (at) await p.mouse.click(at[0], at[1] + 22); await wait(700); } ok('when they die, their life is told', (await text(p, 'stitle')).startsWith(`The life of ${name}`), await text(p, 'stitle')); if (process.env.SHOTS) await p.screenshot({ path: `${process.env.SHOTS}/follow3.png` });
    await p.click('#shut'); await wait(300); ok('and then nobody is followed', !await p.isVisible('#pal'));
  },
  async 'what is open when you come back'() {
    const sim = ({ n = [9, 9], deep = 0, feels = 0, day = 30, ...more }) => ({ folk: () => n.flatMap((k, tribe) => Array.from({ length: k }, () => ({ tribe }))), homes: () => n.map(() => [0, 0]), sky: () => ({ year: 120 }), day: () => day, step: () => day * 14400, rift: () => deep ? { deep, group: [1] } : null, between: () => ({ feels }), omen: () => ({ earned: false, left: 0 }), tribe: () => null, legends: () => [], gifts: () => [], creeds: () => [], ...more });
    ok('a people of three comes first', /^Only 3 of the Blues are left. All of them are too old/.test(pending(sim({ n: [9, 3], deep: 1 }), 0)) && /^Only 1 is left on the whole land/.test(pending(sim({ n: [1] }), 0))); ok('then a split, winter, enemies', /may split/.test(pending(sim({ deep: 0.5, day: 70 }), 0)) && /^Winter comes in 15 days/.test(pending(sim({ day: 70, feels: -1 }), 0)) && /enemies/.test(pending(sim({ feels: -1 }), 0)), pending(sim({ day: 70 }), 0)); ok('and nothing if nothing is open', pending(sim({}), 0) === '' && pending(sim({ n: [0, 0] }), 0) === '');
  },
  async 'a place they hold to'() {
    const c = { tribe: 0, name: 7, x: 5, z: 5, moves: [1, 2, 3], who: 4, began: 10, since: 12, hold: 3, of: 9, harmed: -1, deep: 0.5 }, sim = more => ({ folk: () => Array.from({ length: 9 }, () => ({ tribe: 0 })), homes: () => [[0, 0]], sky: () => ({ year: 120 }), day: () => 30, step: () => 30 * 14400, rift: () => null, between: () => ({}), omen: () => ({}), tribe: () => null, legends: () => [], gifts: () => [], creeds: () => [{ ...c, ...more }] });
    ok('one that fades is an open matter', /^Only 3 of 9 grown Reds still hold to “.+”\. Kindness/.test(pending(sim(), 0)) && /You did harm/.test(pending(sim({ harmed: 25 }), 0)) && pending(sim({ hold: 8 }), 0) === '', pending(sim(), 0));
    const heap = { x: 5, z: 5, stones: 12, last: 20, held: 3, tribe: 0 }; ok('a heap says whose it is', /of the Reds. 12 stones/.test(about(heap, [c], 30)) && /3 still hold to/.test(about(heap, [], 30)) && /Nobody holds/.test(about({ ...heap, held: 0 }, [], 30)), about(heap, [c], 30)); ok('and its look grows more slowly than the count', pieces(1) === 1 && pieces(100) < 30 && pieces(1e5) === 90);
  },
  async 'a home becomes a place'() {
    const s = (x, long, doing = 1, since = 5) => ({ id: x, x, z: 0, long, doing, since, step: [0, 1] }), all = [s(1, 4), s(3, 2, 7, 40), s(50, 9)], w = new Places(), watch = (all, n = 6, day = 9) => w.watch(all, [[0, 0]], [n], day);
    ok('room is counted at home only', home(site(all, [0, 0]), 9) === '2 things stand at their home, the oldest for 40 days. Under the roof there is room for 6 of 9.' && /All of them/.test(home(site(all, [0, 0]), 6)) && /Nothing/.test(home(site([], [0, 0]), 6)), home(site(all, [0, 0]), 9));
    watch([s(1, 1)]); ok('what was so before is no news', !w.news.length); watch(all); watch(all); ok('a roof for everybody is, once', w.news.length === 1 && /All 6 Reds fit/.test(w.news[0].text.join('')), w.news); watch([s(1, 6)]); watch([s(1, 1)]); ok('and so is losing it', /room for 9 under a roof, there is room for 2/.test(w.news[1]?.text.join('')), w.news);
  },
  async 'one story of you and them'() {
    const read = (who, doing, feels, about = 0) => ({ who, about, doing, feels }), S = 14400, sim = more => ({ folk: () => Array.from({ length: 6 }, (_, id) => ({ id, tribe: 0, strength: 1 })), homes: () => [[0, 0]], tribe: () => ({ spent: [50, 10, 40] }), step: () => 40 * S, creed: () => [{ god: true, doing: 1, how: -0.5, many: 5 }], standing: () => [], tales: () => [{ what: 1, tribe: 0, with: 2, day: 35 }, { what: 1, tribe: 0, with: 2, day: 20 }],
      signs: () => [{ step: 10 * S, act: 7, on: null, tribe: 0, doing: 0, x: 0, z: 0, read: [read(1, 0, 1)] }, { step: 30 * S, act: 11, on: null, tribe: 0, doing: -1, x: 0, z: 0, read: [read(1, 1, -1), read(2, 1, -1), read(3, 1, -1, 2)] }], ...more });
    const c = chain(sim(), 0, 0), all = c?.links.join(' '); ok('the deed, what they took it for, what they hold and how they live', all === '10 days ago you called down a star. 2 of them took it to be about lying under cover. 5 of 6 believe today that you hate lying under cover. It takes up a tenth of their days. They have a roof for none of 6. Since then 1 died of want.' && c.heavy, all);
    ok('no story without a deed they still hold to', chain(sim({ creed: () => [] }), 0, 0) === null && chain(sim({ signs: () => [] }), 0, 0) === null); ok('and it is news once', chains(sim(), 0, [0]).length === 1);
  },
  async 'who comes after them'() {
    const t = (what, who, w) => ({ what, who, with: w, day: 1, tribe: 0 }), tales = [t(0, 1, 9), t(0, 2, 9), t(0, 3, 1), t(0, 4, 3)], at = ids => ids.map(id => ({ id, age: 20 })), next = ids => { const h = heirs(tales, at(ids), 1); return h.kin + h.all.map(p => p.id); };
    ok('children, then theirs, then whoever had the same parent', next([2, 3, 4]) === 'child3' && next([2, 4]) === 'grandchild4' && next([2]) === 'sibling2' && next([]) === 'sibling', next([2]));
  },
  async 'a land across the water'() {
    const side = 65, gap = 2, heights = new Float32Array(side * side).fill(-2), put = (x, z) => { heights[(z / gap + 32) * side + x / gap + 32] = 1; }; ok('no shore where there is only sea', shore({ side, gap, heights }) === null);
    for (let x = -10; x < 10; x += 2) put(x, 0); ok('home is not across the water', shore({ side, gap, heights }) === null && !beyond([10, -30])); for (let x = 46; x < 56; x += 2) for (const z of [-2, 0, 2]) put(x, z); const at = shore({ side, gap, heights });
    ok('the other shore is found', at?.[0] === 50 && at[1] === 0 && beyond(at), at); ok('and told once, early, while nobody lives there', glimpse(at, 4, false).length === 1 && !glimpse(at, 4, true).length && !glimpse(at, 20, false).length && !glimpse(false, 4, false).length);
  },
  async 'what they tell of you'() {
    const l = { step: 14400, day: 1, act: 3, on: 4, doing: 2, doer: 0, did: 0, hero: 1, whom: 4, about: 3, feels: 0.8, tell: 5, of: 9, saw: 0, best: 7, mouths: 2, alike: 3 }, sim = (...all) => ({ legends: () => all, step: () => 60 * 14400 }), who = words.name(4), like = d => words.DOINGS[d].like;
    const said = a => outlived(sim(a), 0, [0])[0]?.text.join(''), bent = { ...l, hero: 1, whom: 5 }; ok('a story is news once nobody who saw it is left and it was bent', said(bent) === `Nobody who saw it is alive, and 5 of 9 Reds still tell it. They say that you healed ${words.name(5)} because of ${like(3)}, as a great kindness. What really happened, 59 days ago: you healed ${who} while they were ${like(2)}.` && said({ ...bent, saw: 1 }) === undefined && said(l) === undefined, said(bent));
    ok('and once, though two peoples tell it', outlived(sim(bent), 0, [0, 1]).length === 1); ok('a reason is only wrong where you gave one', /never gave one/.test(truth(l, 60)) && wrong({ ...l, act: 0 }) === 'the reason' && /^That is how it was/.test(truth({ ...l, about: null }, 60)) && wrong({ ...l, feels: -0.8 }) === 'how it was' && !wrong({ ...l, act: 7, on: null, hero: 2 }), truth(l, 60));
    ok('the one most tell comes first, if it still names you', loudest(sim({ ...l, tell: 3 }, l), 0, 0).tell === 5 && !loudest(sim({ ...l, tell: 2 }), 0, 0) && !loudest(sim({ ...l, doer: 3 }), 0, 0)); ok('nobody knows who', /^They say that nobody knows who healed/.test(told({ ...l, doer: 1 })), told({ ...l, doer: 1 }));
  },
  async 'begging in vain'() {
    const c = { lack: 1, moves: [1, 1, 2], holds: 5, times: 113, came: 0, god: 0, last: 58 }, at = (...all) => ({ folk: () => [{ id: 1, tribe: 0 }], homes: () => [[3, 4]], step: () => 60 * 14400, creeds: () => [], customs: () => all }), p = pleas(at(c), 0);
    ok('a people that begs in vain is told', p.length === 1 && /^The Reds have begged for food 113 times\. Nothing ever came of it, and still they /.test(p[0].text.join('')) && p[0].power === 'grow' && p[0].at[0] === 3, p[0]?.text);
    ok('but not one that was heard, has stopped, or has hardly begun', ![{ came: 30 }, { last: 40 }, { times: 9 }].some(o => pleas(at({ ...c, ...o }), 0).length)); ok('and again only at the next round number', pleas(at({ ...c, times: 150 }), 0)[0].key === p[0].key && pleas(at({ ...c, times: 200 }), 0)[0].key !== p[0].key);
  },
  async 'the last page of a people'() {
    const T = (what, tribe, who, w = 0, day = 1, more = {}) => ({ what, tribe, who, with: w, day, work: 0, god: false, ...more }), tales = [T(0, 1, 7, 6), T(15, 0, 3, 1 << 5 | 2, 20, { work: 44 }), T(1, 1, 5, 2, 30, { god: true }), T(1, 1, 6, 2, 40), T(5, 1, 6, 0, 40)], folk = [{ id: 7, tribe: 0 }, { id: 3, tribe: 0 }];
    const sim = more => ({ tales: () => tales, folk: () => folk, signs: () => [{ act: 3, on: 5, tribe: 1, step: 14400 * 9 }], words: () => [{ sound: 44, doing: 2, use: 5 }], creeds: () => [], best: () => ({ thing: null }), legends: () => [], ...more }), p = known(sim(), 0, 1);
    ok('how long, who was last, and what you did', p.days === 40 && p.died === 2 && p.last.who === 6 && p.yours[0] === '1 of them died by your hand.' && p.yours[1] === 'You healed them once.', p); ok('what goes on in the others', p.on.length === 2 && p.on[0].startsWith(words.name(7)) && /The Reds still say/.test(p.on[1]), p.on);
    ok('no word that is no longer said', known(sim({ words: () => [] }), 0, 1).on.length === 1); ok('nobody who lives gets one', known(sim(), 0, 0) === null && gone(tales).length === 1);
  },
  async 'keeping a large land'() {
    let n = 0, size = 10; const kept = [], k = new Keeping({ bytes: () => Object.assign(new Uint8Array(size), [++n]), warn: () => {}, lost: () => {}, rest: 200, store: { claim: async () => {}, fetch: async () => undefined, keep: async all => { kept.push(all); return true; } } }); await k.open();
    await k.save(); await k.save(); ok('a small land is kept at once', kept.length === 2, kept.length); size = LARGE + 1; await k.save(); await k.save(); await k.save(); ok('quick acts on a large land share one save', kept.length === 3, kept.length);
    await wait(300); ok('which comes soon after', kept.length === 4, kept.length); await k.save(); await k.save(null, true); ok('leaving waits for nothing', kept.length === 5, kept.length); await wait(300); ok('and nothing is kept twice', kept.length === 5, kept.length);
    await k.save(); await k.save({ old: 1 }); ok('nor does putting a land aside', kept.length === 7 && kept[6].old === 1, kept.length);
  },
  async 'storage that fails'() {
    const p = await open(await fresh(), () => { const put = IDBObjectStore.prototype.put; window.fail = false; IDBObjectStore.prototype.put = function (...a) { const r = put.apply(this, a); if (window.fail) this.transaction.abort(); return r; }; });
    await p.evaluate(() => { window.fail = true; }); await add(p, 1); await wait(200); ok('a failed save is said', /aren’t saved/.test(await text(p, 'warn')), await text(p, 'warn'));
    await p.evaluate(() => { window.fail = false; }); await add(p, 1); ok('and tried again', await text(p, 'warn') === ''); await reload(p); ok('with nothing lost', await stones(p) === 18, await stones(p));
    await p.close(); const silent = await open(await fresh(), () => { IDBFactory.prototype.open = () => ({}); }); ok('storage that never answers does not stop the land', await stones(silent) === 16 && /won’t keep/.test(await text(silent, 'warn')), await text(silent, 'warn'));
  },
};
// Name a test to run only that one: node try.mjs storage. Every test stands alone, so two processes can share the work: node try.mjs 1/2 and 2/2.
const part = /^(\d)\/(\d)$/.exec(process.argv[2] ?? ''), runs = (name, i) => part ? i % +part[2] === +part[1] - 1 : name.includes(process.argv[2] ?? '');
for (const [i, [name, test]] of Object.entries(tests).entries()) if (runs(name, i)) try { await test(); } catch (e) { ok(name, false, e.message); } finally { for (const c of browser.contexts()) await c.close(); }
await browser.close(); server.close(); process.exit(bad ? 1 : 0);
