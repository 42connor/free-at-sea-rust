// The few things of the page that are shorter said in its own language than through bindings: files, the store of saves,
// the pointer's lock, the pads, and the workers. Called from Rust (crates/app/src/host.rs) as `fasHost`.

// ── The pointer ──
export const lock = (el) => {
	const plain = () => Promise.resolve(el.requestPointerLock()).catch(() => {});
	try {
		// Raw counts where the browser has them: the system's acceleration is no help to an aim.
		const asked = el.requestPointerLock({ unadjustedMovement: true });
		asked?.catch?.((e) => (e?.name === "NotSupportedError" ? plain() : null));
	} catch {
		plain();
	}
};

// ── Saves: one store for the cards, one for the worlds, so a list never reads the worlds ──
let opened;
const db = () => (opened ??= new Promise((yes, no) => {
	const r = indexedDB.open("free-at-sea", 1);
	r.onupgradeneeded = () => { r.result.createObjectStore("cards"); r.result.createObjectStore("worlds"); };
	r.onsuccess = () => { r.result.onversionchange = () => { r.result.close(); opened = null; }; yes(r.result); };
	r.onerror = () => { opened = null; no(r.error); };
	r.onblocked = () => no(new Error("Another tab holds the saves"));
}));
const work = async (mode, f) => {
	const tx = (await db()).transaction(["cards", "worlds"], mode);
	const out = f(tx.objectStore("cards"), tx.objectStore("worlds"));
	return new Promise((yes, no) => {
		tx.oncomplete = () => yes(out?.result);
		tx.onerror = tx.onabort = () => no(tx.error ?? new Error("The save was not kept"));
	});
};
export const savesList = async () => JSON.stringify((await work("readonly", (c) => c.getAll())).map((t) => JSON.parse(t)));
/** Keeps the world that was there before as well: if the new one cannot be read, that one is. */
export const savePut = async (slot, card, text) => {
	navigator.storage?.persist?.().catch(() => {});
	return work("readwrite", (cards, worlds) => {
		cards.put(card, slot);
		const old = worlds.get(slot);
		old.onsuccess = () => worlds.put({ text, before: old.result?.text ?? "" }, slot);
	});
};
export const saveGet = async (slot) => {
	const w = await work("readonly", (_, worlds) => worlds.get(slot));
	return [w?.text ?? "", w?.before ?? ""];
};
export const saveDelete = (slot) => work("readwrite", (cards, worlds) => { cards.delete(slot); worlds.delete(slot); });

// ── Files ──
const give = (name, blob) => {
	const a = Object.assign(document.createElement("a"), { href: URL.createObjectURL(blob), download: name });
	a.click();
	setTimeout(() => URL.revokeObjectURL(a.href), 10000);
};
export const download = (name, text) => give(name, new Blob([text], { type: "application/json" }));
export const pickFile = () => new Promise((yes) => {
	const i = Object.assign(document.createElement("input"), { type: "file", accept: ".json,.sea,application/json" });
	i.onchange = async () => yes((await i.files[0]?.text()) ?? "");
	i.oncancel = () => yes("");
	i.click();
});
export const photo = (canvas) => canvas.toBlob((b) => b && give(`free-at-sea-${new Date().toISOString().slice(0, 19).replace(/[:T]/g, "-")}.png`, b));
let small;
/** A small jpeg of what was just drawn: must be asked for in the same turn as the drawing. */
export const picture = (canvas) => {
	try {
		small ??= Object.assign(document.createElement("canvas"), { width: 320, height: 180 });
		const [w, h] = [canvas.width, canvas.height];
		const k = Math.min(w / 16, h / 9);
		small.getContext("2d").drawImage(canvas, (w - k * 16) / 2, (h - k * 9) / 2, k * 16, k * 9, 0, 0, 320, 180);
		return small.toDataURL("image/jpeg", 0.72);
	} catch {
		return "";
	}
};

// ── Pads ──
let pads = false;
addEventListener("gamepadconnected", () => (pads = true));
/** Four axes and seventeen buttons into `out`; false when there is no pad. */
export const pad = (out) => {
	if (!pads) return false;
	for (const p of navigator.getGamepads()) {
		if (!p?.connected || p.mapping !== "standard") continue;
		for (let n = 0; n < 4; n++) out[n] = p.axes[n] ?? 0;
		for (let n = 0; n < 17; n++) out[n + 4] = p.buttons[n]?.value ?? 0;
		return true;
	}
	return false;
};
export const rumble = (strong, weak, ms) => {
	if (!pads) return;
	for (const p of navigator.getGamepads()) p?.vibrationActuator?.playEffect?.("dual-rumble", { duration: ms, strongMagnitude: strong, weakMagnitude: weak }).catch(() => {});
};
/** The pad's way about a sheet: on or back among what can be pressed, or pressing it. */
export const focusStep = (by) => {
	const all = [...document.querySelectorAll("#ui button, #ui input, #ui select, #ui a[href], #ui [tabindex='0']")].filter((e) => !e.disabled && e.checkVisibility?.({ visibilityProperty: true }) !== false);
	if (by === 0) return void document.activeElement?.click?.();
	const at = all.indexOf(document.activeElement);
	all[(at + by + all.length) % all.length]?.focus();
};

// ── The page ──
let crash = console.error;
export const onCrash = (f) => (crash = f);
export const crashed = (why) => crash(why);
export const ready = () => {
	performance.mark("fas-first-frame");
	document.querySelector("#veil").classList.add("gone");
};
let far = 0;
const say = (words, done) => {
	document.querySelector("#veil p").textContent = words;
	// The line never goes back.
	far = Math.max(far, done);
	document.querySelector("#veil i b").style.transform = `scaleX(${far})`;
};
/** Says on the veil how far the making has got, and waits until that has been drawn. A hidden page draws nothing, so it waits no longer than a moment. */
export const step = (words, done) => {
	say(words, done);
	return new Promise((go) => {
		setTimeout(go, 60);
		requestAnimationFrame(() => setTimeout(go));
	});
};
export const mark = (name) => { performance.mark(name); };
export const marks = () => JSON.stringify(Object.fromEntries(performance.getEntriesByType("mark").filter((m) => m.name.startsWith("fas-")).map((m) => [m.name.slice(4), Math.round(m.startTime)])));

// ── Workers: the same module, started again beside the page ──
export const pool = {
	all: [], heard: null, waiting: [],
	start(module, js, url) {
		const n = Math.max(2, Math.min(4, (navigator.hardwareConcurrency || 4) - 2));
		for (let k = 0; k < n; k++) {
			try {
				const w = { it: new Worker(url, { type: "module" }), jobs: [] };
				w.it.onmessage = ({ data }) => this.back(w, data);
				w.it.onerror = (e) => { e.preventDefault?.(); console.warn("A worker stopped:", e.message); this.drop(w); };
				w.it.postMessage({ module, js });
				this.all.push(w);
			} catch (e) {
				console.warn("No workers:", e);
			}
		}
	},
	tell(m) { for (const w of this.all) w.it.postMessage(m); },
	/** The models' parts (fas_models::PARTS), the longest first; a worker that has done one is given the next. */
	parts() {
		const left = [3, 0, 1, 6, 2, 4, 5, 7];
		const got = left.map(() => null);
		let still = left.length;
		return new Promise((yes) => {
			this.part = (w, k, bytes) => {
				got[k] = bytes;
				still--;
				say("Building what floats, and what swims", 0.3 + (0.45 * (got.length - still)) / got.length);
				if (left.length && this.all.includes(w)) this.give(w, { kind: "part", k: left.shift() });
				if (!still || !this.all.length) yes(got);
			};
			if (!this.all.length) yes(got);
			for (const w of this.all) if (left.length) this.give(w, { kind: "part", k: left.shift() });
		});
	},
	give(w, m) {
		w.jobs.push(m);
		w.it.postMessage(m);
	},
	/** To whoever has least to do. */
	job(m) {
		const w = this.all.reduce((a, b) => (!a || b.jobs.length < a.jobs.length ? b : a), null);
		if (!w) return this.heard?.lost(m);
		this.give(w, m);
	},
	back(w, data) {
		if (!data.more) w.jobs.shift();
		if (data.error) return this.drop(w, data.error);
		if (data.kind === "part") return this.part(w, data.k, data.bytes);
		this.heard?.[data.kind]?.(data);
	},
	/** A worker that died: what it had to do goes to the others, or to the page itself. */
	drop(w, why) {
		if (why) console.warn("A worker stopped:", why);
		w.it.terminate();
		this.all = this.all.filter((o) => o !== w);
		// A part of the models is not tried again elsewhere: the page makes it.
		for (const m of w.jobs.splice(0)) m.kind === "part" ? this.part(w, m.k, null) : this.job(m);
	},
};
export const poolListen = (mesh, chart, picture, lost) => {
	pool.heard = {
		mesh: (d) => mesh(d.epoch, d.lod, d.x, d.z, d.rev, d.origin, d.verts, d.indices),
		chart: (d) => chart(d.epoch, d.heights),
		picture: (d) => picture(d.id, d.url),
		pictures() {},
		lost: (m) => m.kind === "mesh" && lost(m.epoch, m.lod, m.x, m.z, m.rev),
	};
};
let made;
/** Begun by boot.js as soon as there are workers; waited for by the game. */
export const beginParts = () => (made = pool.parts());
export const parts = () => made;
export const poolSize = () => pool.all.length;
export const poolWorld = (world, digs) => pool.tell({ kind: "world", world, digs });
export const poolDigs = (digs) => pool.tell({ kind: "digs", digs });
export const poolMesh = (epoch, lod, x, z, rev) => pool.job({ kind: "mesh", epoch, lod, x, z, rev });
export const poolChart = (epoch, x0, z0, step, n) => pool.job({ kind: "chart", epoch, x0, z0, step, n });
export const poolPictures = () => pool.job({ kind: "pictures" });

// ── Pipelines made in the background ──
// A pipeline made the plain way is compiled on the browser's own drawing thread, which holds the whole page still for
// seconds. The waiting way compiles off that thread, but the renderer (wgpu) has no call for it. So the renderer makes
// its pipelines twice: first as a rehearsal, between dry(true) and dry(false), when each plain making is turned into a
// waiting one here and the renderer is handed a stand-in that it throws away; then, after pipes() says they are done, in
// earnest: the browser keeps one copy of like pipelines and compiled shaders, so those are ready at once. The twins are
// kept alive for that. Asked the plain way with no rehearsal (a change of quality), a pipeline is made as it always was.
let twins = [], waiting = [], rehearsing = false, standIn = null;
if (globalThis.GPUDevice?.prototype?.createRenderPipelineAsync && globalThis.GPURenderPipeline) {
	const P = GPUDevice.prototype, plain = P.createRenderPipeline;
	standIn = Object.create(GPURenderPipeline.prototype);
	P.createRenderPipeline = function (d) {
		if (!rehearsing) return plain.call(this, d);
		try { waiting.push(this.createRenderPipelineAsync(d).then((p) => { twins.push(p); if (twins.length > 96) twins.shift(); }, () => {})); } catch { /* the plain one will say what is wrong */ }
		return standIn;
	};
}
/** Begins or ends a rehearsal. False where pipelines cannot be compiled in the background (WebGL2, an old browser): then there is none. */
export const dry = (on) => { rehearsing = !!on && !!standIn; return rehearsing; };
/** Done when every pipeline rehearsed so far is compiled; never longer than `most` ms. */
export const pipes = async (most) => {
	const all = waiting; waiting = [];
	if (all.length) await Promise.race([Promise.all(all), new Promise((r) => setTimeout(r, most))]);
};
