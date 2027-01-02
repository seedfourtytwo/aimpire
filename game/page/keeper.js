// Where worlds are kept. Nothing else on the page knows or cares.
// To move to a server and a database, write another object with these calls and change `keeper` below.
//
// Only one open page may write at a time: the last one that called `claim`. Otherwise an old tab
// would quietly write its old land over a newer one.

const WAIT = 5000, WRITES = 20000, // milliseconds. On a busy phone a large land may take long to put away, and it arrives all the same.
   me = crypto.getRandomValues(new Uint32Array(2)).join('-');
let opened;

/** Kept open, because opening it again takes too long when the page is being closed. */
const database = () => opened ??= new Promise((yes, no) => {
  const r = indexedDB.open('aimpire', 1);
  r.onupgradeneeded = () => r.result.createObjectStore('worlds');
  r.onsuccess = () => { r.result.onclose = () => { opened = null; }; yes(r.result); };
  r.onerror = () => no(r.error);
  setTimeout(() => no(Error('the browser’s storage does not answer')), WAIT);
}).catch(e => { opened = null; throw e; });

/** One all-or-nothing piece of work. `work` gets the store and a place to leave its answer. */
async function run(mode, work, wait = WAIT) {
  const db = await database();
  return new Promise((yes, no) => {
    const t = db.transaction('worlds', mode), out = {}; work(t.objectStore('worlds'), out);
    t.oncomplete = () => yes(out.value); t.onerror = t.onabort = () => no(t.error ?? Error('not kept'));
    setTimeout(() => no(Error('the browser’s storage does not answer')), wait);
  });
}

const inThisBrowser = {
  /** From now on this page is the one that may write. */
  claim: () => run('readwrite', s => s.put(me, 'writer')),
  /** Puts several things away together, or none: { name: bytes }. False if another page has taken over. */
  keep: all => run('readwrite', (s, out) => {
    s.get('writer').onsuccess = e => { out.value = e.target.result === me; if (out.value) for (const [name, bytes] of Object.entries(all)) s.put(bytes, name); };
  }, WRITES),
  fetch: name => run('readonly', (s, out) => { s.get(name).onsuccess = e => { out.value = e.target.result; }; }),
};

export const keeper = inThisBrowser;
