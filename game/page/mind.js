// Inside a head: what somebody imagines, what they expect of it, what comes of it, and what they have worked out. All of it is read from the running
// brain, and the land checks it. It decides nothing.
import { picture } from './things.js';
import * as words from './words.js';
import { DOING } from './icons.js';

const $ = id => document.getElementById(id);
const el = (tag, cls = '', ...inside) => { const e = document.createElement(tag); if (cls) e.className = cls; e.append(...inside.filter(x => x || x === 0)); return e; };
const pic = (thing, label) => { const c = el('canvas', 'pic'); c.width = c.height = 132; c.setAttribute('role', 'img'); c.setAttribute('aria-label', label); picture(c, thing); return c; };
/** What a rule is about, in the order of `Rule` in `core/src/people/insight.rs`. */
const ABOUT = ['Harder stuff', 'Heavier stuff', 'Stuff that lets water through', 'Stuff that grips', 'Stuff that is hard to tear', 'Stuff that burns well', 'Stuff you can eat', 'Stuff that bends', 'Making it longer', 'Putting something on top', 'Taking something off', 'Adding a lot at once'];
const LIKE = [['curious', 'curious', 'seldom curious'], ['playful', 'playful', 'serious'], ['stubborn', 'stubborn', 'easily swayed'], ['daring', 'daring', 'careful'], ['follows', 'quick to follow others', 'goes their own way']];
/** What somebody is like, strongest first, in a few words. */
export const character = n => LIKE.map(([k, more, less]) => [Math.abs(n[k]), n[k] > 0 ? more : less]).filter(l => l[0] > 0.35).sort((a, b) => b[0] - a[0]).slice(0, 3).map(([v, text]) => v > 0.75 && !/seldom|own way|quick|easily/.test(text) ? `very ${text}` : text);
/** A rule in words, and whether it is so. */
export function rule({ about, thinks, is }) {
  const helps = thinks > 0; return { text: `${ABOUT[about]} ${helps ? 'helps' : 'spoils it'}.`, right: is * thinks > 0, truth: is === 0 ? 'It makes no difference' : is * thinks > 0 ? 'True' : `Wrong, it ${is > 0 ? 'helps' : 'spoils it'}` };
}
/** How what came compares with what they expected. */
export function verdict(hope, came) {
  const off = came - hope; if (Math.abs(off) < 0.12) return came > 0.05 ? 'Better than all they had, and they saw it coming.' : 'Just as they expected.';
  return off > 0 ? came > 0.05 ? 'A surprise: far better than they expected.' : 'Less bad than they expected, but no better than what they have.' : came > 0.05 ? 'Better than what they had, but they hoped for more.' : 'They were wrong: it is worse than what they have.';
}

export class Mind {
  constructor(o) { Object.assign(this, o); this.key = ''; this.pick = null; this.known = new Map(); $('mind').querySelector('.shut').onclick = () => this.close(); }
  get open() { return this.who !== undefined; }
  look(who) { this.who = who; this.key = ''; this.pick = null; this.known.clear(); document.body.classList.add('inside'); $('mind').hidden = false; $('mind').scrollTop = 0; this.show(); $('mind').focus({ preventScroll: true }); }
  close() { if (!this.open) return; this.who = undefined; document.body.classList.remove('inside'); $('mind').hidden = true; this.closed?.(); }

  /** Called often. Draws only when there is something new. */
  show() {
    if (!this.open) return; const sim = this.sim(), which = this.which(), { who } = this, n = sim.nature(which, who); if (!n) return this.close();
    const t = sim.head(which, who), key = `${t?.count}|${t?.came}|${t?.lost}|${this.pick}|${Math.floor(sim.step(which) / 7200)}`; if (key === this.key) return; this.key = key;
    $('mname').textContent = `Inside ${words.name(who)}’s head`; const like = character(n); $('mlike').textContent = like.length ? `By nature ${words.list(like)}.` : 'Neither bold nor shy.';
    this.thought(t, sim, which); this.understood(t, n, sim, which);
  }

  thought(t, sim, which) {
    const { who } = this; if (!t) { $('mnow').replaceChildren(el('p', 'soft', 'They have not thought of anything new since you opened this land. Wait a moment.')); return; }
    const D = words.DOINGS[t.doing], most = Math.max(0.25, Math.abs(t.came ?? 0), ...t.ideas.flatMap(i => [Math.abs(i.hope), Math.abs(i.now)])), done = t.came !== null;
    const bar = (v, cls) => { const b = el('i', cls); b.style.left = `${50 + Math.min(0, v / most) * 50}%`; b.style.width = `${Math.max(2, Math.abs(v) / most * 50)}%`; return b; };
    const say = v => Math.abs(v) < 0.03 ? 'no better than what they have' : `${v > 0 ? 'better' : 'worse'} than what they have`;
    const tiles = t.ideas.map((idea, i) => {
      const li = el('li', i ? '' : 'tries', pic(sim.imagined(which, who, i), `An idea, made of ${words.madeOf(sim.imagined(which, who, i))}: they expect it to be ${say(idea.hope)}`), el('div', 'scale', bar(idea.hope, 'hope'), !i && done && bar(t.came, 'came')));
      if (!i) li.append(el('b', '', done || t.lost ? 'Tried' : 'Tries it')); if (idea.dreamt) li.append(el('span', 'you', 'Your dream')); return li;
    });
    $('mnow').replaceChildren(
      el('h3', '', `${done || t.lost ? 'Wanted' : 'Wants'} something better ${D.plain}`),
      el('p', '', t.blind ? 'This time they did not think about it and just tried something.' : `Imagined ${t.many} ${t.from ? 'ways to change what they have' : 'things to begin with'}. ${t.ideas.length > 2 ? 'These stood out, and the last seemed worst:' : ''}`),
      el('ol', 'ideas', ...tiles),
      el('p', 'key', el('i', 'hope'), ' what they expect ', done && el('i', 'came'), done && ' what came', el('span', '', 'left is worse than their best, right is better')),
      t.lost ? el('p', 'so soft', 'There was nothing to get where they tried it, so it taught them nothing.') : done ? el('p', 'so', t.blind ? t.came > 0.05 ? 'Luck: it is better than all they had.' : 'It is no better than what they have.' : verdict(t.ideas[0].hope, t.came)) : el('p', 'so soft', 'They are on their way to find out.'));
  }

  /** What they know about one doing. Reading it takes the simulator a moment, so it is kept until the next thought. */
  understood(t, n, sim, which) {
    const doing = this.pick ?? t?.doing ?? [...n.skill].indexOf(Math.max(...n.skill)), i = sim.insight(which, this.who, doing), rules = (i?.rules ?? []).filter(r => Math.abs(r.thinks) > 0.04).slice(0, 4);
    const tabs = words.DOINGS.map((D, d) => { const b = el('button', d === doing ? 'on' : ''); b.innerHTML = DOING[d]; b.append(el('i')); b.lastChild.style.width = `${Math.round(n.skill[d] * 100)}%`; b.setAttribute('aria-pressed', d === doing); b.setAttribute('aria-label', `${D.short}, practice ${Math.round(n.skill[d] * 100)} of 100`); b.title = D.short; b.onclick = () => { this.pick = d; this.show(); }; return b; });
    const skill = n.skill[doing], good = skill > 0.8 ? 'A master at it.' : skill > 0.55 ? 'Well practised.' : skill > 0.25 ? 'Some practice.' : 'Hardly any practice.';
    $('mknow').replaceChildren(el('h3', '', `What they worked out about ${words.DOINGS[doing].like}`), el('div', 'tabs', ...tabs),
      el('p', '', `${good} `, i?.judges != null ? `Of two ideas they pick the better one ${Math.round(i.judges * 100)} times in 100. Guessing would be 50.` : ''),
      rules.length ? el('ul', 'rules', ...rules.map(r => { const o = rule(r); return el('li', '', el('span', '', o.text), el('small', o.right ? 'right' : 'wrong', o.truth)); })) : el('p', 'soft', i ? 'No rule they are sure of yet.' : doing === 10 ? 'Whether food keeps shows only days later, so their rules about it cannot be checked at once.' : 'They have nothing for this yet.'));
  }
}

/** What two peoples hold to be so about what they do most, side by side, and whether it is so. Most of those asked must agree. Asking takes the
 * simulator a moment, so the answers come in one by one. */
export function science(sim, which, peoples, doings) {
  const box = el('div', 'science'), jobs = [];
  for (const d of doings.filter(d => d !== 10).slice(0, 4)) {
    const cells = peoples.map(() => el('div')), row = el('div', 'two', ...cells), part = el('section', '', el('h4', '', words.DOINGS[d].like.replace(/^./, c => c.toUpperCase())), row); part.hidden = true; box.append(part);
    peoples.forEach((t, n) => jobs.push(() => {
      const { asked, held } = sim.science(which, t, d), sure = asked > 1 ? held.map(h => ({ about: h.about, thinks: h.helps - h.spoils, is: h.isHelps - h.isSpoils, many: Math.max(h.helps, h.spoils) })).filter(h => h.many * 2 > asked).sort((a, b) => b.many - a.many).slice(0, 3) : [];
      cells[n].append(...sure.length ? sure.map(h => { const r = rule(h); return el('p', '', r.text, el('small', r.right ? 'right' : h.is ? 'wrong' : 'soft', r.truth)); }) : [el('p', 'soft', asked ? 'They don’t agree on anything yet.' : 'They know nothing of it.')]);
      if (sure.length) part.hidden = box.found = false;
    }));
  }
  const next = () => { if (!box.isConnected) return; const job = jobs.shift(); if (!job) return box.found === false || box.append(el('p', 'soft', 'Nothing yet that most of them agree on.')); job(); setTimeout(next, 30); };
  setTimeout(next, 200); return box;
}
