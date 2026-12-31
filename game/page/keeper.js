// Where worlds are kept. Nothing else on the page knows or cares.
// To move to a server and a database, write another object with these three calls and change `keeper` below.

const inThisBrowser = {
  async run(mode, ask) {
    const db = await new Promise((yes, no) => { const r = indexedDB.open('aimpire', 1); r.onupgradeneeded = () => r.result.createObjectStore('worlds'); r.onsuccess = () => yes(r.result); r.onerror = () => no(r.error); });
    try {
      return await new Promise((yes, no) => { const t = db.transaction('worlds', mode), r = ask(t.objectStore('worlds')); t.oncomplete = () => yes(r.result); t.onerror = t.onabort = () => no(t.error); });
    } finally { db.close(); }
  },
  keep(name, bytes) { return this.run('readwrite', s => s.put(bytes, name)); },
  fetch(name) { return this.run('readonly', s => s.get(name)); },
  forget(name) { return this.run('readwrite', s => s.delete(name)); },
};

export const keeper = inThisBrowser;
