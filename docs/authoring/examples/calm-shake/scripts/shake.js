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
