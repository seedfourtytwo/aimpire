// A home as a place: what stands there, how many fit under its roofs, and how old it is. Everything is counted from what stands.
import * as words from './words.js';

const RANGE = 10, FITS = 1.5, COVER = 1; // metres around a home that people use, and how many lie under one length of a roof, as in core/src/people
const cap = s => s[0].toUpperCase() + s.slice(1), days = n => n < 1 ? 'since today' : `for ${Math.floor(n)} day${n < 2 ? '' : 's'}`;

/** What stands at a home: { things, roofs, room, oldest }, or nothing. `standing` as world.js gives it. */
export function place(standing, [x, z]) {
  const near = s => { for (let k = 0; k < Math.max(1, Math.round(s.long)); k++) if (Math.hypot(s.x + s.step[0] * k - x, s.z + s.step[1] * k - z) < RANGE) return true; return false; }, own = standing.filter(near); if (!own.length) return null;
  const roofs = own.filter(s => s.doing === COVER); return { things: own.length, roofs: roofs.length, room: roofs.reduce((n, s) => n + Math.ceil(s.long * FITS), 0), oldest: Math.max(...own.map(s => s.since)) };
}

/** The same in words, for a people of so many. */
export function says(p, many) {
  if (!p) return 'Nothing stands at their home.';
  return `${p.things === 1 ? 'One thing stands' : `${p.things} things stand`} at their home, ${p.things === 1 ? `${days(p.oldest)} now` : `the oldest ${days(p.oldest)}`}. ${!p.roofs ? 'None of it is a roof.' : p.room >= many ? 'All of them fit under a roof.' : `Under the roof${p.roofs > 1 ? 's' : ''} there is room for ${p.room} of ${many}.`}`;
}

/** Tells when a whole people first fits under its roofs, and when it has lost most of that. */
export class Places {
  constructor() { this.clear(); }
  clear() { this.had = null; this.news = []; }
  watch(standing, homes, many, day) {
    const first = !this.had; this.had ??= []; this.news = this.news.filter(n => day - n.day < 6);
    homes.forEach((h, t) => {
      const old = this.had[t]; if (old && Math.hypot(h[0] - old.at[0], h[1] - old.at[1]) > 4) this.had[t] = undefined; // they moved: a new place, and no news
      const moved = !!old && !this.had[t], room = many[t] ? place(standing, h)?.room ?? 0 : 0, was = this.had[t] ??= { at: h, full: (first || moved) && many[t] > 0 && room >= many[t], most: room }, them = cap(words.tribe(t)); was.most = Math.max(was.most, room); if (!many[t]) return;
      if (!was.full && many[t] > 5 && room >= many[t]) { was.full = true; this.news.push({ key: `roofs${t}|${Math.floor(day)}`, day, at: h, tribe: t, worth: 9, text: [`All ${many[t]} ${words.tribe(t).slice(4)}`, ' fit under a roof at home now. Nobody planned that. It grew piece by piece.'] }); }
      else if (was.most >= 8 && room < was.most * 0.4) { this.news.push({ key: `bare${t}|${Math.floor(day)}`, day, at: h, tribe: t, worth: 9, text: [`${them} lost their shelter.`, ` Where there was once room for ${was.most} under a roof, there is room for ${room || 'nobody'} now.`] }); was.most = room; was.full = false; }
    });
  }
}
