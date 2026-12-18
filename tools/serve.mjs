// Serves dist/ on this machine, as a good host would: right types, brotli, names with a hash in them kept for good.
//   node tools/serve.mjs [folder] [port]      (dist, 4180; or PORT)
import { createReadStream, existsSync, readFileSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { dirname, extname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { brotliCompressSync, constants as z } from "node:zlib";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const port = Number(args.find((a) => /^\d+$/.test(a)) ?? process.env.PORT ?? 4180);
const dir = resolve(root, args.find((a) => !/^\d+$/.test(a)) ?? "dist");
const types = { ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".json": "application/json", ".webmanifest": "application/manifest+json", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".png": "image/png", ".jpg": "image/jpeg", ".webp": "image/webp", ".woff2": "font/woff2" };
const packs = new Set([".html", ".js", ".css", ".json", ".webmanifest", ".wasm", ".svg"]);
const kept = new Map();
/** Pressed once, and again only if the file has changed. */
const pressed = (file, stat) => {
	const had = kept.get(file);
	if (had?.at === stat.mtimeMs) return had.bytes;
	const bytes = brotliCompressSync(readFileSync(file), { params: { [z.BROTLI_PARAM_QUALITY]: 5, [z.BROTLI_PARAM_SIZE_HINT]: stat.size } });
	kept.set(file, { at: stat.mtimeMs, bytes });
	return bytes;
};
createServer((req, res) => {
	const end = (code, words) => res.writeHead(code, { "content-type": "text/plain; charset=utf-8" }).end(words);
	if (req.method !== "GET" && req.method !== "HEAD") return end(405, "Only GET");
	let path;
	try { path = decodeURIComponent(new URL(req.url, "http://here").pathname); } catch { return end(400, "Not an address"); }
	let file = resolve(join(dir, path));
	if (file !== dir && !file.startsWith(dir + sep)) return end(403, "Not here");
	if (existsSync(file) && statSync(file).isDirectory()) file = join(file, "index.html");
	if (!existsSync(file)) return end(404, "There is nothing here");
	const stat = statSync(file);
	const ext = extname(file);
	const tag = `"${stat.size.toString(36)}-${Math.round(stat.mtimeMs).toString(36)}"`;
	const head = { "content-type": types[ext] ?? "application/octet-stream", "cache-control": /-[0-9a-f]{10}\.\w+$/.test(file) ? "public, max-age=31536000, immutable" : "no-cache", etag: tag, "x-content-type-options": "nosniff" };
	if (req.headers["if-none-match"] === tag) return res.writeHead(304, head).end();
	if (packs.has(ext)) {
		head.vary = "accept-encoding";
		if (/\bbr\b/.test(req.headers["accept-encoding"] ?? "")) {
			const bytes = pressed(file, stat);
			return res.writeHead(200, { ...head, "content-encoding": "br", "content-length": bytes.length }).end(req.method === "HEAD" ? undefined : bytes);
		}
	}
	res.writeHead(200, { ...head, "content-length": stat.size });
	if (req.method === "HEAD") return res.end();
	createReadStream(file).on("error", () => res.destroy()).pipe(res);
}).on("error", (e) => { console.error(e.code === "EADDRINUSE" ? `Port ${port} is in use: give another` : e.message); process.exit(1); })
	.listen(port, "127.0.0.1", () => console.log(`${dir}\nhttp://localhost:${port}/`));
