// Uses the built page like a person would and checks that no land is ever lost. Needs Playwright; `node try.mjs`.
import { createRequire } from 'node:module';
import http from 'node:http';
import fs from 'node:fs';
const { chromium } = createRequire(import.meta.url)('playwright');
const html = fs.readFileSync(new URL('dist/index.html', import.meta.url));
const server = http.createServer((_, r) => r.setHeader('content-type', 'text/html').end(html)).listen(0), URL_ = `http://localhost:${server.address().port}/`;
const browser = await chromium.launch({ args: ['--use-gl=swiftshader', '--enable-unsafe-swiftshader'] });
let bad = 0; const ok = (name, good, ...got) => { if (!good) bad++; console.log(good ? 'ok  ' : 'FAIL', name, good ? '' : JSON.stringify(got)); };
const text = (p, id) => p.textContent('#' + id), stones = async p => parseInt(await text(p, 'count')), wait = ms => new Promise(r => setTimeout(r, ms));
const open = async (c, setup) => { const p = await c.newPage(); p.on('pageerror', e => ok('no page error', false, e.message)); if (setup) await p.addInitScript(setup); await p.goto(URL_); return awake(p); };
const awake = async p => { await p.waitForFunction(() => !document.body.classList.contains('waking') && document.getElementById('count').textContent, null, { timeout: 15000 }); return p; };
const add = async (p, n) => { for (let i = 0; i < n; i++) await p.click('#stone'); await wait(400); }, reload = async p => { await p.reload(); await awake(p); };
const grab = async p => { for (let y = 260; y < 560; y += 14) for (let x = 60; x < 340; x += 14) { await p.mouse.move(x, y); await p.mouse.down(); if (/Let go/.test(await text(p, 'say'))) return [x, y]; await p.mouse.up(); } throw Error('no stone found'); };
const db = (p, f, arg) => p.evaluate(`new Promise((yes, no) => { const r = indexedDB.open('aimpire', 1); r.onsuccess = () => { const t = r.result.transaction('worlds', 'readwrite'), s = t.objectStore('worlds'); const q = (${f})(s, ${JSON.stringify(arg ?? null)}); t.oncomplete = () => { r.result.close(); yes(q?.result); }; t.onerror = () => no(t.error); }; })`);
const fresh = () => browser.newContext({ viewport: { width: 390, height: 800 }, hasTouch: true });

const tests = {
  async 'new land, by slip'() {
    const p = await open(await fresh()); await add(p, 4);
    await p.dblclick('#fresh'); await wait(500); ok('a double tap on New land counts once', await stones(p) === 16 && /old land/.test(await text(p, 'fresh')), await stones(p), await text(p, 'fresh')); await reload(p); await wait(300);
    ok('the way back survives a reload', /old land/.test(await text(p, 'fresh'))); await p.click('#fresh'); await wait(500); ok('and brings the old land back', await stones(p) === 20, await stones(p));
  },
  async 'tapping twice where buttons change'() {
    const p = await open(await fresh()); await add(p, 4); await p.click('#again'); await wait(900);
    const b = await p.locator('#now').boundingBox(); for (let i = 0; i < 2; i++) { await p.touchscreen.tap(b.x + b.width / 2, b.y + b.height / 2); await wait(90); }
    // On a very slow screen the taps come far enough apart to count as two presses, and the second starts another replay. That costs nothing.
    if (await p.isVisible('#now')) { await wait(1500); await p.click('#now'); }
    await p.waitForFunction(() => /^20 /.test(document.getElementById('count').textContent), null, { timeout: 5000 }).catch(() => {}); ok('a double tap on Back to your land keeps the land', await stones(p) === 20 && !/old land/.test(await text(p, 'fresh')), await stones(p), await text(p, 'fresh'));
  },
  async 'after a crash'() {
    const p = await open(await fresh(), () => { const real = WebAssembly.instantiate; WebAssembly.instantiate = async (...a) => { const r = await real(...a), e = r.instance.exports; return { instance: { exports: { ...e, pass: n => { if (window.crash) { window.crash = false; throw Error('crash'); } e.pass(n); } } } }; }; });
    await add(p, 4); await p.click('#fresh'); await wait(700); await add(p, 2); await p.evaluate(() => { window.crash = true; }); await p.waitForFunction(() => /by mistake/.test(document.getElementById('say').textContent));
    await p.evaluate(() => { const f = document.getElementById('fresh'); f.click(); setTimeout(() => f.click(), 40); setTimeout(() => f.click(), 200); }); await wait(1500);
    ok('it goes on from the last save', await stones(p) === 18, await stones(p)); const size = await db(p, "s => ({ r: s.get('first-land-before'), get result() { return this.r.result?.length; } })"); ok('and the land before is still whole', size > 10000, size);
  },
  async 'two tabs'() {
    const c = await fresh(), a = await open(c), b = await open(c); await add(b, 8); await a.bringToFront(); await wait(4800);
    ok('the older tab steps back', /another tab/.test(await text(a, 'say')), await text(a, 'say')); await b.close(); await a.click('#here'); await a.waitForFunction(() => /^24 /.test(document.getElementById('count').textContent), null, { timeout: 5000 }).catch(() => {}); ok('and takes over with the newer land', await stones(a) === 24, await stones(a));
  },
  async 'closing at once'() {
    const p = await open(await fresh()); await add(p, 5); await reload(p); ok('stones dropped just before a reload are kept', await stones(p) === 21, await stones(p));
    await grab(p); await wait(4600); await p.goto('about:blank'); await p.goto(URL_); await awake(p); await wait(2500); await p.click('#again');
    await p.waitForFunction(() => /ended/.test(document.getElementById('say').textContent), null, { timeout: 45000 }); ok('closed while holding a stone, the replay still matches', /exactly/.test(await text(p, 'say')), await text(p, 'say'));
  },
  async 'a damaged save'() {
    const p = await open(await fresh()); await add(p, 2); await p.goto('about:blank'); const q = await p.context().newPage(); await q.route('**/*', r => r.fulfill({ body: 'x' })); await q.goto(URL_);
    await db(q, "s => { s.get('first-land').onsuccess = e => { const b = e.target.result; b[b.length >> 1] ^= 4; s.put(b, 'first-land'); }; }"); await q.close(); await p.goto(URL_); await awake(p);
    ok('it is set aside and said so', /couldn’t be opened/.test(await text(p, 'say')), await text(p, 'say')); const keys = await db(p, 's => s.getAllKeys()'); ok('it is still there', keys.some(k => k.startsWith('unopened')), keys);
  },
  async 'people'() {
    const p = await open(await fresh()), card = () => p.isVisible('#card'); await wait(9000);
    const meet = async () => { for (let i = 0; i < 40 && !await card(); i++) for (let y = 230 + i % 3 * 5; y < 600 && !await card(); y += 18) for (let x = 40; x < 360; x += 18) { await p.mouse.click(x, y); if (await card()) break; } };
    await meet(); ok('tapping somebody shows who they are', await card() && /of the (Red|Blue)s/.test(await text(p, 'who')), await text(p, 'who'));
    await p.waitForFunction(() => !document.getElementById('praise').disabled, null, { timeout: 60000 }); await p.click('#praise'); await wait(300); ok('praise is answered', / now (likes|loves|dislikes|doesn’t mind) /.test(await text(p, 'say')), await text(p, 'say'));
    await p.click('#leave'); ok('looking away brings the buttons back', !await card() && await p.isVisible('#again')); ok('praise counts as touching the land', /New land/.test(await text(p, 'fresh')));
    await reload(p); await wait(1500); await p.click('#again'); await p.waitForFunction(() => /ended/.test(document.getElementById('say').textContent), null, { timeout: 60000 }); ok('lives and praise play out the same again', /exactly/.test(await text(p, 'say')), await text(p, 'say'));
  },
  async 'a crash or another tab while meeting somebody'() {
    const c = await fresh(), p = await open(c, () => { const real = WebAssembly.instantiate; WebAssembly.instantiate = async (...a) => { const r = await real(...a), e = r.instance.exports; return { instance: { exports: { ...e, pass: n => { if (window.crash) { window.crash = false; throw Error('crash'); } e.pass(n); } } } }; }; });
    const meet = async q => { for (let i = 0; i < 9 && !await q.isVisible('#card'); i++) for (let y = 230 + i * 3; y < 600 && !await q.isVisible('#card'); y += 18) for (let x = 40; x < 360 && !await q.isVisible('#card'); x += 18) await q.mouse.click(x, y); };
    await meet(p); await wait(4600); await p.evaluate(() => { window.crash = true; }); await wait(800); ok('after a crash the way on is there', await p.isVisible('#fresh') && /by mistake/.test(await text(p, 'say')), await text(p, 'say'));
    await p.click('#fresh'); await wait(1200); await meet(p); const q = await open(c); await wait(4800); await p.bringToFront(); await wait(600); ok('after a takeover too', await p.isVisible('#here') && /another tab/.test(await text(p, 'say')), await text(p, 'say')); await q.close();
  },
  async 'lands from older rules'() {
    const p = await open(await fresh()); await add(p, 2); await p.click('#fresh'); await wait(700); await p.goto('about:blank'); const q = await p.context().newPage(); await q.route('**/*', r => r.fulfill({ body: 'x' })); await q.goto(URL_);
    await db(q, "s => { for (const k of ['first-land', 'first-land-before']) s.get(k).onsuccess = e => { const b = e.target.result; b[4] = 1; s.put(b, k); }; }"); await q.close(); await p.goto(URL_); await awake(p); await wait(600);
    const keys = await db(p, 's => s.getAllKeys()'); ok('both are kept aside', keys.filter(k => k.startsWith('unopened')).length === 2, keys); ok('and the button does not offer one', /New land/.test(await text(p, 'fresh')), await text(p, 'fresh'));
  },
  async 'storage that fails'() {
    const p = await open(await fresh(), () => { const put = IDBObjectStore.prototype.put; window.fail = false; IDBObjectStore.prototype.put = function (...a) { const r = put.apply(this, a); if (window.fail) this.transaction.abort(); return r; }; });
    await p.evaluate(() => { window.fail = true; }); await p.click('#stone'); await wait(500); ok('a failed save is said', /aren’t saved/.test(await text(p, 'warn')), await text(p, 'warn'));
    await p.evaluate(() => { window.fail = false; }); await add(p, 1); ok('and tried again', await text(p, 'warn') === ''); await reload(p); ok('with nothing lost', await stones(p) === 18, await stones(p));
    await p.close(); const silent = await open(await fresh(), () => { IDBFactory.prototype.open = () => ({}); }); ok('storage that never answers does not stop the land', await stones(silent) === 16 && /won’t keep/.test(await text(silent, 'warn')), await text(silent, 'warn'));
  },
};
// Name a test to run only that one: node try.mjs storage
for (const [name, test] of Object.entries(tests)) if (name.includes(process.argv[2] ?? '')) try { await test(); } catch (e) { ok(name, false, e.message); } finally { for (const c of browser.contexts()) await c.close(); }
await browser.close(); server.close(); process.exit(bad ? 1 : 0);
