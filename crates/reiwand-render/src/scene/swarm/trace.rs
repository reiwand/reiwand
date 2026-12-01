use super::kit::Look;
use super::traced::drawn;
use reiwand_scene::{Affine, Cloud, Lean, Particle, Sim};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;

pub(super) struct Seen {
    pub(super) layer: String,
    pub(super) system: String,
    pub(super) look: Look,
    pub(super) canvas: Affine,
    pub(super) lean: Option<Lean>,
    pub(super) pixeled: bool,
}

struct Kept {
    herd: usize,
    part: usize,
    parent: Option<usize>,
    head: Value,
    particle: Particle,
}

struct Tracer {
    to: Box<dyn Write>,
    failed: Option<std::io::Error>,
    frame: Option<u64>,
    steps: HashMap<usize, u64>,
    born: HashMap<(usize, usize, u32), (usize, Option<u32>)>,
    seen: HashMap<(usize, usize), Seen>,
    kept: Vec<Kept>,
}

thread_local! {
    static TRACE: RefCell<Option<Tracer>> = const { RefCell::new(None) };
}

pub fn trace_particles(to: Option<Box<dyn Write>>) -> std::io::Result<()> {
    let old = TRACE.with(|t| t.replace(to.map(Tracer::new)));
    let Some(mut old) = old else { return Ok(()) };
    old.flush();
    old.failed.map_or(Ok(()), Err)
}

fn with(f: impl FnOnce(&mut Tracer)) {
    TRACE.with(|t| t.borrow_mut().as_mut().map(f));
}

pub(super) fn tracing() -> bool {
    TRACE.with(|t| t.borrow().is_some())
}

pub(super) fn frame() {
    with(|t| {
        t.flush();
        t.seen.clear();
        t.frame = Some(t.frame.map_or(0, |f| f + 1));
    });
}

pub(super) fn step(herd: usize, warming: bool, sims: &[Sim], clouds: &[Cloud], hosts: &[Option<usize>]) {
    with(|t| t.step(herd, warming, (sims, clouds), hosts));
}

pub(super) fn seen(herd: usize, part: usize, seen: Seen) {
    with(|t| {
        t.seen.entry((herd, part)).or_insert(seen);
    });
}

fn row(s: &Sim, id: u32) -> Option<(usize, Option<u32>)> {
    let k = id.wrapping_sub(s.ids[1]);
    if s.mode[0] != 0 || k >= s.total() {
        return None;
    }
    let e = (0..7).find(|e| k < s.births[*e]).unwrap_or(7);
    let order = s.orders[e].wrapping_add(k - if e == 0 { 0 } else { s.births[e - 1] });
    let n = s.emitters[4 * e + 1][1];
    Some((e, (s.shapes[e] == 0 && n >= 1.0).then(|| order % n as u32)))
}

impl Tracer {
    fn new(to: Box<dyn Write>) -> Tracer {
        let (steps, born, seen) = (HashMap::new(), HashMap::new(), HashMap::new());
        Tracer { to, failed: None, frame: None, steps, born, seen, kept: Vec::new() }
    }

    fn step(
        &mut self,
        herd: usize,
        warming: bool,
        (sims, clouds): (&[Sim], &[Cloud]),
        hosts: &[Option<usize>],
    ) {
        let step = self.steps.entry(herd).or_insert(0);
        let Some(clock) = sims.first().map(|s| s.clock) else { return };
        let head = json!({
            "step": *step,
            "time": f64::from(clock[1]) + f64::from(clock[0]),
            "phase": if warming { "prewarm" } else { "shown" },
            "frame": self.frame.unwrap_or(0),
        });
        *step += 1;
        for (part, (sim, cloud)) in sims.iter().zip(clouds).enumerate() {
            for p in cloud.particles.iter().filter(|p| p.age < p.life) {
                if let Some(found) = row(sim, p.id) {
                    self.born.insert((herd, part, p.id), found);
                }
                let parent = hosts.get(part).copied().flatten();
                self.kept.push(Kept { herd, part, parent, head: head.clone(), particle: *p });
            }
        }
    }

    fn flush(&mut self) {
        for kept in std::mem::take(&mut self.kept) {
            let line = self.line(&kept);
            if self.failed.is_none()
                && let Err(e) = writeln!(self.to, "{line}")
            {
                self.failed = Some(e);
            }
        }
        if self.failed.is_none()
            && let Err(e) = self.to.flush()
        {
            self.failed = Some(e);
        }
    }

    fn line(&self, k: &Kept) -> Value {
        let p = &k.particle;
        let (emitter, row) =
            self.born.get(&(k.herd, k.part, p.id)).copied().map_or((None, None), |(e, r)| (Some(e), r));
        let seen = self.seen.get(&(k.herd, k.part));
        let shown = seen.and_then(|s| drawn(&s.look, p, (s.canvas, s.lean, s.pixeled)));
        let mut line = k.head.clone();
        let fields = json!({
            "layer": seen.map(|s| s.layer.clone()),
            "system": seen.map(|s| s.system.clone()),
            "part": k.part,
            "emitter": emitter,
            "parent": k.parent.map(|h| json!({"part": h, "id": p.host[1]})),
            "id": p.id,
            "row": row,
            "number": p.rand,
            "age": p.age,
            "life": p.life,
            "position": [p.pos[0], p.pos[1], p.depth[0]],
            "velocity": [p.vel[0], p.vel[1], p.depth[1]],
            "drawn": shown.as_ref().map(|d| json!({
                "canvas": d.canvas,
                "size": d.size,
                "rotation": d.rotation,
                "color": d.color,
            })),
        });
        if let (Some(line), Value::Object(more)) = (line.as_object_mut(), fields) {
            line.extend(more);
        }
        line
    }
}
