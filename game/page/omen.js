// The sun goes dark. When you may do it and how dark it is comes from the simulator; here is the button, the sight and the words.
import * as words from './words.js';

const ARMED = 7000; // milliseconds in which a second tap does it

/** What a people made of it: what they say, how many see it that way, and what it changed. `t` is a tale as world.js tells it. */
export function meaning(t) {
  const { good, them, said } = words.sun(t.with), many = t.work >> 8, of = t.work & 255;
  return { said, who: of < 2 ? '' : many >= of ? 'All of them see it that way.' : many > 1 ? `${many} of ${of} see it that way.` : 'Nobody else sees it that way.', then: them ? good ? `They think well of ${them} for it.` : `They hold it against ${them}.` : `They think you ${good ? 'like' : 'dislike'} it.` };
}

export class Dark {
  /** `button` is the power, `veil` what darkens the screen, `tales` gives what people made of earlier ones, and `tell` shows what they make of this. */
  constructor({ button, veil, look, say, act, tales, tell }) {
    Object.assign(this, { button, veil, look, say, act, tales, tell, until: 0, known: null, had: null });
    button.onclick = () => this.press();
  }

  press(now = performance.now()) {
    if (!this.now.can) return this.say(this.now.strong < this.now.takes ? 'Too few feel strongly about you now. Whoever was born here and loves or fears you counts.' : 'The sun is down. Wait for the day.');
    if (now > this.until) { this.until = now + ARMED; this.button.classList.add('armed'); return this.say('All of them will stop and look up, and each people decides for itself what it meant. Tap once more to do it.'); }
    this.until = 0; this.button.hidden = true; this.had = this.tales().at(-1)?.day ?? -1; this.act();
  }

  /** Five times a second. `live`: this is the land being played, not a replay. */
  watch(now, live, time = performance.now()) {
    if (live && this.had !== null) { const all = this.tales().filter(t => t.day > this.had); if (all.length) { this.had = null; this.tell(all); } }
    if (now.dark && this.veil.hidden) this.veil.style.setProperty('--under', `${this.button.parentElement?.getBoundingClientRect().bottom ?? 130}px`);
    this.now = now; this.look.dark = now.dark; this.veil.style.opacity = now.dark; this.veil.hidden = !now.dark;
    const ready = live && now.left <= 0 && !now.dark && (now.strong >= now.takes || !this.button.hidden && now.strong >= now.takes * 0.7);
    if (this.button.hidden === ready) { this.button.hidden = !ready; if (ready && this.known === false) this.say('So many who were born here love or fear you that you can darken the sun now.'); }
    if (live) this.known = ready; if (time > this.until) this.button.classList.remove('armed'); this.button.classList.toggle('not', ready && !now.can);
  }
}
