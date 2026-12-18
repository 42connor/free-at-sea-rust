// The sound's own thread. It is sent, by its port:
//   an ArrayBuffer        crates/audio as WASM: started at once
//   a Float32Array        [kind, ...numbers]: 0 a cue (number, gain, pan, metres off), 1 a scene (Scene::numbers),
//                         2 the volumes (master, effects, ambience, music), 3 a warning (close, pan)
// It says "ready" once it plays, or "failed: why". Whatever goes wrong, it is silent rather than loud.
class FreeAtSea extends AudioWorkletProcessor {
	constructor() {
		super();
		this.x = null;
		this.unit = 0;
		this.waiting = [];
		this.port.onmessage = (e) => {
			try {
				if (e.data instanceof ArrayBuffer) this.start(e.data);
				else if (this.x) this.hear(e.data);
				else if (this.waiting.length < 64) this.waiting.push(e.data);
			} catch (why) {
				this.fail(why);
			}
		};
	}
	start(bytes) {
		if (this.x) return;
		const x = new WebAssembly.Instance(new WebAssembly.Module(bytes), {}).exports;
		this.unit = x.fas_audio_new(sampleRate, (Math.random() * 4294967296) >>> 0);
		this.x = x;
		this.look();
		for (const m of this.waiting) this.hear(m);
		this.waiting = [];
		this.port.postMessage("ready");
	}
	// Views of the memory, made again if it ever grew.
	look() {
		const { x, unit } = this;
		const of = (at, n) => new Float32Array(x.memory.buffer, at, n);
		this.left = of(x.fas_audio_left(unit), 1024);
		this.right = of(x.fas_audio_right(unit), 1024);
		this.words = of(x.fas_audio_words(unit), 24);
	}
	hear(m) {
		if (!(m instanceof Float32Array) || m.length < 1) return;
		if (this.words.length === 0) this.look();
		this.words.fill(0);
		this.words.set(m.subarray(1, 25));
		this.x.fas_audio_hear(this.unit, m[0]);
	}
	fail(why) {
		this.x = null;
		this.port.postMessage("failed: " + why);
	}
	process(_, [out]) {
		if (!this.x || !out || !out[0]) return true;
		try {
			const n = Math.min(out[0].length, 1024);
			this.x.fas_audio_render(this.unit, n);
			if (this.left.length === 0) this.look();
			const l = this.left.subarray(0, n), r = this.right.subarray(0, n);
			if (out[1]) {
				out[0].set(l);
				out[1].set(r);
			} else for (let i = 0; i < n; i++) out[0][i] = 0.5 * (l[i] + r[i]);
		} catch (why) {
			this.fail(why);
		}
		return true;
	}
}
registerProcessor("free-at-sea", FreeAtSea);
