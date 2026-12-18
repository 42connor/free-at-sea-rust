# Free at Sea

A game for the browser. You start with a raft, a skiff and empty pockets on a living sea. Build a home on the water, dive
for what you need, sail further each time, be off the land before dark, and find out what is under it all. Fifteen seas,
some of which show themselves only at night, in fog, or to somebody who has gone far enough.

This is the game written again from nothing in Rust, compiled to WebAssembly and drawn with WebGPU, or with WebGL 2 where
there is no WebGPU. Every model, sound and piece of ground is made by the code: there are no art files to load, and after
the first visit it plays without a connection.

## Play it here

You need [Rust](https://rustup.rs) 1.89 or later and Node 20 or later. Once:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked --root target/tools
```

Then:

```sh
node tools/build.mjs          # into dist/ (--fast builds sooner and runs a little slower)
node tools/serve.mjs          # http://localhost:4180
```

`dist/` is plain files with relative addresses: any static host will do, in any folder, with no special headers. If
`wasm-opt` (from Binaryen) is on the path, a full build uses it.

| In the address | |
|---|---|
| `?gl=1` | WebGL 2, even where there is WebGPU |
| `?mouse=drag` | The mouse is never taken: drag to look about |
| `?dev=1` | `window.fas` in the console, for driving the game by script |

## Keys

W A S D to walk, swim and steer, the mouse to look, Space to jump and rise, C to dive, Shift to run, E to use whatever is in
front of you, the left button to work, 1 to 9 for the parts in the bar, Tab for the workbench, M for the chart, Escape to
stop. All of them can be changed under Settings, and a game pad or fingers will do as well.

On a pad: sticks to walk and look, A to jump, X to use, Y for the next tool (or to turn a part), the bumpers along the bar,
right trigger to work, left trigger for the telescope; at a helm the triggers are the throttle and the
right bumper does the work.

## Test it

```sh
cargo test --workspace        # the rules, the models, the sound, the saves: no browser needed
cargo run -p fas_shot -- --help   # pictures of the game without a window
```

In the page, with `?dev=1`:

```js
fas.play({ seed: "test", sea: "isles", difficulty: "Creative" });   // a new world
fas.state();                                // where, what, how, and what the game says to do next
fas.act("Use"); fas.act({ Bar: 0 });        // a press (input::Act)
fas.ask({ Learn: "mask" });                 // something from a sheet (input::Ask)
fas.hold({ walk: [0, 1], run: true });      // held down, until fas.hold(null)
fas.run(30);                                // thirty seconds at once
fas.teleport(0, 20, 0); fas.look(1.5, 0); fas.hour(0.6); fas.weather("storm"); fas.give("wood", 10);
fas.stats();                                // how fast, how much, and when the first picture came
```

## How it is put together

| | |
|---|---|
| `crates/core` | All the rules, and nothing of the screen. The same seed and the same presses always make the same world. |
| `crates/draw` | What can be drawn, said without saying how: the contract between the next three. |
| `crates/models` | Every model, made in code. |
| `crates/view` | The game turned into pictures: what stands where, what grows, smoke and spray, the camera. |
| `crates/gfx` | Pictures on the screen, with wgpu. |
| `crates/audio` | All the sound, made by sums, in a thread of its own. |
| `crates/app` | The page: the loop, keys, saves, the interface in HTML over the canvas. |
| `crates/shot` | Pictures without a window, for looking at and for tests. |
| `web/`, `tools/` | The page's own files, the build and a server. |

Each frame the app gathers what is held down into an `Input` and gives it to `Game::tick`. What happened comes back as
events, which the sound, the view and the interface each hear. The view makes a `Frame` and the renderer draws it; the
interface is told one plain `Hud` and changes only what has changed.

The ground is meshed by two to four workers, each running the same module as the page, so the loop never waits for it.
They share no memory, since that needs headers many hosts cannot set: each piece is handed over whole.

Worlds are kept in the browser (IndexedDB), each with the save before it in case the last cannot be read, and can be put in
a file. Units are metres, seconds and radians; y is up, the still sea is y = 0, north is -z.

## Licence

[GPL-3.0](LICENSE), as the original Free at Sea is. The typeface is Anton, under the SIL Open Font License.
