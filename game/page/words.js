// Words for the player. The people never see these: to them a doing is a number and a stuff is what their hands feel.

/** Said of somebody: what they are doing, what they are off to do, what a thing was for, what they like, and the shortest name for it. In the order of `core/src/craft/doings.rs`. */
export const DOINGS = [
  { now: 'carrying water in #', go: 'carry water in #', did: 'Carried water in', plain: 'for carrying water', like: 'carrying water', short: 'carry water' },
  { now: 'lying under #', go: 'lie down under #', did: 'Lay under', plain: 'for lying under', like: 'lying under cover', short: 'take cover' },
  { now: 'fishing from #, afloat', go: 'fish from #, afloat', did: 'Fished afloat from', plain: 'for fishing afloat', like: 'fishing afloat', short: 'fish afloat' },
  { now: 'striking at small animals with #', go: 'strike at small animals with #', did: 'Struck at small animals with', plain: 'for striking small animals', like: 'striking at small animals', short: 'strike prey' },
  { now: 'poking for roots and grubs with #', go: 'poke for roots and grubs with #', did: 'Poked for roots with', plain: 'for poking out roots and grubs', like: 'poking for roots', short: 'poke for roots' },
  { now: 'climbing on # to reach fruit', go: 'climb on # to reach fruit', did: 'Climbed for fruit on', plain: 'for climbing up to fruit', like: 'climbing for fruit', short: 'climb for fruit' },
  { now: 'dragging # through the shallows for fish', go: 'drag # through the shallows for fish', did: 'Dragged the shallows for fish with', plain: 'for dragging fish out of the shallows', like: 'dragging for fish', short: 'drag for fish' },
  { now: 'eating #', go: 'eat #', did: 'Ate', plain: 'for eating', like: 'eating strange things', short: 'eat odd things' },
  { now: 'burning #, to sit beside it', go: 'burn # and sit beside it', did: 'Burned', plain: 'for burning', like: 'burning things for warmth', short: 'burn' },
  { now: 'hanging # around the shoulders', go: 'hang # around the shoulders', did: 'Wore', plain: 'for wearing', like: 'wearing things', short: 'wear' },
  { now: 'leaving food with #', go: 'leave food with #', did: 'Tried to put food by with', plain: 'for putting food by', like: 'putting food by', short: 'put food by' },
];
/** What you call a thing by what they use it for. Only you do: they have words of their own. */
export const CALLED = ['vessel', 'roof', 'raft', 'hunting thing', 'digger', 'ladder', 'fish drag', 'strange dish', 'fuel', 'coat', 'larder'];
/** The maker of a thing found among what a gone people left, as long as nobody made anything of it. */
export const LOST = Math.fround(4294967295 - 65536);
/** "Nana's roof", after whoever `inventor` found. */
export const owned = (o, doing, self) => `${o.maker === LOST ? 'an old' : o.maker > 4e9 ? 'your' : o.maker === self ? 'their own' : `${name(o.maker)}’s`} ${CALLED[doing]}`;
const URGES = { 30: { now: 'eating food that was put by', go: 'eat food that was put by' }, 20: { now: 'drinking from the hand', go: 'drink from the hand' }, 25: { now: 'picking what can be eaten raw', go: 'pick what can be eaten raw' }, 21: { now: 'huddling up against the cold', go: 'huddle up against the cold' } };
const DEATHS = ['of thirst', 'of hunger', 'of cold', 'of old age', 'from a blow', 'from a fall', 'from an animal', 'in a fight with strangers'], TRIBES = ['Red', 'Blue', 'Gold', 'Violet', 'Green', 'Rose', 'Teal', 'Grey'];
/** A people's colour on every page. At most four live at once, and a land sees eight at most. */
export const COLOURS = ['#d2553f', '#4a68c4', '#d79a2b', '#8a5bb5', '#5c9440', '#d9769b', '#2f9a97', '#80858f'];
const STARTS = 'bdghklmnrstw', VOWELS = 'aeiou', syllable = s => STARTS[Math.floor(s / 5) % 12] + VOWELS[s % 5];
/** What a name of two words is for, as `number` in `web/src/names.rs` counts it. */
export function thing(what) { const n = Math.floor(what / 8); return ['you', tribe(n), 'their holy spot', 'a gift of yours', 'the fallen star', 'the sea that takes people'][what % 8]; }
/** How one of their sounds is written, the same as `spell` in `core/src/minds/tongue.rs`. */
export const spell = sound => syllable(Math.floor(sound / 60)) + syllable(sound % 60);

export const STUFFS = ['granite', 'flint', 'sand', 'clay', 'chalk', 'shell', 'salt', 'green stone', 'black sand', 'red earth', 'wood', 'reed', 'resin', 'fat', 'meat', 'bone', 'berries', 'water', 'hide', 'star iron'];
const FIRST = ['O', 'Ti', 'Ma', 'Ke', 'Su', 'Lo', 'Na', 'Be', 'I', 'Ru', 'Ha', 'Do', 'Ye', 'Pa'], LAST = ['na', 'ru', 'mi', 'to', 'la', 'ki', 'sha', 'ben', 'vo', 'ra', 'lun'];

/** People have no names for each other yet, so these are only for you. */
export const name = id => id === LOST ? 'somebody long gone' : id > 4e9 ? 'you' : FIRST[id % 14] + LAST[(id * 5 + Math.floor(id / 14)) % 11];
export const tribe = t => `the ${TRIBES[t]}s`;
export const list = all => all.length < 2 ? all.join('') : `${all.slice(0, -1).join(', ')} and ${all.at(-1)}`;

/** What a thing is made from. */
export function madeOf(thing, most = 3) {
  if (!thing) return 'nothing'; const count = {};
  for (const s of thing.cells) if (s) for (let n = 0; n < STUFFS.length; n++) if (thing.kinds[s - 1].from >> n & 1) count[n] = (count[n] ?? 0) + 1;
  return list(Object.entries(count).sort((a, b) => b[1] - a[1]).slice(0, most).map(([n]) => STUFFS[n])) || 'nothing';
}

/** How they are built, or '' if as usual. */
export const build = b => b < 0.87 ? 'small' : b > 1.13 ? 'big' : '';

export function doing(p, thing, called) {
  if (p.carried) return 'Too small to walk. Watching from an arm.';
  if (p.state === 3) return 'Running away!'; if (p.state === 4) return 'Going to look at what you gave them.'; if (p.state === 5) return 'Making moves that should bring what they lack.'; if (p.state === 8) return 'Adrift at sea, paddling for any shore they can see.'; if (p.state === 7) return p.iron ? 'Carrying home a piece of the fallen star.' : 'Off to where a star fell.'; if (p.state === 6) return 'Going to see those who live over there.'; if (p.state === 0 || p.doing < 0) return 'Thinking.';
  const it = called ?? `a thing of ${madeOf(thing, 2)}`, { now, go } = Object.fromEntries(Object.entries(URGES[p.doing] ?? DOINGS[p.doing % 20]).map(([k, v]) => [k, v.replace('#', it)]));
  if (p.lost) return `Trying to ${go}, but this is no place for it.`;
  return p.state === 1 ? `Off to ${go}.` : `${now[0].toUpperCase()}${now.slice(1)}.`;
}

/** What they tried last, what it gave, and why they did it. */
export function last(w, thing, line = () => []) {
  if (!w) return ['Hasn’t tried anything yet. Give them a moment.'];
  const gave = ['water', 'food', 'warmth'].map((n, i) => [n, w.gave[i]]), good = gave.filter(g => g[1] > 0.15).map(g => `${g[1] > 1.2 ? 'a lot of' : g[1] > 0.5 ? 'some' : 'a little'} ${g[0]}`);
  const cost = gave.filter(g => g[1] < -0.15).map(([n]) => n === 'water' ? 'left them thirstier' : n === 'warmth' ? 'left them colder' : w.doing === 7 ? 'made them ill' : 'tired them more than it fed them');
  const got = `It ${list([...(good.length ? [`gave ${list(good)}`] : []), ...cost]) || 'gave nothing'}`, how = w.changed ? w.better > 0.05 && good.length ? ', better than anything they had' : '' : '';
  // What you had a hand in goes on from version to version, so look back to where that began.
  const yours = w.treasured && line(w.grewFrom).find(o => o.given || o.dreamt || o.praised || o.carved), act = yours && (yours.given ? 'gave them' : yours.dreamt ? 'sent in a dream' : yours.praised ? 'praised' : 'carved');
  const what = w.changed ? w.grewFrom ? yours ? `a new version of what you ${act}` : w.shownBy !== null ? `their own version of what ${name(w.shownBy)} showed them` : 'a new version of what they had' : 'something entirely new' : line(w.work)[0]?.given ? 'what you gave them' : w.shownBy !== null ? `what ${name(w.shownBy)} showed them` : 'the same thing as before';
  // Food put by gives nothing on the day. What it is worth shows when somebody eats from it.
  const out = [`${DOINGS[w.doing].did} ${what}, made of ${madeOf(thing)}. ${w.doing === 10 && !good.length ? 'Only time will tell if that works.' : `${got}${how}.`}`];
  const why = []; if (w.whim) why.push('just a whim');
  else {
    if (w.need > 0.12) why.push('their body needed it'); if (w.puzzled > 0.05) why.push('it puzzles them'); if (w.belief > 0.05) why.push('they believe it goes well just now');
    if (w.liking > 0.08) why.push(w.likingFrom === 'god' ? 'you praised it' : w.likingFrom === null ? 'they like it' : `${name(w.likingFrom)} likes it`);
    if (!why.length) why.push('nothing better came to mind');
  }
  out.push(`Why: ${list(why)}.`); if (!w.whim && w.liking < -0.08) out.push(w.likingFrom === 'god' ? 'They did it although you scolded it.' : 'They did it although they don’t like it.');
  return out;
}

/** What they make of a word they have in mind. */
export function heard(h) {
  const who = h.from === null ? 'Read' : `Heard ${name(h.from)} call`;
  return `${who} “${spell(h.sound)}”${h.from === null ? ' in the ground' : ''}. ${h.doing < 0 ? 'No idea what it means.' : `${h.sure > 0.5 ? 'Knows' : h.sure > 0.2 ? 'Thinks' : 'Guesses'} it means ${DOINGS[h.doing].like}.`}`;
}
/** What happened while the days flew by, the most important first. */
export function meanwhile(tales, days) {
  const out = [], of = (what, t) => tales.filter(o => o.what === what && o.tribe === t), say = (worth, text) => out.push([worth, text]);
  for (const t of TRIBES.keys()) {
    const left = of(9, t)[0], died = of(1, t), born = of(0, t).length, fire = of(6, t), They = tribe(t).replace('the', 'The'); if (left) say(8, tale(left) + '.');
    if (of(5, t).length) say(9, `${They} are gone${died.length ? `, ${cause(died)}` : ''}.`); else if (died.length) say(3 + died.length, `${They} lost ${died.length}${died.length > 1 ? '; the most common cause was' : ', who died'} ${died.length > 1 ? cause(died).replace(/^(of|from) /, '') : cause(died)}.`);
    if (fire.length) say(2, `${They} ${fire.some(o => o.with) ? 'made fire' : 'brought fire home'}.`); if (born > 1) say(1, `${They} had ${born} children.`);
  }
  const better = tales.filter(o => o.what === 2).length; if (better) say(0, `${better} better way${better > 1 ? 's' : ''} to do things ${better > 1 ? 'were' : 'was'} found.`);
  const first = out.sort((a, b) => b[0] - a[0]).slice(0, 3).map(o => o[1]); // the gravest first
  return `${days < 2 ? 'Meanwhile' : `In ${days} days`}: ${first.join(' ') || 'nothing much happened.'}${out.length > 3 ? ' Story has the rest.' : ''}`;
}
const CUES = ['', 'when it rains', 'when it is cold', 'when it is hot', 'in strong wind', 'when nobody is near', 'in a crowd', 'when strangers are near', 'after you did something'];
/** What a belief says: "you hate climbing for fruit". */
export const belief = b => b.god ? `you ${b.how > 0 ? 'like' : 'hate'} ${DOINGS[b.doing].like}` : `${DOINGS[b.doing].like} goes ${b.how > 0 ? 'well' : 'badly'} ${CUES[b.cue]}`.trim();
/** Whether they are right. Only you can see it. */
export const right = b => ({ 1: 'True.', '-1': 'Wrong, the opposite is so.', 0: 'It makes no difference.' })[b.so] ?? '';

/** Why people were lost: "of hunger", from the most common cause. */
/** The same where there may be several: " of hunger", ", most of hunger", or nothing if no cause stands out. */
export function causes(deaths) { const top = cause(deaths), n = deaths.filter(t => DEATHS[t.with] === top).length; return n === deaths.length ? ` ${top}` : n * 2 > deaths.length ? `, most ${top}` : ''; }
export function cause(deaths) { const n = {}; for (const t of deaths) n[t.with] = (n[t.with] ?? 0) + 1; const top = Object.entries(n).sort((a, b) => b[1] - a[1])[0]; return top ? DEATHS[top[0]] : ''; }

/** What they expect of you. */
export const trust = t => t > 0.5 ? 'adores you' : t > 0.15 ? 'trusts you' : t > -0.15 ? 'doesn’t know what to think of you' : t > -0.5 ? 'is wary of you' : 'is afraid of you';
export const trusts = t => t > 0.4 ? 'They adore you' : t > 0.12 ? 'They trust you' : t > -0.12 ? 'They don’t know what to think of you' : t > -0.4 ? 'They are wary of you' : 'They fear you';

// What you did, in the order of `Act` in `core/src/people/signs.rs`.
const ACTS = [w => `praise ${w}`, w => `scold ${w}`, w => `pick up ${w}`, w => `heal ${w}`, w => `hurt ${w}`, w => `kill ${w}`, () => 'carve a stone', () => 'send rain', () => 'throw lightning', () => 'make plants grow', () => 'move the ground', () => 'call down a star'];
/** What everybody took your last act for: one short line, and the most common reading first. */
export function sign(s) {
  const n = s.read.length, saw = `saw you ${ACTS[s.act](s.on === null ? 'somebody' : name(s.on))}`; if (!n) return '';
  const groups = {}; for (const r of s.read) { const own = r.about === 0 && r.who === s.on, key = r.about === 2 ? 'the spot' : `${DOINGS[r.doing].like}`; (groups[key] ??= []).push(r.who); }
  const said = Object.entries(groups).sort((a, b) => b[1].length - a[1].length).slice(0, 2).map(([about, who]) => `${who.length === 1 ? `${name(who[0])} thinks` : `${who.length} think`} it was about ${about === 'the spot' ? 'that spot' : about}`);
  return `${n === 1 ? name(s.read[0].who) : n} ${saw}. ${said.join(', ')}.`.replace(/, ([^,]*)$/, ' and $1');
}

/** What somebody gets more of now: "food", or "water and food". */
export const gets = g => list(['water', 'food', 'warmth'].filter((_, i) => g[i] > 0.15));

/** The same acts, looking back. */
export const past = s => { const w = s.on === null ? 'somebody' : name(s.on); return ['praised ' + w, 'scolded ' + w, 'picked up ' + w, 'healed ' + w, 'hurt ' + w, 'killed ' + w, 'carved a stone', 'sent rain', 'threw lightning', 'made plants grow', 'moved the ground', 'called down a star'][s.act]; };

/** What a thing gave, in a few words. Of what keeps food it is how long the food stayed good, four days for each point. */
export function gave(g, doing) { if (doing === 10) { const n = Math.round(g[1] * 4); return n ? `Kept food good for about ${n} day${n > 1 ? 's' : ''}` : 'Nobody has eaten from it yet'; } const all = ['water', 'food', 'warmth'].map((n, i) => [n, g[i]]).filter(x => x[1] > 0.15).map(([n, v]) => `${v > 1.2 ? 'a lot of' : v > 0.5 ? 'some' : 'a little'} ${n}`); return all.length ? `Gave ${list(all)}` : 'No good yet'; }

const MOVES = ['raise their arms', 'bow', 'stamp', 'turn round', 'sway', 'crouch', 'beat the ground'];
const times = n => n === 1 ? 'once' : n === 2 ? 'twice' : `${n} times`;
/** The moves in words: "bow, turn round and stamp". The same move again is said as such. */
export const moves = m => { const out = []; for (const k of m) { const last = out.at(-1); if (last?.k === k) last.n++; else out.push({ k, n: 1 }); } return list(out.map(({ k, n }) => `${MOVES[k]}${n > 1 ? ` ${times(n)}` : ''}`)); };

export const BEASTS = ['a hare', 'a deer', 'an ox', 'a wolf'];
/** What one did to people of another tribe, by its place in `core/src/people/strangers.rs`, and what two peoples became: enemies, neither, friends. */
export const DEALT = ['walked past', 'showed something to', 'gave food to', 'took food from', 'drove off somebody of', 'tried in vain to take something from', 'tried to drive off somebody of', 'gave a piece of the star to', 'took a piece of the star from'], MOODS = ['have become enemies', 'have made their peace with each other', 'have become friends', 'are no longer friends'];
/** What a people took the dark sun to be about: { good, them, said }. `with` is a doing, or 16 and up for another people; 32 more if it was a blessing. */
export function sun(w) {
  const good = w >= 32, about = w % 32, them = about >= 16 ? tribe(about - 16) : null;
  return { good, them, said: them ? good ? `the sun went dark to bless ${them}` : `the sun went dark because of ${them}` : `the sun went dark to ${good ? 'praise' : 'warn them of'} ${DOINGS[about].like}` };
}
const omen = t => `${tribe(t.tribe).replace('the', 'The')} said that ${sun(t.with).said}`;
/** One act in a line, in the order of `core/src/people/signs.rs`: who did it, which act, and to whom, if anybody. */
export const deed = (who, act, whom) => { const at = ['praised', 'scolded', 'lifted up', 'healed', 'hurt', 'killed'][act], alone = { 6: 'carved a stone', 7: 'made it rain', 8: 'sent lightning', 9: 'made plants spring up', 10: 'moved the ground', 11: 'brought down a star', 12: 'darkened the sun' }[act]; return at ? `${who} ${at} ${whom || 'somebody'}` : `${who} ${alone}${whom ? ` ${act === 8 ? 'against' : 'for'} ${whom}` : ''}`; };
/** What goes on, and what you may do, as the people tell them apart, in the order of `core/src/people/guess.rs`. */
export const WHEN = ['at any time', 'when they are thirsty', 'when they are hungry', 'when they are cold', 'when they ask for water', 'when they ask for food', 'when they ask for warmth or mercy', 'when one of them is dying', 'when they make something better', 'after trouble with strangers', 'right after something else you did'], COMES = ['rain', 'plants that spring up', 'kindness from you', 'harm from you', 'your hand in things'];
/** What they worked out about you: sixteen for each kind of act, and when. */
export const reckons = w => `${(w >> 4) === 3 ? 'have learnt to fear' : 'now count on'} ${COMES[w >> 4]} ${WHEN[w & 15]}`;
/** What became of somebody the sea gave back: see `shore` in world.js. */
export function landed(t) {
  const where = t.beyond ? 'beyond the sea' : 'on the shores of home', them = tribe(t.tribe);
  if (t.back) return `came back across the sea and lives with ${them} again`;
  if (!t.work) return `came ashore ${where} and lives with ${them} now`;
  const whose = t.others ? ', not far from where others live,' : !t.before ? ', where nobody had ever lived,' : t.beyond ? ', where nobody lives any more,' : '';
  return `came ashore ${where}${whose} and made a home there. ${t.with === t.tribe ? `That is the home of ${them} now` : `They are ${them} now`}`;
}

/** One tale in a line. */
export function tale(t) {
  const who = name(t.who), them = tribe(t.tribe), They = them[0].toUpperCase() + them.slice(1);
  return [() => `${name(t.with)} has a child, ${who}`, () => `${who} died ${DEATHS[t.with]}${t.god ? ', by your hand' : ''}`, () => `${who} found something better ${DOINGS[t.with].plain}`, () => `${They} saw ${tribe(t.with)} nearby`, () => `${They} ran out of ${t.with ? 'food' : 'water'} and moved their home`, () => `The last of ${them} is gone`, () => t.with ? `${who} rubbed wood until it caught fire` : `${who} brought fire home`, () => `The last fire of ${them} went out`, () => `${who} brought down ${BEASTS[t.with]}`, () => `${who} and ${t.work - 1 || 'nobody'} other${t.work === 2 ? '' : 's'} left ${tribe(t.with)} and are a people of their own now, ${them}`, () => `${who} ate from food that ${t.with === t.who ? 'they had put by themselves' : `${name(t.with)} had put by`}, the first of ${them} to do so`, () => `${who} of ${them} ${DEALT[t.with & 15]} ${tribe(t.with >> 4)}`, () => `${They} and ${tribe(t.with >> 3)} ${MOODS[t.with & 7]}`, () => `It became the custom of ${them} to ${moves([Math.floor(t.work / 49), Math.floor(t.work / 7) % 7, t.work % 7])}, hoping for ${['rain', 'food', 'warmth', 'your mercy'][t.with]}. ${who} began it`, () => omen(t), () => `${They} now say “${spell(t.work)}” for ${DOINGS[t.with & 31].like}, as ${tribe(t.with >> 5)} do`, () => `${who} fetched ${t.with ? 'a piece' : 'the last piece that lay there'} of a fallen star for ${them}`, () => `${They} go by what ${who} says and does now`, () => `${They} woke among what others had left behind`, () => `At least half of ${them} hold to one place now and call it “${spell(t.work)}”${t.with ? `. They have it from ${tribe(t.with - 1)}` : `. ${who} began it`}`, () => `${They} gave up “${spell(t.work)}”${t.god ? ', after the harm you did there' : '. Too few still held to it'}`, () => `${They} ${reckons(t.with)}`, () => `${They} no longer count on ${COMES[t.with >> 4]} ${WHEN[t.with & 15]}`, () => `The wind carried ${who} of ${them} out to sea, out of sight of any shore`, () => `${who}${t.with === t.tribe ? '' : ` of ${tribe(t.with)}`} ${landed(t)}`, () => `Nobody alive saw how ${deed('you', t.with, t.who ? name(t.who - 1) : '')}, and half of ${them} still tell of it`, () => `${They} made up a name for ${thing(t.with)}, “${spell(Math.floor(t.work / 3600))} ${spell(t.work % 3600)}”`][t.what]();
}

const BLOCKS = [[190, 186, 178], [186, 160, 128], [236, 232, 220], [240, 238, 236], [200, 112, 72], [214, 216, 220], [128, 130, 136], [34, 32, 32], [214, 176, 92], [176, 96, 84]], RUST = { 4: [40, 130, 110], 5: [70, 62, 58], 6: [156, 62, 34] };
/** The colour of a stuff, from what is in it: 0 to 255. Rust stains, char blackens. */
export function colour({ of, cooked, foul, from }) {
  if (from >> 19 & 1) return [196, 206, 224]; const c = [0, 0, 0]; let n = 0; const add = (rgb, k) => { if (k > 0) { rgb.forEach((v, i) => { c[i] += v * k; }); n += k; } }, organic = of[7] + of[8] + of[9], metal = of[4] + of[5] + of[6], rusty = of[11] > 0.15 * metal;
  for (const i of [0, 1, 2, 3]) add(BLOCKS[i], of[i]); for (const i of [4, 5, 6]) add(rusty ? RUST[i] : BLOCKS[i], of[i] * (rusty ? 7 : 1.5));
  add(of[10] > 0.3 * organic ? cooked > 0.5 ? [140, 88, 56] : [168, 126, 78] : BLOCKS[7], of[7] * (of[10] > 0.3 * organic ? 1.6 : 5));
  add(BLOCKS[8], of[8] * 1.4); add(cooked > 0.5 ? [126, 78, 48] : BLOCKS[9], of[9] * 1.3); if (n < 1e-6) return [90, 140, 170];
  return c.map((v, i) => Math.round(v / n * (i === 1 ? 1 : 1 - 0.35 * foul)));
}

const given = o => o.gave[0] + o.gave[1] + o.gave[2], LEAP = 0.3; // more than anything before it, by this much, is a leap
/** Whose thing it is, and since when: whoever made the biggest leap in what it is used for, or the first step there. `line` has the oldest first. */
export function inventor(line, doing) {
  const own = line.filter(o => o.doing === doing); if (!own.length) return line.at(-1); let best = own[0], most = LEAP, top = given(own[0]);
  for (const o of own.slice(1)) { const up = given(o) - top; if (up > most) { most = up; best = o; } top = Math.max(top, given(o)); }
  return best;
}

/** How two peoples stand to each other, and what they do to each other lately. */
export function between(a, b, [s, t]) {
  if (a.feels === null && b.feels === null) return 'They have never met.';
  const x = a.feels ?? 0, y = b.feels ?? 0, both = (x + y) / 2, side = n => `${tribe(n).slice(4)}`;
  // "Each other" only where both do it; otherwise say who.
  const WAYS = [['show each other things', 'show them things'], ['give each other things', 'give them things'], ['take each other’s things', 'take their things'], ['drive each other off', 'drive them off']];
  const often = WAYS.map(([each, them], n) => { const p = a.lately[n + 1], q = b.lately[n + 1]; return { much: p + q, text: Math.min(p, q) >= 1 ? each : them, by: Math.min(p, q) >= 1 ? 'both' : p > q ? s : t }; }).filter(o => o.much >= 2).sort((p, q) => q.much - p.much).slice(0, 2);
  const [more, less] = x > y ? [s, t] : [t, s], how = Math.abs(x - y) > 0.5 && Math.max(x, y) > 0.1 ? `The ${side(more)} like ${tribe(less)} more than they are liked` : both > 0.4 ? 'They are friends' : both < -0.4 ? 'They are enemies' : both > 0.1 ? 'They get along' : both < -0.1 ? 'They don’t trust each other' : 'They hardly care about each other';
  const done = [s, t, 'both'].map(by => [by, often.filter(o => o.by === by).map(o => o.text)]).filter(o => o[1].length).map(([by, all]) => `${by === 'both' ? 'they' : `the ${side(by)}`} ${list(all)}`);
  return `${how}${done.length ? `: lately ${done.join(', and ')}` : ''}.`;
}
