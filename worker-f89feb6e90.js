// The game's own module in a thread of its own: meshes the ground, and draws the chart's heights and the catalogue's pictures.
let game, digger;
const turns = [];
const ready = new Promise((yes) => (self.begin = yes));
const work = {
	world(m) { digger?.free(); digger = new game.Digger(m.world, m.digs); },
	digs(m) { digger?.dug(m.digs); },
	part(m) {
		const bytes = game.part(m.k);
		postMessage({ ...m, bytes }, [bytes.buffer]);
	},
	mesh(m) {
		const [origin, verts, indices] = digger.mesh(m.lod, m.x, m.z);
		postMessage({ ...m, origin, verts, indices }, [verts.buffer, indices.buffer]);
	},
	chart(m) {
		const heights = digger.chart(m.x0, m.z0, m.step, m.n);
		postMessage({ ...m, heights }, [heights.buffer]);
	},
	async pictures(m) {
		if (typeof OffscreenCanvas !== "undefined") {
			const size = 128;
			const canvas = new OffscreenCanvas(size, size);
			const on = canvas.getContext("2d");
			const easel = new game.Easel(size);
			for (let k = 0; k < easel.count(); k++) {
				const pixels = easel.draw(k);
				if (!pixels) continue;
				on.putImageData(new ImageData(new Uint8ClampedArray(pixels.buffer), size, size), 0, 0);
				const url = new FileReaderSync().readAsDataURL(await canvas.convertToBlob({ type: "image/webp", quality: 0.8 }));
				// Not an answer to a job, so it is marked as one of several.
				postMessage({ kind: "picture", more: true, id: easel.name(k), url });
			}
			easel.free();
		}
		postMessage(m);
	},
};
const run = async () => {
	while (turns.length) {
		const m = turns[0];
		try {
			await work[m.kind](m);
		} catch (e) {
			return postMessage({ error: String(e?.stack ?? e) });
		}
		turns.shift();
	}
};
let running = Promise.resolve();
onmessage = async ({ data }) => {
	if (data.module) {
		try {
			game = await import(data.js);
			await game.default({ module_or_path: data.module });
			game.quiet();
			begin();
		} catch (e) {
			postMessage({ error: String(e) });
		}
		return;
	}
	turns.push(data);
	await ready;
	running = running.then(run);
};
