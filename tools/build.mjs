// Builds the whole game into dist/: both ways of drawing, the sound, the page. No packages needed.
//   node tools/build.mjs [--fast] [--only webgpu|webgl] [--out dist] [--jobs 3]
// --fast: the quick profile, for trying things. CARGO_TARGET_DIR is heeded.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { delimiter, dirname, extname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { brotliCompressSync, gzipSync, constants as z } from "node:zlib";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (name, plain) => { const n = args.indexOf(`--${name}`); return n < 0 ? plain : args[n + 1]; };
const fast = args.includes("--fast");
const profile = fast ? "fast" : "release";
const out = resolve(root, opt("out", "dist"));
const jobs = opt("jobs", "");
const kinds = opt("only") ? [opt("only")] : ["webgpu", "webgl"];
const target = resolve(root, process.env.CARGO_TARGET_DIR ?? "target");
const triple = "wasm32-unknown-unknown";
const exe = process.platform === "win32" ? ".exe" : "";
const run = (cmd, list, more = {}) => {
	const r = spawnSync(cmd, list, { cwd: root, stdio: "inherit", env: { ...process.env, CARGO_TARGET_DIR: target }, ...more });
	if (r.error || r.status !== 0) { console.error(`\n${cmd} ${list.join(" ")} did not work${r.error ? `: ${r.error.message}` : ""}`); process.exit(1); }
};
const onPath = (name) => (process.env.PATH ?? "").split(delimiter).map((d) => join(d, name + exe)).find((p) => existsSync(p));
const tool = (name) => [join(root, "target/tools/bin", name + exe), onPath(name)].find((p) => p && existsSync(p));
const bindgen = tool("wasm-bindgen");
if (!bindgen) { console.error("wasm-bindgen is not here. Once: cargo install wasm-bindgen-cli --version 0.2.130 --locked --root target/tools"); process.exit(1); }
const opter = tool("wasm-opt");
const cargo = (p, ...more) => run("cargo", ["build", "--profile", profile, "--target", triple, "-p", p, ...(jobs ? ["-j", jobs] : []), ...more]);
const made = (name) => join(target, triple, profile, name);

const tmp = join(target, "web");
rmSync(tmp, { recursive: true, force: true });
mkdirSync(tmp, { recursive: true });
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex").slice(0, 10);
const files = new Map(); // served path → bytes
const put = (path, bytes) => {
	const e = extname(path);
	const named = `${path.slice(0, -e.length)}-${hash(bytes)}${e}`;
	files.set(named, bytes);
	return named;
};
/** Every file under a folder, by its path from there; not what is only for working on the game (web/dev). */
const walk = (dir, from = dir) => (existsSync(dir) ? readdirSync(dir, { withFileTypes: true }).filter((e) => e.name !== "dev").flatMap((e) => (e.isDirectory() ? walk(join(dir, e.name), from) : [relative(from, join(dir, e.name)).replaceAll("\\", "/")])) : []);

// ── The game, once for each way of drawing ──
const build = {};
for (const kind of kinds) {
	console.log(`\n${kind} (${profile})`);
	cargo("fas_app", "--no-default-features", "--features", kind);
	const dir = join(tmp, kind);
	run(bindgen, ["--target", "web", "--no-typescript", "--out-dir", dir, made("fas_app.wasm")]);
	const wasm = join(dir, "fas_app_bg.wasm");
	if (opter && !fast) { run(opter, ["-O3", "--all-features", wasm, "-o", `${wasm}.o`]); renameSync(`${wasm}.o`, wasm); }
	const bytes = readFileSync(wasm);
	// What other crates bring in script of their own keeps its place beside the glue.
	for (const s of walk(join(dir, "snippets"))) files.set(`${kind}/snippets/${s}`, readFileSync(join(dir, "snippets", s)));
	build[kind] = { wasm: put(`${kind}/game.wasm`, bytes), js: `./${put(`${kind}/game.js`, readFileSync(join(dir, "fas_app.js")))}`, bytes: bytes.length };
}
// With only one built, it stands for the other too, so that the page can be tried.
build.webgpu ??= build.webgl;
build.webgl ??= build.webgpu;

// ── The sound: a small module for its own thread ──
const web = join(root, "web");
const audioToml = readFileSync(join(root, "crates/audio/Cargo.toml"), "utf8");
if (audioToml.includes("cdylib")) {
	cargo("fas_audio");
	const wasm = join(tmp, "audio.wasm");
	cpSync(made("fas_audio.wasm"), wasm);
	if (opter && !fast) { run(opter, ["-O3", "--all-features", wasm, "-o", `${wasm}.o`]); renameSync(`${wasm}.o`, wasm); }
	build.audio = put("audio.wasm", readFileSync(wasm));
} else console.log("\nfas_audio is not a cdylib yet: no sound in this build");

// ── The page ──
const read = (f) => readFileSync(join(web, f), "utf8");
const plain = new Set(["index.html", "sw.js", "manifest.webmanifest", "favicon.svg", "apple-touch-icon.png", "icon-192.png", "icon-512.png", "icon-maskable.png"]);
const sheets = ["base.css", "hud.css", "sheets.css", "chat.css"].filter((f) => existsSync(join(web, f)));
const named = {};
for (const f of walk(join(web, "fonts"))) named[`fonts/${f}`] = put(`fonts/${f}`, readFileSync(join(web, "fonts", f)));
/** Names in a text changed for the hashed ones. */
const rename = (text) => Object.entries(named).sort((a, b) => b[0].length - a[0].length).reduce((t, [a, b]) => t.replaceAll(a, b), text);
const css = rename(sheets.map(read).join("\n"));
named["app.css"] = put("app.css", Buffer.from(css));
// Scripts that name no other first, then boot.js, which names host.js.
for (const f of walk(web).filter((f) => f.endsWith(".js") && f !== "sw.js" && f !== "boot.js")) named[f] = put(f, Buffer.from(rename(read(f))));
named["boot.js"] = put("boot.js", Buffer.from(rename(read("boot.js"))));
// Anything else somebody has put in web/ goes as it is.
for (const f of walk(web).filter((f) => !named[f] && !plain.has(f) && !sheets.includes(f) && !f.endsWith(".css"))) files.set(f, readFileSync(join(web, f)));
build.worker = named["worker.js"];
build.worklet = named["audio-worklet.js"] ?? "";
files.set("index.html", Buffer.from(rename(read("index.html")).replace("/*BUILD*/", JSON.stringify(build))));
for (const f of plain) if (f !== "index.html" && f !== "sw.js" && existsSync(join(web, f))) files.set(f, readFileSync(join(web, f)));
const fixed = [...files.keys()].filter((f) => f !== "index.html").sort();
files.set("sw.js", Buffer.from(read("sw.js").replace("/*VERSION*/", hash(files.get("index.html"))).replace("/*FILES*/[]", JSON.stringify(fixed))));
files.set(".nojekyll", Buffer.alloc(0));

mkdirSync(out, { recursive: true });
for (const [f, bytes] of files) { mkdirSync(dirname(join(out, f)), { recursive: true }); writeFileSync(join(out, f), bytes); }
// What an older build left is taken away, but only from a folder that is one of ours.
for (const f of walk(out)) if (!files.has(f)) rmSync(join(out, f));

// ── What it weighs ──
const kb = (n) => `${(n / 1024).toFixed(1)}`.padStart(9);
console.log(`\n${"KB".padEnd(34)}      raw     gzip   brotli`);
const all = [0, 0, 0];
for (const [f, bytes] of [...files].sort((a, b) => b[1].length - a[1].length)) {
	const s = [bytes.length, gzipSync(bytes, { level: 9 }).length, brotliCompressSync(bytes, { params: { [z.BROTLI_PARAM_QUALITY]: fast ? 5 : 11 } }).length];
	s.forEach((n, k) => (all[k] += n));
	if (bytes.length > 4096) console.log(f.padEnd(34) + s.map(kb).join(""));
}
console.log("all".padEnd(34) + all.map(kb).join(""));
console.log(`\n${relative(root, out) || out}: ${files.size} files${opter ? "" : ". wasm-opt is not here, so that step was left out"}`);
if (!statSync(join(out, "index.html")).size) process.exit(1);
