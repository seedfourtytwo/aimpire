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
  c => { P(c, '#8a5f38', () => c.roundRect(-14, -7, 26, 14, 5)); P(c, '#e6c48f', () => c.ellipse(11, 0, 4.5, 7, 0, 0, 7)); }];
export function icon(c, k, x, y, s = 1) { c.save(); c.translate(x, y); c.scale(s, s); DRAW[k](c); c.restore(); }
export function picture(ks) { const v = document.createElement('canvas'); v.width = 44 * ks.length; v.height = 44; const c = v.getContext('2d'); ks.forEach((k, i) => icon(c, k, 22 + 44 * i, 22, 1.15)); return v.toDataURL(); }
// what: thinking, good, some, none, bad
export function bubble(a, b, what) { const v = document.createElement('canvas'); v.width = 160; v.height = 112; const c = v.getContext('2d'), col = { thinking: '#ffffff', good: '#fff0b8', some: '#ffffff', bad: '#ffd9d2', none: '#dfe6e8' }[what]; c.fillStyle = col; c.strokeStyle = '#15333b'; c.lineWidth = what === 'thinking' ? 0 : 5; c.beginPath(); c.roundRect(12, 8, 136, 74, 22); c.moveTo(68, 80); c.lineTo(80, 104); c.lineTo(92, 80); c.fill();
  if (what === 'thinking') { icon(c, a, 50, 45, 1.25); icon(c, b, 110, 45, 1.25); return v; } icon(c, a, 40, 45, 0.95); icon(c, b, 76, 45, 0.95); c.fillStyle = { good: '#15333b', some: '#b26a00', bad: '#b3261e', none: '#4d666c' }[what]; c.font = '700 54px Gabarito, sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText({ good: '!', some: '~', bad: '×', none: '…' }[what], 122, 46); return v; }
export function speech(w) { const v = document.createElement('canvas'); v.width = 160; v.height = 112; const c = v.getContext('2d'); c.fillStyle = '#15333b'; c.beginPath(); c.roundRect(20, 18, 120, 62, 20); c.moveTo(68, 78); c.lineTo(80, 100); c.lineTo(92, 78); c.fill(); c.fillStyle = '#fff'; c.font = '600 38px Gabarito, sans-serif'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(w, 80, 50); return v; }
