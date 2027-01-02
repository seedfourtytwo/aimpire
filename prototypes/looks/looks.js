// The row of looks at the top. A trial apart from the game.
const NAMES = { now: 'Today', clay: 'Model', water: 'Watercolour', cave: 'Pigment', mind: 'Minds', jar: 'Glass' };
export function looks(look, voices) {
  const bar = document.getElementById('looks'); let near = null;
  const go = name => { if (!look.styles) return requestAnimationFrame(() => go(name)); look.styles.voices = voices; if (name === 'jar' && look.styles.name !== 'jar') { near = [look.focus.clone(), look.away, look.tilt]; look.focus.set(0, -3, 0); look.aim.copy(look.focus); look.closer = look.over = null; look.away = innerWidth < innerHeight ? 139 : 105; look.tilt = 0.42; } else if (name !== 'jar' && near) { look.focus.copy(near[0]); look.aim.copy(near[0]); look.away = near[1]; look.tilt = near[2]; near = null; } look.styles.set(name); for (const b of bar.children) b.setAttribute('aria-pressed', b.dataset.look === name); };
  bar.innerHTML = Object.entries(NAMES).map(([k, n]) => `<button data-look="${k}" aria-pressed="${k === 'now'}">${n}</button>`).join(''); bar.onclick = e => { const b = e.target.closest('button'); if (b) go(b.dataset.look); };
  const home = () => { const h = window.sim?.homes(0)?.[1]; if (h) { look.focus.set(h[0], Math.max(0, look.height(...h)) + 1, h[1] + 1.5); look.aim.copy(look.focus); look.away = 27; look.tilt = 0.68; } go('water'); }; setTimeout(home, 600);
}
