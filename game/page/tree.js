// The shape of a tree of ideas, apart from how it is drawn.

/** Whether you had a hand in this step. */
export const yours = o => !!(o.given || o.dreamt || o.praised || o.carved);

/** Joins lines that share their beginnings. Gives rows in an order where no branches cross, and nodes { o, kids, rows, y }, y counted in rows. */
export function grow(lines) {
  const nodes = new Map(), roots = [];
  lines.forEach(({ line }, r) => line.forEach((o, i) => { let n = nodes.get(o.work); if (!n) { nodes.set(o.work, n = { o, kids: [], rows: [], up: i ? nodes.get(line[i - 1].work) : null }); (n.up ? n.up.kids : roots).push(n); } if (i === line.length - 1) n.rows.push(r); }));
  for (const n of nodes.values()) n.gold = yours(n.o) || !!n.up?.gold; // what grew from something you touched
  const order = [], place = first => { // no recursion: a line can have hundreds of steps
    const todo = [[first, false]];
    while (todo.length) { const [n, done] = todo.pop(); if (done) { const ys = [...n.ends, ...n.kids.map(k => k.y)]; n.y = (Math.min(...ys) + Math.max(...ys)) / 2; continue; } n.ends = n.rows.map(r => order.push(r) - 1); todo.push([n, true], ...n.kids.map(k => [k, false]).reverse()); }
  };
  roots.sort((a, b) => a.o.day - b.o.day).forEach(place); return { order, nodes: [...nodes.values()], roots };
}
