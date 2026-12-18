// Finds what this browser can draw with, fetches the one build made for it, and starts it. Nothing else is here: the game is Rust.
import * as host from "./host-c197c1b6f0.js";
performance.mark("fas-boot");
globalThis.fasHost = host;
const $ = (q) => document.querySelector(q);
const build = JSON.parse($("#build").textContent);
const ask = new URLSearchParams(location.search);
const say = (words, done) => {
	if (words) $("#veil p").textContent = words;
	if (done != null) $("#veil i b").style.transform = `scaleX(${done})`;
};
const fail = (why, more = "") => {
	const veil = $("#veil");
	veil.className = "failed";
	veil.setAttribute("role", "alert");
	say(why);
	if (more) veil.append(Object.assign(document.createElement("p"), { textContent: more }));
	const again = Object.assign(document.createElement("button"), { type: "button", textContent: "Try again" });
	again.onclick = () => location.reload();
	veil.append(again);
};
host.onCrash((why) => {
	console.error(why);
	fail("Something gave way, and the game has stopped.", "Your world is kept as it was at the last save.");
});

/** WebGPU with a real card behind it, or else WebGL 2. */
const webgpu = async () => {
	if (ask.get("gl") === "1" || !navigator.gpu) return false;
	try {
		const a = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
		return Boolean(a) && !(a.info?.isFallbackAdapter ?? a.isFallbackAdapter);
	} catch {
		return false;
	}
};
const webgl = () => {
	const gl = document.createElement("canvas").getContext("webgl2");
	gl?.getExtension("WEBGL_lose_context")?.loseContext();
	return Boolean(gl);
};

/** Fetches and compiles a build while it arrives. The line is true: it counts bytes as they are after unpacking. */
const fetchBuild = (kind, signal) => {
	const b = build[kind];
	const seen = `fas-seen-${b.wasm}`;
	const module = (async () => {
		const res = await fetch(b.wasm, { signal });
		if (!res.ok) throw new Error(`${b.wasm}: ${res.status}`);
		let known = false;
		try { known = localStorage.getItem(seen) === "1"; } catch {}
		const wasm = { headers: { "content-type": "application/wasm" } };
		// A browser keeps the compiled code of a response it is handed whole: so the second visit hands it over uncounted.
		if (known || !res.body) return WebAssembly.compileStreaming(res);
		let got = 0;
		const counted = res.body.pipeThrough(new TransformStream({ transform(chunk, out) { got += chunk.length; say(null, 0.28 * Math.min(1, got / b.bytes)); out.enqueue(chunk); } }));
		const made = await WebAssembly.compileStreaming(new Response(counted, wasm));
		try { localStorage.setItem(seen, "1"); } catch {}
		return made;
	})();
	module.catch(() => {});
	const glue = import(b.js);
	glue.catch(() => {});
	return { module, glue, js: new URL(b.js, location.href).href };
};

const start = async () => {
	// What is most likely is fetched at once, and thrown away in the rare case that the card says no.
	const guess = ask.get("gl") !== "1" && navigator.gpu ? "webgpu" : "webgl";
	const stop = new AbortController();
	let got = fetchBuild(guess, stop.signal);
	let kind = (await webgpu()) ? "webgpu" : "webgl";
	if (kind === "webgl" && !webgl()) {
		stop.abort();
		return fail("This browser cannot draw the sea.", "The game needs WebGPU or WebGL 2. A newer browser, or hardware acceleration switched on in its settings, should do it.");
	}
	if (kind !== guess) {
		stop.abort();
		got = fetchBuild(kind);
	}
	const [module, glue] = await Promise.all([got.module, got.glue]);
	performance.mark("fas-compiled");
	say("Waking the workers", 0.29);
	host.pool.start(module, got.js, new URL(build.worker, location.href));
	host.beginParts();
	await glue.default({ module_or_path: module });
	performance.mark("fas-running");
	const dev = ask.get("dev") === "1";
	try {
		await glue.start(JSON.stringify({ kind, dev, drag: ask.get("mouse") === "drag", audio: build.audio ?? "", worklet: build.worklet }));
	} catch (e) {
		console.warn(e);
		// The card said yes and then could not: the other way of drawing has a try.
		if (kind === "webgpu" && webgl()) {
			ask.set("gl", "1");
			return location.replace(`?${ask}`);
		}
		return fail("The sea could not be drawn.", String(e?.message ?? e));
	}
	if (dev) {
		const read = (f) => (...a) => JSON.parse(f(...a));
		window.fas = {
			kind, state: read(glue.dev_state), stats: read(glue.dev_stats),
			act: (a) => glue.dev_act(JSON.stringify(a)), ask: (a) => glue.dev_ask(JSON.stringify(a)),
			teleport: glue.dev_teleport, look: glue.dev_look, hour: glue.dev_hour, weather: glue.dev_weather, give: glue.dev_give,
			/** A new world: {seed, sea, difficulty, name, look, site}, any of them left out. */
			play: (w = {}) => glue.dev_new(JSON.stringify({ seed: "dev", sea: "isles", difficulty: "Medium", name: "Dev", look: 0, site: 0, ...w })),
			/** What is held down, as Input: {walk:[x,y], up, down, run, main, alt, telescope}; null lets go. */
			hold: (i) => glue.dev_hold(i ? JSON.stringify(i) : ""),
			/** Moves the game on by so many seconds at once, drawing nothing. Works in a hidden tab. */
			run: (s) => JSON.parse(glue.dev_run(s)),
			/** Draws so many frames now, 1/60 s apart: for a hidden tab, where the browser draws none. */
			frames: async (n = 1) => { for (let k = 0; k < n; k++) { glue.dev_frame(); await new Promise((r) => setTimeout(r)); } },
			sheet: glue.dev_sheet, save: glue.dev_save, title: glue.dev_title,
			/** A line as the chat box sends it, "/time set night": the answers, as [words, tone]. */
			cmd: (line) => JSON.parse(glue.dev_cmd(line)),
		};
	}
	if (!dev && "serviceWorker" in navigator && location.protocol !== "file:") {
		const mine = performance.getEntriesByType("resource").map((e) => e.name).filter((n) => n.startsWith(new URL("./", location.href).href));
		navigator.serviceWorker.register("sw.js").then(() => navigator.serviceWorker.ready).then((r) => r.active?.postMessage({ keep: [...new Set(mine)] })).catch(() => {});
	}
};
start().catch((e) => {
	console.error(e);
	fail(navigator.onLine === false ? "There is no connection, and the game is not kept here yet." : "The game could not be fetched.", String(e?.message ?? e));
});
