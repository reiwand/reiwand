# Complete examples

Each example is a whole scene, with its `manifest.json`, in `docs/authoring/examples/<name>/`.
The first six run in the repository tests for a few hundred frames, with simulated pointer, sound
and properties, and their results are checked. To see them on screen:

```
reiwand-ctl scene preview docs/authoring/examples/clock -o DP-1 --console
```

(Change `DP-1` to the name of your output, or remove it to use all of them.)

### 1. A clock

*Folder `clock`.* The shortest script: without declaration, it uses the reduced interface. It
writes the time and the date in two text layers, in the language of whoever uses the wallpaper.

**`scripts/clock.js`**

```js
import { scene, time } from "reiwand";

export function update() {
    scene.layer("time").text = time.format("HH:mm");
    scene.layer("date").text = time.format("EEEE d MMMM");
}
```

The declaration in `scene.json` is just `"scripts": [{ "path": "scripts/clock.js" }]`.

### 2. A layer that follows the pointer

*Folder `follow-pointer`.* Three circles chase the pointer, each at its own rush. The smooth
movement does not depend on the frame rate: the step is `1 - exp(-rush * dt)`. It declares
`uses: ["pointer"]` and the manifest declares `"inputs": ["pointer"]`.

**`scripts/follow.js`**

```js
import { scene, input, engine } from "reiwand";

const followers = [
    { layer: scene.layer("head"), rush: 8 },
    { layer: scene.layer("middle"), rush: 4 },
    { layer: scene.layer("tail"), rush: 2 },
];
const [cx, cy] = engine.canvas.map((v) => v / 2);
const spot = followers.map(() => [cx, cy]);

export function update() {
    const [px, py] = input.cursor.scene;
    followers.forEach(({ layer, rush }, i) => {
        const step = 1 - Math.exp(-rush * engine.dt);
        spot[i][0] += (px - spot[i][0]) * step;
        spot[i][1] += (py - spot[i][1]) * step;
        layer.position = spot[i];
    });
}
```

### 3. A reaction to sound

*Folder `sound-reaction`.* A ring grows with the bass (rises fast and falls slowly) and the screen
brightens a little on each beat. It declares `uses: ["audio"]` and `"inputs": ["audio"]`.

**`scripts/pulse.js`**

```js
import { scene, audio, engine } from "reiwand";

const pulse = scene.layer("pulse");
const flash = scene.layer("flash");
let size = 1;
let shine = 0;

export function update() {
    const goal = 1 + audio.bass * 0.8;
    const speed = goal > size ? 30 : 4;
    size += (goal - size) * (1 - Math.exp(-speed * engine.dt));
    pulse.scale = size;
    pulse.opacity = 0.4 + audio.level * 0.6;

    shine = audio.beat ? 0.1 : Math.max(0, shine - engine.dt);
    flash.opacity = shine;
}
```

### 4. A property that changes a group of layers

*Folder `group-by-setting`.* A `moment` property (automatic, day or night) shows one of two groups
of layers. In automatic, it checks the time of day every minute. It uses `properties()` to learn
of the change and `setInterval` (declare `timers`).

**`scripts/moment.js`**

```js
import { scene, props, engine, setInterval } from "reiwand";

function chosen() {
    const setting = props.get("moment");
    if (setting !== "auto") return setting;
    return engine.daytime >= 0.25 && engine.daytime < 0.75 ? "day" : "night";
}

function show() {
    const moment = chosen();
    for (const group of ["day", "night"]) {
        scene.layer(group).visible = group === moment;
    }
}

export function properties() {
    show();
}

setInterval(show, 60000);
```

### 5. A random choice at the start

*Folder `random-at-start`.* On start it picks one of three shapes and rotates it. With
`"seed": null` in `clock`, each start gives a different one.

**`scripts/random.js`**

```js
import { scene } from "reiwand";

const shapes = ["circle", "square", "ring"];

export function init() {
    const picked = shapes[Math.floor(Math.random() * shapes.length)];
    for (const id of shapes) {
        scene.layer(id).visible = id === picked;
    }
    scene.layer(picked).rotation = Math.random() * 360;
    console.log("picked shape:", picked);
}
```

### 6. A state machine

*Folder `state-machine`.* A traffic light. The `states` table says how long each state lasts and
which one follows; `enter` changes state and `update` checks whether the time has passed.

**`scripts/traffic_light.js`**

```js
import { scene, engine, console } from "reiwand";

const states = {
    green: { lasts: 4, next: "amber" },
    amber: { lasts: 1.5, next: "red" },
    red: { lasts: 4, next: "green" },
};
let current = "";
let since = 0;

function enter(name) {
    current = name;
    since = engine.time;
    for (const light of Object.keys(states)) {
        scene.layer(light).opacity = light === name ? 1 : 0.12;
    }
    console.log("state:", name);
}

export function init() {
    enter("red");
}

export function update() {
    if (engine.time - since >= states[current].lasts) {
        enter(states[current].next);
    }
}
```

### 7. One module for many values

*Folder `spin-by-value`.* A single module spins two layers at different speeds: each `rotation`
of `scene.json` is tied with `{ "script", "fn", "params" }`.

**`scripts/spin.js`**

```js
import { engine } from "reiwand";

export const spin = (degrees, { params }) => ((degrees ?? 0) + params.speed * engine.dt) % 360;
```

**In `scene.json`**

```json
"scripts": [{ "path": "scripts/spin.js", "events": ["update"], "uses": [],
              "params": { "speed": { "type": "number", "default": 30, "min": -720, "max": 720 } } }]
```

The `blade_slow` layer spins at the speed from `params` and `blade_fast` changes its own:

```json
"transform": { "rotation": { "script": "scripts/spin.js", "fn": "spin", "invert": false },
               "scale": [1.0, 1.0], "skew": [0.0, 0.0], "origin": "anchor" }
```

```json
"transform": { "rotation": { "script": "scripts/spin.js", "fn": "spin", "invert": false,
                             "params": { "speed": -150 } },
               "scale": [1.0, 1.0], "skew": [0.0, 0.0], "origin": "anchor" }
```

### 8. A shake that keeps still with reduced motion

*Folder `calm-shake`.* Three circles tremble, moved by a script. The engine stops nothing a script
moves, so the script reads `engine.reducedMotion` and keeps them in place while the scene is drawn
with reduced motion. Try both with `reiwand-ctl scene render docs/authoring/examples/calm-shake
--time 1 -o shake.png` and the same with `--calm`.

**`scripts/shake.js`**

```js
import { scene, engine } from "reiwand";

const layers = ["tail", "middle", "head"].map((id) => scene.layer(id));
const [cx, cy] = engine.canvas.map((v) => v / 2);

export function update() {
    const strength = engine.reducedMotion ? 0 : 12;
    layers.forEach((layer, i) => {
        const wobble = (k) => strength * Math.sin(engine.time * (17 + 5 * i) + k * 2.1);
        layer.position = [cx + (i - 1) * 180 + wobble(0), cy + wobble(1)];
    });
}
```

### 9. A parallax that eases at a steady rate

*Folder `parallax-follow`.* The four layers move with the pointer at their own `parallax` depth, but
the script decides how the scene follows the pointer instead of the spring of `canvas.parallax.delay`:
each frame it moves its own point, which starts at the bottom-left corner, a share `min(1, rate × dt)` of the way to the pointer. It writes
`scene.parallax` with `pointer: 0`, so the engine adds nothing of its own, and an `offset` of
`2 × (point − 0.5)`, which the engine halves, so the scene moves exactly as the point does. It
declares `"uses": ["camera", "pointer"]`. The result comes one frame late, as every script result
does; `canvas.parallax` with `"follow": "steady"` and the same `rate` gives this movement with no
script and on the same frame. Try it with `reiwand-ctl scene render docs/authoring/examples/parallax-follow --simulate
--time 2 --pointer 0.1,0.1:0.9,0.9 -o follow.webp`.

**`scripts/follow.js`**

```js
import { scene, input, engine } from "reiwand";

const rate = 6.667;
let p = [0, 1];

export function update() {
    const goal = [input.cursor.x, input.cursor.y];
    const step = Math.min(1, rate * engine.dt);
    p = p.map((v, i) => v + (goal[i] - v) * step);
    scene.parallax = { pointer: 0, offset: p.map((v) => 2 * (v - 0.5)) };
}
```

### 10. Sound levels by group, handed to a shader as a table

*Folder `group-envelope`.* The scene declares two `listens`, `absolute` and `amplitude`, one with
`"channel": "left"` and one with `"channel": "right"`, and sets `audio` to `attack` 0.001 s and
`release` 0.01 s, the least smoothing there is, so the script reads each band almost as it is
measured: a steady tone whose peak is `a` of full scale reads `a`. On every frame the script reads
the 64 bands of each with `audio.heard(n)` and runs one law over them; every number of the law is a
`params` of the script, written in `scene.json`. It splits each channel into 8 groups of bands (the
first 16 bands, then groups of 7 and a last one of 6) and keeps an envelope for each group. The
frame time is kept between 0.0001 and 0.25 s. While the envelope of the first group is at `rearm`
or less and the loudest band reaches `rearm`, all envelopes start again at 1. Otherwise each one
heads for the larger of `floor` times the loudest band and the loudest band of its group: within
`settle` it lands there; above, it rises by at most `rise × dt`; below, it falls by `fall` times the
smaller of the distance and `dt`, so near the target it halves the distance each frame. Each band is
then divided by the envelope of its group (never by less than `minimum`), averaged at `average` per
second and moved at most `limit × dt` per frame. The envelopes keep moving in silence; while the
loudest band is under `cut`, the averages and the results go to 0. The 128 results, left then
right, go to the `table` parameter `levels` of the scene's own effect `meter`, whose shader reads
two of them with `table_at(0u, 1u)` and `table_at(0u, 13u)` and draws their mean through a
smoothstep as grey. A script result comes one frame late, so the script hands over the values one
step ahead, as if the sound stayed the same for one more frame. Try it with `reiwand-ctl scene
render docs/authoring/examples/group-envelope --simulate --fps 60 --time 1.5 --audio TRACK -o
meter.png`.

**`scripts/groups.js`**

```js
import { audio, engine, scene } from "reiwand";

const meter = scene.layer("meter").effect("meter");
const starts = [0, 16, 23, 30, 37, 44, 51, 58];
const group = Int32Array.from({ length: 128 }, (_, k) => (k < 64 ? 0 : 8) + starts.filter((s) => s <= k % 64).length - 1);
const amp = new Float32Array(128);
let law = null;
let now = null;

export function init({ params }) {
    law = params;
}

function envelope(last, top, dt) {
    const env = Float32Array.from(last ?? new Float32Array(16));
    if (env[0] <= law.rearm && top >= law.rearm) return env.fill(1);
    for (let g = 0; g < 16; g++) {
        let peak = 0;
        group.forEach((h, k) => h === g && (peak = Math.max(peak, amp[k])));
        const d = Math.max(law.floor * top, peak) - env[g];
        if (Math.abs(d) <= law.settle) env[g] += d;
        else env[g] += d > 0 ? Math.min(d, law.rise * dt) : -law.fall * Math.min(-d, dt);
    }
    return env;
}

function next(last, frame) {
    const dt = Math.min(0.25, Math.max(0.0001, frame));
    const top = Math.max(...amp);
    const env = envelope(last?.env, top, dt);
    const quiet = top < law.cut;
    const avg = quiet ? new Float32Array(128) : Float32Array.from(last?.avg ?? new Float32Array(128));
    const out = quiet ? new Float32Array(128) : Float32Array.from(last?.out ?? new Float32Array(128));
    const step = Math.min(1, law.limit * dt);
    for (let k = 0; k < 128 && !quiet; k++) {
        const x = amp[k] / Math.max(env[group[k]], law.minimum);
        avg[k] += (x - avg[k]) * Math.min(1, law.average * dt);
        out[k] += Math.min(step, Math.max(-step, avg[k] - out[k]));
    }
    return { env, avg, out };
}

export function update() {
    for (const side of [0, 1]) audio.heard(side).forEach((v, i) => (amp[side * 64 + i] = v));
    now = next(now, engine.dt);
    meter.set("levels", next(now, engine.dt).out);
}
```

**`effects/meter.wgsl`**

```wgsl
@fragment
fn fs_meter(in: VertexOut) -> @location(0) vec4<f32> {
    let v = clamp(0.5 * (table_at(0u, 1u) + table_at(0u, 13u)), 0.0, 1.0);
    let p = v * v * (3.0 - 2.0 * v);
    return vec4<f32>(p, p, p, 1.0);
}
```
