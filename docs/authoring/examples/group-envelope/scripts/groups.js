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
