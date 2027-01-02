// What can be learnt from how a people is fed, apart from how it is shown.

const FOOD = [2, 3, 4, 5, 6, 7], OFTEN = 2; // the doings that bring food; and below this one was hardly tried lately
/** How long one try feeds one person, in words. */
export const lasts = d => d < 0.04 ? 'nothing' : d < 0.95 ? `${Math.max(1, Math.round(d * 24))} hour${d * 24 >= 1.5 ? 's' : ''}` : `${d.toFixed(1).replace('.0', '')} day${d < 1.05 ? '' : 's'}`;

/** What a player can learn from `fare` and `tribe`: { share, ways: [{ doing, part, each, yours }], most, better }, where `better` feeds much better as what they do most. */
export function reading(fare, tribe) {
  const all = FOOD.filter(d => tribe.spent[d] > 0.5).sort((a, b) => tribe.spent[b] - tribe.spent[a]), sum = all.reduce((s, d) => s + tribe.spent[d], 0), ways = all.map(doing => ({ doing, part: tribe.spent[doing] / sum, each: fare.each[doing] ?? 0, yours: tribe.yours[doing] }));
  const most = ways[0], better = most && ways.slice(1).filter(w => tribe.spent[w.doing] >= OFTEN && w.each > 0.1 && w.each >= most.each * 1.6).sort((a, b) => b.each - a.each)[0];
  return { share: fare.share, ways, most, better, food: sum / [...tribe.spent].reduce((a, b) => a + b, 1e-9) };
}

/** The same in a few words. */
export function why(r) {
  if (r.share === null) return 'It is too early to say.'; const pc = Math.round(r.share * 100);
  return pc >= 110 ? 'Lately they ate more than their bodies used up, and put on fat.' : pc >= 97 ? 'Lately they ate as much as their bodies used up.' : `Lately they ate ${pc}% of what their bodies used up${pc < 85 ? ', and that is too little to live on for long' : ''}.`;
}
