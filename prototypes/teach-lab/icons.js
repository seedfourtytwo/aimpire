// Small drawings of the nine things, used in thought bubbles and in the list of breakthroughs.
const P = (c, col, f) => { c.beginPath(); f(); c.fillStyle = col; c.fill(); };
const DRAW = [
  c => { for (const [x, y] of [[-6, 3], [6, 3], [0, -6]]) P(c, '#d8344a', () => c.arc(x, y, 6.5, 0, 7)); P(c, '#4f9a4c', () => c.ellipse(5, -13, 6, 3, -0.5, 0, 7)); },
  c => { c.lineCap = 'round'; c.strokeStyle = '#8a5f38'; c.lineWidth = 6; c.beginPath(); c.moveTo(-12, 11); c.lineTo(12, -11); c.moveTo(2, -2); c.lineTo(1, -12); c.stroke(); },
  c => P(c, '#8d8b86', () => { c.moveTo(-14, 6); c.lineTo(-9, -8); c.lineTo(4, -11); c.lineTo(14, -1); c.lineTo(10, 10); c.lineTo(-8, 11); }),
  c => P(c, '#2f93b0', () => { c.moveTo(0, -15); c.bezierCurveTo(16, 4, 9, 14, 0, 14); c.bezierCurveTo(-9, 14, -16, 4, 0, -15); }),
  c => { P(c, '#7a5638', () => c.rect(-3, 5, 6, 10)); P(c, '#3f8a46', () => { c.moveTo(0, -16); c.lineTo(12, 7); c.lineTo(-12, 7); }); },
  c => { P(c, '#7a5232', () => c.ellipse(0, 6, 15, 8, 0, 0, 7)); P(c, '#a37a4e', () => c.ellipse(-2, 1, 9, 6, 0, 0, 7)); },
  c => { P(c, '#ef7a2a', () => { c.moveTo(0, -16); c.bezierCurveTo(16, -1, 12, 15, 0, 15); c.bezierCurveTo(-12, 15, -15, 1, 0, -16); }); P(c, '#ffd65c', () => c.ellipse(0, 7, 5, 7, 0, 0, 7)); },
  c => { P(c, '#5d6470', () => { c.moveTo(-3, -16); c.lineTo(10, 12); c.lineTo(-11, 9); }); P(c, '#b9c0cb', () => { c.moveTo(-3, -16); c.lineTo(1, 10.5); c.lineTo(-11, 9); }); },
  c => { P(c, '#8a5f38', () => c.roundRect(-14, -7, 26, 14, 5)); P(c, '#e6c48f', () => c.ellipse(11, 0, 4.5, 7, 0, 0, 7)); },
  c => { P(c, '#e9a08c', () => { c.moveTo(0, 12); c.lineTo(-14, -2); c.arc(0, -2, 14, Math.PI, 0); }); line(c, '#b8614f', 2, [[0, 11, -8, -9], [0, 11, 0, -14], [0, 11, 8, -9]]); },
  c => { P(c, '#4a5160', () => { c.moveTo(-13, 7); c.lineTo(-10, -7); c.lineTo(1, -12); c.lineTo(13, -4); c.lineTo(12, 8); c.lineTo(-3, 12); }); P(c, '#8b93a3', () => { c.moveTo(-10, -7); c.lineTo(1, -12); c.lineTo(2, -2); }); },
  c => { P(c, '#7f8a80', () => { c.moveTo(-14, 6); c.lineTo(-8, -9); c.lineTo(5, -11); c.lineTo(14, 0); c.lineTo(9, 11); c.lineTo(-8, 11); }); for (const [x, y] of [[-5, -2], [5, 3], [1, -7]]) P(c, '#35b08a', () => c.arc(x, y, 3.6, 0, 7)); },
  c => { line(c, '#7fa04a', 3.5, [[-7, 14, -9, -12], [0, 14, 1, -15], [7, 14, 10, -11]]); P(c, '#8a5f38', () => c.ellipse(1, -11, 2.6, 5, 0, 0, 7)); },
  c => blade(c, '#d98a76', '#f6cfc2'), c => { line(c, '#8a5f38', 6, [[-11, 11, 7, -7]]); P(c, '#e6c48f', () => { c.moveTo(4, -9); c.lineTo(14, -14); c.lineTo(9, -4); }); },
  c => { P(c, '#c9b36a', () => c.roundRect(-14, -10, 28, 20, 2)); line(c, '#94803f', 2, [[-14, -3, 14, -3], [-14, 4, 14, 4], [-7, -10, -7, 10], [0, -10, 0, 10], [7, -10, 7, 10]]); },
  c => line(c, '#b89d55', 2, [[-9, 13, -7, -13], [-3, 13, -2, -13], [3, 13, 3, -13], [9, 13, 8, -13]]), c => { c.strokeStyle = '#a8863f'; c.lineWidth = 4; for (const r of [5, 11]) { c.beginPath(); c.arc(0, 0, r, 0, 7); c.stroke(); } },
  c => pot(c, '#8f6844', '#6c4a2c'), c => pot(c, '#cf7440', '#8c4522'), c => blade(c, '#b85f33', '#e29a6c'), ...[['#d98a76', '#f6cfc2'], ['#5d6470', '#b9c0cb'], ['#b85f33', '#e29a6c']].map(q => c => axe(c, ...q)),
  c => { line(c, '#a8863f', 2, [-12, -4, 4, 12].flatMap(v => [[v, -13, v, 13], [-13, v, 13, v]])); }, c => { for (const [x, y] of [[-6, 4], [6, 5], [0, -5]]) P(c, '#2b2b2e', () => { c.moveTo(x - 7, y + 3); c.lineTo(x - 3, y - 6); c.lineTo(x + 6, y - 4); c.lineTo(x + 6, y + 5); }); },
  c => P(c, '#d9803f', () => c.ellipse(0, 3, 13, 9, 0.2, 0, 7)), c => blade(c, '#d9803f', '#ffc48c'), c => axe(c, '#d9803f', '#ffc48c')];
function line(c, col, w, l) { c.strokeStyle = col; c.lineWidth = w; c.lineCap = 'round'; for (const [a, b, x, y] of l) { c.beginPath(); c.moveTo(a, b); c.lineTo(x, y); c.stroke(); } }
function blade(c, dark, light) { P(c, dark, () => { c.moveTo(-3, -16); c.lineTo(10, 12); c.lineTo(-11, 9); }); P(c, light, () => { c.moveTo(-3, -16); c.lineTo(1, 10.5); c.lineTo(-11, 9); }); }
function axe(c, dark, light) { line(c, '#8a5f38', 5, [[-9, 14, 5, -10]]); P(c, dark, () => { c.moveTo(-2, -13); c.lineTo(14, -12); c.lineTo(12, 3); c.lineTo(3, -3); }); P(c, light, () => { c.moveTo(14, -12); c.lineTo(12, 3); c.lineTo(9, -5); }); }
function pot(c, body, dark) { P(c, body, () => { c.moveTo(-10, -8); c.bezierCurveTo(-18, 6, -8, 14, 0, 14); c.bezierCurveTo(8, 14, 18, 6, 10, -8); }); P(c, dark, () => c.ellipse(0, -8, 10, 4, 0, 0, 7)); }
export function icon(c, k, x, y, s = 1) { c.save(); c.translate(x, y); c.scale(s, s); DRAW[k](c); c.restore(); }
export function picture(ks) { const v = document.createElement('canvas'); v.width = 44 * ks.length; v.height = 44; const c = v.getContext('2d'); ks.forEach((k, i) => icon(c, k, 22 + 44 * i, 22, 1.15)); return v.toDataURL(); }
// what: thinking, good, some, none, bad
export function bubble(a, b, what) { const v = document.createElement('canvas'); v.width = 160; v.height = 112; const c = v.getContext('2d'), col = { thinking: '#ffffff', good: '#fff0b8', some: '#ffffff', bad: '#ffd9d2', none: '#dfe6e8' }[what]; c.fillStyle = col; c.strokeStyle = '#15333b'; c.lineWidth = what === 'thinking' ? 0 : 5; c.beginPath(); c.roundRect(12, 8, 136, 74, 22); c.moveTo(68, 80); c.lineTo(80, 104); c.lineTo(92, 80); c.fill();
  if (what === 'thinking') { icon(c, a, 50, 45, 1.25); icon(c, b, 110, 45, 1.25); return v; } icon(c, a, 40, 45, 0.95); icon(c, b, 76, 45, 0.95); c.fillStyle = { good: '#15333b', some: '#b26a00', bad: '#b3261e', none: '#4d666c' }[what]; c.font = '700 54px Gabarito, sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText({ good: '!', some: '~', bad: '×', none: '…' }[what], 122, 46); return v; }
export function speech(w) { const v = document.createElement('canvas'); v.width = 160; v.height = 112; const c = v.getContext('2d'); c.fillStyle = '#15333b'; c.beginPath(); c.roundRect(20, 18, 120, 62, 20); c.moveTo(68, 78); c.lineTo(80, 100); c.lineTo(92, 78); c.fill(); c.fillStyle = '#fff'; c.font = '600 38px Gabarito, sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(w, 80, 50); return v; }
