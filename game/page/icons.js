// Small pictures, drawn with one pen: for your powers and for what people do.
const svg = (inner, w = 2) => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${inner}</svg>`;

export const POWERS = {
  hand: svg('<path d="M7 13V6.5a1.5 1.5 0 0 1 3 0V11V4.5a1.5 1.5 0 0 1 3 0V11V5.5a1.5 1.5 0 0 1 3 0V12V8.5a1.5 1.5 0 0 1 3 0V15a6 6 0 0 1-6 6h-1a6 6 0 0 1-5-2.7L4 14.8a1.5 1.5 0 0 1 2.3-1.8z"/>'),
  heal: svg('<path d="M12 20s-7.5-4.6-7.5-10A4.2 4.2 0 0 1 12 7.6 4.2 4.2 0 0 1 19.5 10c0 5.4-7.5 10-7.5 10z"/><path d="M12 10.5v4M10 12.5h4"/>'),
  give: svg('<path d="M4 11h16v9H4zM3 7.5h18V11H3zM12 7.5V20"/><path d="M12 7.5C9 7.5 7 6 7.6 4.4 8.3 2.8 11.5 3.5 12 7.5zM12 7.5c3 0 5-1.5 4.4-3.1-.7-1.6-3.9-.9-4.4 3.1z"/>'),
  rain: svg('<path d="M7 14a4 4 0 0 1 .5-8A5 5 0 0 1 17 7a3.5 3.5 0 0 1 0 7z"/><path d="M8.5 17l-1 3M12.5 17l-1 3M16.5 17l-1 3"/>'),
  bolt: svg('<path d="M13.5 2.5 5.5 13.5h5l-1 8 8.5-11.5h-5.5z"/>'),
  grow: svg('<path d="M12 21v-9M12 13C12 9 9 7 4.5 7c0 4 3 6 7.5 6zM12 11c0-4 2.5-6.5 7.5-6.5 0 4.5-3 6.5-7.5 6.5z"/>'),
  raise: svg('<path d="M3 20c4 0 5-8 9-8s5 8 9 8z"/><path d="M12 9V3M9 5.5 12 2.5l3 3"/>'),
  dig: svg('<path d="M3 12c4 0 5 8 9 8s5-8 9-8"/><path d="M12 3v10M9 10.5l3 3 3-3"/>'),
  star: svg('<path d="M8.5 20.5l1-4.2-3.3-2.8 4.3-.4 1.7-4 1.7 4 4.3.4-3.3 2.8 1 4.2-3.7-2.2z"/><path d="M20.5 2.5l-4 4M14.5 2.5l-2 2M21.5 8l-2 2"/>'),
  stone: svg('<path d="M4 16l2-7 6-4 6 3 2 7-4 4H7z"/><path d="M6 9l6 3 6-4M12 12l-1 7"/>'),
};

export const PAUSE = svg('<path d="M8 5v14M16 5v14"/>', 3), PLAY = svg('<path d="M7 4.5v15l12-7.5z"/>'), FAST = svg('<path d="M4 6v12l8-6zM12.5 6v12l8-6z"/>'), MENU = svg('<path d="M4 7h16M4 12h16M4 17h16"/>');

/** In the order of the doings in `core/src/craft/doings.rs`. */
export const DOING = [
  svg('<path d="M12 3s-6 7-6 11a6 6 0 0 0 12 0c0-4-6-11-6-11z"/>'),
  svg('<path d="M3 13 12 5l9 8"/><path d="M7 19h10"/>'),
  svg('<path d="M4 12h16l-3 5H7z"/><path d="M2 20c2-1.5 4-1.5 6 0s4 1.5 6 0 4-1.5 8 0M12 12V7"/>'),
  svg('<path d="M5 20 15 8"/><path d="M13 4l7 6-3 3-7-6z"/>'),
  svg('<path d="M3 12h13M11 6l6 6-6 6"/><path d="M21 5v14"/>'),
  svg('<path d="M8 3v18M16 3v18M8 7h8M8 12h8M8 17h8"/>'),
  svg('<path d="M4 7c4 9 12 9 16 0"/><path d="M8 11v3M12 13v3M16 11v3M3 20h18"/>'),
  svg('<path d="M4 11h16a8 8 0 0 1-16 0z"/><path d="M9 7c0-2 2-2 2-4M14 7c0-2 2-2 2-4"/>'),
  svg('<path d="M12 3c1 4 5 6 5 11a5 5 0 0 1-10 0c0-2 1-3 2-4 0 2 1 3 2 3 1-3-1-6 1-10z"/>'),
  svg('<path d="M9 4c0 2 6 2 6 0l4 3-1.5 13h-11L5 7z"/><path d="M12 6v14"/>'),
  svg('<path d="M4 10h16l-2 10H6z"/><path d="M8 10a4 4 0 0 1 8 0M9 14v3M12 14v3M15 14v3"/>'),
];
export const SPOT = svg('<path d="M12 21s-6-6-6-11a6 6 0 0 1 12 0c0 5-6 11-6 11z"/><circle cx="12" cy="10" r="2"/>');
/** The sun, with something dark before it. */
export const SUN = svg('<circle cx="12" cy="12" r="4.6" fill="currentColor"/><circle cx="12" cy="12" r="7"/><path d="M12 1.5v1.8M12 20.7v1.8M1.5 12h1.8M20.7 12h1.8M4.6 4.6l1.2 1.2M18.2 18.2l1.2 1.2M4.6 19.4l1.2-1.2M18.2 5.8l1.2-1.2"/>');
/** What one did to a stranger, in the order of `core/src/people/strangers.rs`: let be, show, hand over food, take food, drive off; then those two in vain, and a piece of a star handed over or taken. */
export const DEALS = [
  '',
  svg('<path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.6"/>'),
  svg('<path d="M3 15h5l3 2h6a2 2 0 0 0 0-4h-4"/><path d="M8 9.5a4 4 0 0 1 8 0z"/><path d="M12 5.5V3"/>'),
  svg('<path d="M7 4v6M11 3v7M15 4v6"/><path d="M5 11c0 6 3 9 7 9s6-3 6-7l2-3"/><path d="M19 3v4M17 5h4"/>'),
  svg('<path d="M6 12V8a2 2 0 0 1 4 0V7a2 2 0 0 1 4 0v1a2 2 0 0 1 4 0v5a5 5 0 0 1-5 5h-3a4 4 0 0 1-4-4z"/><path d="M10 8v3M14 8v3M6 12h6M9 18v3M15 17.5V21"/>'),
  svg('<path d="M7 4v6M11 3v7M15 4v6"/><path d="M5 11c0 6 3 9 7 9s6-3 6-7l2-3"/><path d="M3 21 21 3"/>'),
  svg('<path d="M9 5 4 10l5 5"/><path d="M4 10h10a5 5 0 0 1 0 10h-3"/>'),
  svg('<path d="M12 2l1.6 3.4 3.7.4-2.8 2.4.8 3.6L12 10l-3.3 1.8.8-3.6-2.8-2.4 3.7-.4z"/><path d="M3 17h5l3 2h6a2 2 0 0 0 0-4h-4"/>'),
  svg('<path d="M12 2l1.6 3.4 3.7.4-2.8 2.4.8 3.6L12 10l-3.3 1.8.8-3.6-2.8-2.4 3.7-.4z"/><path d="M6 12c0 6 3 9 6.500 9S18 18 18 14l2-3"/>'),
];
