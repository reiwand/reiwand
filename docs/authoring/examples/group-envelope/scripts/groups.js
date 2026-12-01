import { audio, engine, scene } from "reiwand";

const meter = scene.layer("meter").effect("meter");
const starts = [0, 16, 23, 30, 37, 44, 51, 58];
const group = Int32Array.from({ length: 128 }, (_, k) => (k < 64 ? 0 : 8) + starts.filter((s) => s <= k % 64).length - 1);
const amp = new Float32Array(128);
let law = null;
let weight = null;
let now = null;

export function init({ params }) {
    law = params;
    weight = Float32Array.from({ length: 64 }, (_, i) => (i === params.weighted ? params.weight : 1));
}

function next(last, dt) {
    const top = Math.max(...amp);
    if (top < law.cut) return null;
    const env = new Float32Array(16);
    for (let g = 0; g < 16; g++) {
        let peak = 0;
        group.forEach((h, k) => h === g && (peak = Math.max(peak, amp[k])));
        const goal = Math.max(law.floor * top, peak);
        env[g] = last ? last.env[g] + Math.min(law.rise * dt, Math.max(-law.fall * dt, goal - last.env[g])) : 1;
    }
    const avg = Float32Array.from(last?.avg ?? amp.map(() => 0));
    const out = Float32Array.from(last?.out ?? amp.map(() => 0));
    const step = Math.min(1, law.limit * dt);
    for (let k = 0; k < 128; k++) {
        const x = amp[k] / Math.max(env[group[k]], law.minimum);
        avg[k] += (x - avg[k]) * Math.min(1, law.average * dt);
        out[k] += Math.min(step, Math.max(-step, avg[k] - out[k]));
    }
    return { env, avg, out };
}

export function update() {
    for (const side of [0, 1]) audio.heard(side).forEach((v, i) => (amp[side * 64 + i] = (v * weight[i]) / law.reference));
    now = next(now, engine.dt);
    const shown = now && next(now, engine.dt);
    meter.set("levels", shown?.out ?? amp.map(() => 0));
}
