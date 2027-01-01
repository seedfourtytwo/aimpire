// Every sound is made here on the spot, from noise and a few tones. Nothing is played before the first touch, and one button silences it all.
const KEY = 'first-land-quiet', SCALE = [0, 3, 5, 7, 10, 12]; // five notes that always go together

export class Sound {
  constructor() { try { this.off = localStorage.getItem(KEY) === '1'; } catch { this.off = false; } addEventListener('pointerdown', () => this.start(), { passive: true }); this.next = 0; }

  start() {
    if (this.off) return; if (this.ac) { if (this.ac.state === 'suspended' && !document.hidden) this.ac.resume(); return; }
    const AC = window.AudioContext ?? window.webkitAudioContext; if (!AC) return; const ac = this.ac = new AC(); this.out = ac.createGain(); this.out.gain.value = 0.5; const soft = ac.createDynamicsCompressor(); this.out.connect(soft).connect(ac.destination);
    const n = ac.sampleRate * 3, b = this.noise = ac.createBuffer(1, n, ac.sampleRate), d = b.getChannelData(0); for (let i = 0; i < n; i++) d[i] = Math.random() * 2 - 1;
    this.sea = this.hum(420, 0.5, 0.05); this.rain = this.hum(2600, 0.4, 0); this.fire = this.hum(900, 1.5, 0);
    addEventListener('visibilitychange', () => document.hidden ? ac.suspend() : this.off || ac.resume());
  }
  toggle() { this.off = !this.off; try { localStorage.setItem(KEY, this.off ? '1' : '0'); } catch { /* asked again next time */ } if (this.off) this.ac?.suspend(); else { this.start(); this.ac?.resume(); } }

  /** Noise that goes on for ever, around one pitch. */
  hum(pitch, sharp, loud) { const { ac } = this, s = ac.createBufferSource(), f = ac.createBiquadFilter(), g = ac.createGain(); s.buffer = this.noise; s.loop = true; f.type = 'bandpass'; f.frequency.value = pitch; f.Q.value = sharp; g.gain.value = loud; s.connect(f).connect(g).connect(this.out); s.start(); return g.gain; }
  /** One tone that fades: from one pitch to another, in hertz and seconds. */
  tone(from, to, long, loud, type = 'sine', late = 0) { const { ac } = this, t = ac.currentTime + late, o = ac.createOscillator(), g = ac.createGain(); o.type = type; o.frequency.setValueAtTime(from, t); o.frequency.exponentialRampToValueAtTime(Math.max(20, to), t + long); g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(loud, t + Math.min(0.02, long / 4)); g.gain.exponentialRampToValueAtTime(0.0001, t + long); o.connect(g).connect(this.out); o.start(t); o.stop(t + long + 0.05); }
  /** A burst of noise: a thud, a splash, a crack. */
  burst(pitch, to, long, loud, type = 'lowpass', late = 0) { const { ac } = this, t = ac.currentTime + late, s = ac.createBufferSource(), f = ac.createBiquadFilter(), g = ac.createGain(); s.buffer = this.noise; f.type = type; f.frequency.setValueAtTime(pitch, t); f.frequency.exponentialRampToValueAtTime(to, t + long); g.gain.setValueAtTime(loud, t); g.gain.exponentialRampToValueAtTime(0.0001, t + long); s.connect(f).connect(g).connect(this.out); s.start(t, Math.random() * 2); s.stop(t + long); }

  play(what, size = 1) {
    if (this.off || !this.ac || this.ac.state !== 'running') return; const note = i => 392 * 2 ** (SCALE[i % 6] / 12);
    ({
      tap: () => this.tone(620, 760, 0.07, 0.06), take: () => { this.tone(240, 520, 0.16, 0.14); this.burst(900, 2200, 0.12, 0.05, 'bandpass'); }, throw: () => this.burst(500, 1800, 0.3, 0.12, 'bandpass'),
      thud: () => { this.burst(260, 60, 0.3, 0.5 * size); this.tone(90, 40, 0.22, 0.4 * size); }, splash: () => this.burst(1800, 400, 0.5, 0.25 * size, 'bandpass'),
      praise: () => [0, 2, 4].forEach((n, i) => this.tone(note(n), note(n), 0.7, 0.11, 'triangle', i * 0.09)), scold: () => { this.tone(196, 150, 0.35, 0.16, 'triangle'); this.tone(147, 110, 0.5, 0.14, 'triangle', 0.14); },
      heal: () => [0, 1, 3, 5].forEach((n, i) => this.tone(note(n) * 2, note(n) * 2.01, 0.9, 0.06, 'sine', i * 0.1)), grow: () => [0, 1, 2, 3, 4, 5].forEach((n, i) => this.tone(note(n), note(n) * 1.02, 0.35, 0.05, 'triangle', i * 0.06)),
      bolt: () => { this.burst(6000, 200, 0.35, 0.7); this.burst(300, 50, 2.2, 0.5, 'lowpass', 0.12); }, shower: () => this.burst(2400, 900, 1.6, 0.08, 'bandpass'),
      carve: () => [0, 0.16, 0.3, 0.5].forEach(t => { this.burst(5200, 2600, 0.05, 0.3, 'bandpass', t); this.tone(1900, 1500, 0.06, 0.05, 'square', t); }),
      dark: () => { this.tone(98, 49, 5, 0.3, 'triangle'); this.tone(147, 73, 6, 0.16, 'sine', 0.3); this.burst(300, 60, 5, 0.25); },
      rumble: () => this.burst(140, 60, 0.35, 0.32),
      moment: () => { this.tone(note(2) * 2, note(2) * 2, 0.5, 0.05); this.tone(note(4) * 2, note(4) * 2, 0.7, 0.05, 'sine', 0.12); }, death: () => { this.tone(note(0), note(0) * 0.98, 1.4, 0.09, 'triangle'); this.tone(note(0) * 0.8, note(0) * 0.75, 1.8, 0.09, 'triangle', 0.3); },
      ouch: () => this.tone(520, 300, 0.18, 0.1, 'triangle'),
    })[what]?.();
  }

  /** Somebody calls out: two syllables, each start and vowel with its own colour, each person with their own pitch. */
  speak(word, who, away) {
    if (this.off || this.ac?.state !== 'running') return; const loud = 0.09 * Math.max(0.15, Math.min(1, 24 / away)), voice = 190 + who * 37 % 150;
    [Math.floor(word / 60), word % 60].forEach((s, i) => { const f = voice * (1 + (s % 5) * 0.09), late = i * 0.17; this.burst(900 + Math.floor(s / 5) * 330, 500, 0.04, loud, 'bandpass', late); this.tone(f, f * (i ? 0.86 : 1.06), 0.17, loud, 'triangle', late + 0.02); this.tone(f * [4, 6, 8, 3, 2][s % 5], f * [4, 6, 8, 3, 2][s % 5], 0.13, loud * 0.3, 'sine', late + 0.02); });
  }

  /** What the air is full of. `near` is how close you look, 0 to 1. */
  air({ rain, wind, light, fires, near }) {
    if (this.off || this.ac?.state !== 'running') return; const t = this.ac.currentTime, to = (g, v) => g.setTargetAtTime(v, t, 0.8);
    to(this.sea, 0.035 + 0.03 * Math.min(2, wind) + 0.012 * Math.sin(t * 0.5)); to(this.rain, Math.min(0.09, rain * 0.45)); to(this.fire, fires ? 0.012 + 0.03 * near : 0);
    if (t < this.next || rain > 0.12) return; this.next = t + 1.5 + Math.random() * 5;
    if (light > 0.6) { const p = 2200 + Math.random() * 1600, n = 1 + Math.floor(Math.random() * 4); for (let i = 0; i < n; i++) this.tone(p * (1 + Math.random() * 0.2), p * (0.8 + Math.random() * 0.5), 0.09, 0.014 + 0.012 * near, 'sine', i * 0.13); } else for (let i = 0; i < 5; i++) this.tone(4300, 4300, 0.045, 0.007 + 0.006 * near, 'sine', i * 0.07);
  }
}
