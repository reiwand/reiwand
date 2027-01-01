export const state = globalThis.__reiwand;
delete globalThis.__reiwand;
export const setup = state.setup;
export const MAX = { timers: 64, spawned: 256, watched: 512, lines: 20, line: 512, shared: 256, size: 65536, layers: 512 };
export const channels = ["left", "right", "average"];
const bands = () => Object.fromEntries(channels.map((c) => [c, new Float32Array(64)]));

const RealDate = Date;
const given = () => {
    const u = new RealDate(state.frame.wall * 1000);
    const local = [u.getUTCFullYear(), u.getUTCMonth(), u.getUTCDate(), u.getUTCHours(), u.getUTCMinutes(), u.getUTCSeconds()];
    return new RealDate(...local, u.getUTCMilliseconds()).getTime();
};
function GivenDate(...args) {
    if (!new.target) return new RealDate(given()).toString();
    return Reflect.construct(RealDate, args.length ? args : [given()], new.target);
}
const follow = () => {
    Object.defineProperties(GivenDate, { name: { value: "Date" }, length: { value: 7 } });
    GivenDate.prototype = RealDate.prototype;
    RealDate.prototype.constructor = GivenDate;
    Object.assign(GivenDate, { now: given, parse: RealDate.parse, UTC: RealDate.UTC });
    const now = () => state.frame.time * 1000;
    Object.assign(globalThis, { Date: GivenDate, performance: Object.freeze({ now, timeOrigin: given() }) });
};

state.frame = {
    time: 0,
    dt: 0,
    wall: setup.wall?.[0] ?? 0,
    zone: setup.wall?.[1] ?? "",
    props: {},
    actions: [],
    screen: [...setup.canvas],
    view: [0, 0, ...setup.canvas],
    fps: 60,
    quality: 3,
    calm: false,
    settling: false,
    mode: "wallpaper",
    cursor: { x: 0.5, y: 0.5, inside: false, buttons: 0 },
    audio: {
        ...bands(),
        bass: 0,
        mid: 0,
        treble: 0,
        level: 0,
        beat: false,
        heard: Array.from({ length: setup.listens }, () => new Float32Array(64)),
        given: {},
    },
    timelines: {},
    events: [],
    reads: {},
    touches: [],
    sounds: [],
    videos: {},
    ended: [],
};
if (setup.wall) follow();
Object.assign(state, { buffers: {}, fresh: false, loading: "", started: false, out: null });

export const records = new Map();
export const timers = new Map();
export const [pending, stopped] = [[], []];
export const SECTIONS = ["values", "layers", "timelines", "particles", "sounds", "turn", "videos", "effects", "spawned", "order", "watch", "wake", "busy", "console", "stopped", "open", "stage", "storage", "meshes", "rigs"];
export const [dirty, touched] = [new Set(SECTIONS), new Set()];
const equal = (a, b) => Object.is(a, b) || (Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((x, i) => Object.is(x, b[i])));
export const put = (target, key, value) => !equal(target[key], value) && ((target[key] = value), true);
let [current, second, lines] = [null, -1, 0];

export const record = (path) => {
    if (!records.has(path)) records.set(path, { path, failed: false, failures: 0, stopped: false, error: "" });
    return records.get(path);
};
export const owner = () => current ?? record(state.loading);
export const need = (api) => {
    const path = owner().path;
    if (setup.checked && !(setup.uses[path] ?? []).includes(api)) throw new TypeError(`${path} uses ${api} without declaring it in scene.json`);
};

const plain = (text) => text.replace(/[\u0000-\u001f\u007f-\u009f]/g, " ").slice(0, MAX.line);

export function show(v) {
    if (typeof v === "string") return v;
    if (v instanceof Error) return `${v.name}: ${v.message}`;
    try {
        return JSON.stringify(v) ?? String(v);
    } catch {
        return String(v);
    }
}

const place = (e) => {
    const stack = typeof e?.stack === "string" ? e.stack : "";
    const hit = stack.split("\n").map((l) => /([^\s()]+\.js):(\d+)(?::\d+)?\)?\s*$/.exec(l)).find(Boolean);
    return hit ? ` (${hit[1]} line ${hit[2]})` : "";
};

export function log(level, args) {
    const now = Math.floor(state.frame.wall);
    if (now !== second) [second, lines] = [now, 0];
    if (++lines > MAX.lines) return;
    pending.push(plain(`${level} ${owner().path}: ${args.map(show).join(" ")}`));
}

export function guard(mod, f, ...args) {
    if (mod.stopped) return undefined;
    const outer = current;
    current = mod;
    try {
        return f(...args);
    } catch (e) {
        const said = show(e) + place(e);
        mod.failed = true;
        mod.error = said;
        log("error", [said]);
        return undefined;
    } finally {
        current = outer;
    }
}

export function stop(mod, why) {
    if (mod.stopped) return;
    mod.stopped = true;
    stopped.push(plain(`${mod.path}: ${why}`));
    dirty.add("stopped");
    for (const [id, t] of timers) if (t.owner === mod) timers.delete(id);
}
