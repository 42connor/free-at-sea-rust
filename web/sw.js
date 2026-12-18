// Keeps the game for when there is no connection. What has a hash in its name never changes and is served from here;
// the page itself is always asked for first, so nobody is left on an old one.
const VERSION = "/*VERSION*/";
const FILES = new Set(/*FILES*/[]);
const CACHE = "free-at-sea";
const here = new URL("./", self.location.href).href;
const name = (url) => url.split("?")[0].slice(here.length);
self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (e) => e.waitUntil((async () => {
	const c = await caches.open(CACHE);
	for (const r of await c.keys()) { const n = name(r.url); if (n && !FILES.has(n)) await c.delete(r); }
	await self.clients.claim();
})()));
self.addEventListener("message", (e) => {
	const keep = (e.data?.keep ?? []).filter((u) => u.startsWith(here) && FILES.has(name(u)));
	e.waitUntil((async () => {
		const c = await caches.open(CACHE);
		await Promise.all([here, ...keep].map(async (u) => { if (u === here || !(await c.match(u))) await c.add(u); }));
	})().catch(() => {}));
});
self.addEventListener("fetch", (e) => {
	const { request: r } = e;
	if (r.method !== "GET" || !r.url.startsWith(here)) return;
	if (r.mode === "navigate") {
		e.respondWith(fetch(r).then(async (res) => { if (res.ok && name(r.url) === "") { const copy = res.clone(); e.waitUntil(caches.open(CACHE).then((c) => c.put(here, copy))); } return res; }).catch(async () => (await caches.match(here)) ?? Response.error()));
		return;
	}
	if (!FILES.has(name(r.url))) return;
	e.respondWith(caches.match(r, { ignoreSearch: true }).then((hit) => hit ?? fetch(r).then((res) => { if (res.ok) { const copy = res.clone(); e.waitUntil(caches.open(CACHE).then((c) => c.put(r, copy))); } return res; })));
});
