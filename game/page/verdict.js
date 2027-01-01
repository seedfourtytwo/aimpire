// What can be said of a try, apart from how it is shown.

/** How what came compares with what they expected. `came` allows for poor ground, as they do. `here` is what it really gave. */
export function verdict(hope, came, here = came) {
  if (came > 0.05 && here <= 0.05) return 'There was little to get where they tried it. They think it would beat what they have on good ground.';
  const off = came - hope, far = Math.abs(off) > 0.5 ? 'far ' : ''; if (Math.abs(off) < 0.12) return came > 0.05 ? 'Better than all they had, and they saw it coming.' : 'Just as they expected.';
  return off > 0 ? came > 0.05 ? `A surprise: ${far}better than they expected.` : 'Less bad than they expected, but no better than what they have.' : came > 0.05 ? 'Better than what they had, but they hoped for more.' : `They were wrong: it is ${came > -0.05 ? 'no better' : 'worse'} than what they have.`;
}
