// The bigger model that may help the Overwatcher to name and draw. It is off until you choose one, gets a few facts, and answers with words and lines.
// It can't reach the world: nothing here knows the simulator. To add another one, add an object with `ask` at the end.
import { TRAITS, sources } from './novel.js';
import { GRAINS } from './drawn.js';
import * as words from './words.js';

const KEY = 'first-land-helper', WAIT = 90000, MOST = 20; // milliseconds for an answer, and answers for one visit
const hosted = () => location.protocol === 'https:';

const RULES = `You help a god game. People with small, untrained minds live on an island and try things out. Nobody wrote a list of what they can make, so what they come up with has no name and no picture yet. You give it both.
Say only what the facts say. Name it for what it is or does, in plain lower-case English words, like "reed coal" or "fish basket". No fantasy names, no rituals, no meanings the people don't have.
"icon" is a list of 2 to 6 SVG path strings on a 24 by 24 square, for one pen with a 2 wide round stroke and no fill. Use only absolute M L H V C Q A Z. Draw what makes this one different, large and simple, from about 3 to 21. It must be readable at 24 pixels.
"missing": if the facts show something the game can't express yet, one short sentence on what could be added to its physics. Otherwise "".
Answer with one JSON object and nothing else.`;

const round = v => Math.round(v * 100) / 100;
/** What is asked about a new stuff. `real` is its colour, red, green and blue. */
export const aboutStuff = (o, real) => `${RULES}

A new stuff. Facts: ${JSON.stringify({ made_from: sources(o.stuff), baked: o.stuff.cooked > 0.5, better_than_its_parts: o.gains, used_for: o.uses.map(d => words.DOINGS[d].like), traits: Object.fromEntries(TRAITS.map((t, i) => [t, round(o.traits[i])])), colour: `#${real.map(v => v.toString(16).padStart(2, '0')).join('')}` })}

Form: {"name": "one to three words", "colour": "#rrggbb, close to the real one", "grain": one of ${JSON.stringify(GRAINS)}, "icon": ["M...", ...], "missing": ""}`;

/** What is asked about an invention: the cells as they stand, and what it gives. */
export function aboutThing(o) {
  const rows = []; for (let y = 10; y >= 0; y--) { const r = o.thing.cells.slice(y * 11, y * 11 + 11); if (r.some(Boolean)) rows.push(`y=${String(y).padStart(2)} ${r.map(c => c || '.').join('')}`); }
  return `${RULES}

An invention, seen from the side. Each digit is a cell of that stuff, a dot is empty. x counts from 0 at the left, y from 0 at the ground.
${rows.join('\n')}
Facts: ${JSON.stringify({ stuffs: Object.fromEntries(o.thing.kinds.map((k, i) => [i + 1, `${k.cooked > 0.5 ? 'baked ' : ''}${sources(k).join(' and ')}`])), used_for: words.DOINGS[o.doing].like, gives: { water: round(o.gave[0]), food: round(o.gave[1]), warmth: round(o.gave[2]) }, steps_to_get_here: o.steps })}

"parts" draws it in the world with at most 14 pieces: {"stuff": digit, "form": "rod" | "lump" | "sheet", "x": middle, "y": middle, "long": cells, "thick": cells, "turn": degrees from lying flat, "deep": -1.5 to 1.5 towards you}. A cell at column 3, row 0 has its middle at x 3.5, y 0.5. Cover nearly all cells with the right stuff and nearly no empty ones.

Form: {"name": "one to three words", "icon": ["M...", ...], "parts": [...], "missing": ""}`;
}

/** The object in an answer, also when a small model wrapped it in words. */
export function read(text) { const t = String(text).replace(/<think>[\s\S]*?<\/think>/g, ''), from = t.indexOf('{'), to = t.lastIndexOf('}'); if (from < 0 || to < from) throw Error('no answer in the right form'); return JSON.parse(t.slice(from, to + 1)); }

const HELPERS = {
  claude: {
    label: 'Claude', about: 'Uses your own Claude account. It asks you once.',
    async can() { if (typeof claude === 'undefined') return false; const use = claude.use('sample').then(s => { this.sample = s; }); await Promise.race([use, new Promise(r => setTimeout(r, 4000))]); return !!this.sample; }, // where nobody answers it would wait a minute
    async ask(text, signal) { const { text: said } = await this.sample(text, { signal, modelTier: 'default' }); return read(said); },
  },
  own: {
    label: 'A model on your computer', about: 'For example Qwen 9B in Ollama. Nothing leaves your computer.',
    async can() { return !hosted(); }, // a page on the web may not reach into your computer
    async ask(text, signal, { address, model }) {
      const r = await fetch(`${address.replace(/\/+$/, '')}/v1/chat/completions`, { method: 'POST', signal, headers: { 'content-type': 'application/json' }, body: JSON.stringify({ model, messages: [{ role: 'user', content: text }], response_format: { type: 'json_object' }, stream: false }) });
      if (!r.ok) throw Error(`it answered with error ${r.status}`); return read((await r.json()).choices?.[0]?.message?.content ?? '');
    },
  },
};

export class Helper {
  constructor() { this.asked = 0; this.set = { who: null, address: 'http://localhost:11434', model: 'qwen3.5:9b' }; try { Object.assign(this.set, JSON.parse(localStorage.getItem(KEY)) ?? {}); } catch { /* then nobody helps */ } }
  /** Who could help here: [{ id, label, about }]. */
  async choices() { const out = []; for (const [id, h] of Object.entries(HELPERS)) if (await h.can().catch(() => false)) out.push({ id, label: h.label, about: h.about }); return out; }
  choose(set) { Object.assign(this.set, set); try { localStorage.setItem(KEY, JSON.stringify(this.set)); } catch { /* asked again next time */ } }
  get name() { return HELPERS[this.set.who]?.label.replace('A model', 'the model') ?? null; }
  /** Asks the chosen one. Throws words that can be shown. */
  async ask(text) {
    const h = HELPERS[this.set.who]; if (!h || !await h.can().catch(() => false)) throw Error('nobody is chosen to help'); if (this.asked >= MOST) throw Error(`it has answered ${MOST} times on this visit, which is the most`); this.asked++;
    const stop = new AbortController(), late = setTimeout(() => stop.abort(), WAIT);
    try { return await h.ask(text, stop.signal, this.set); }
    catch (e) { console.warn(e); throw Error(stop.signal.aborted ? 'it took too long' : e.code === 'rate_limited' ? 'your account has no answers left for now' : e.code === 'not_granted' ? 'you didn’t allow it' : e instanceof TypeError ? 'it can’t be reached' : e instanceof SyntaxError ? 'the answer made no sense' : e.code ? 'it couldn’t answer' : e.message); }
    finally { clearTimeout(late); }
  }
}
