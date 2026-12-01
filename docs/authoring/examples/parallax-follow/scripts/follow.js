import { scene, input, engine } from "reiwand";

const rate = 6.667;
let p = null;

export function update() {
    const goal = [input.cursor.x, input.cursor.y];
    p ??= goal;
    const step = Math.min(1, rate * engine.dt);
    p = p.map((v, i) => v + (goal[i] - v) * step);
    scene.parallax = { pointer: 0, offset: p.map((v) => 2 * (v - 0.5)) };
}
