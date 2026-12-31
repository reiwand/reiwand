# External inputs of a render

The render of `reiwand-ctl scene render` is also a library call, for programs that need to hand it its inputs as data:
`reiwand_editor::rehearsal::render(&RenderInputs)` returns the frames (`reiwand_render::Reel`). The command builds a
`RenderInputs` from its options and calls the same function, so the library and the command draw the same bytes for the
same inputs. A program that uses the library calls `reiwand_render::serve_script_host()` first thing in its `main`, as
`reiwand-ctl` does: the scripts of a scene run in a child copy of the program, never in its own process.

`RenderInputs` holds the scene folder (`dir`), the second of the first frame (`time`), `simulate`, `frames` and `fps`
(the step is `1/fps`), `size` or `screen`, the make-believe `pointer` and `click`, the sound file (`audio`),
`scene_sound`, the `media` track file, the wall clock (`wall`, the clock of the computer when absent), `quality`,
`battery`, `calm`, `language`, and three inputs the command does not offer:

- `seed`: when given it takes the place of the scene's `clock.seed` for this render.
- `births`: where the births of the emitters come from. `BirthsInput::default()` is the engine's own draws.
  `BirthsInput::new(source)` takes a `reiwand_scene::BirthInputs`, asked once for every birth the engine makes.
- `heard`: rows that the `listens` of the scene hand to the scripts, by frame.

These inputs are data only. Nothing that changes how the engine steps or draws enters through them, and only this
render takes them: the service, the app and the phone have no such entry.

## Births

The engine asks `birth(&BirthAsked) -> BirthGiven` for each birth: prewarm births, bursts, the steady rate and the
births of child systems. `BirthAsked` names the particle `system` (its id in the scene), the `emitter` (its index in the
system), the `count` of that birth within the emitter since the scene started (0 first, back to 0 when the scene
restarts) and, for a child system, the number of the `parent` particle. The order is
fixed for the same scene, seed and step: systems in scene order, a child after its parent, emitters in order, births in
count order. A birth is asked before the engine checks for room, so a birth dropped because the system is full was
still asked: the births of a burst or of the steady rate above the `capacity`, the ones `max_per_step` held back and
the capacity then drops, and the births of a child system that is full or past the `max` of its link. They are asked
after the births of their emitter that the step keeps, take the next counts and draw nothing, so the `count` of a
later birth does not depend on the room there was. What the engine never makes is not a birth and is not asked: the
children of a parent whose `probability` draw fails, and what goes beyond the limits of the engine itself (1000 births
of an emitter for one parent in a step, 1024 parents of a step).

Every value of `BirthGiven` is optional, and an absent one is drawn by the engine as usual. Each value of a birth has a
draw of its own, so giving one never moves another, and a source that answers nothing draws the same bytes as no
source.

| Value | Unit | Meaning |
|---|---|---|
| `place` | px | `[x, y, depth]` from the middle of the emitter's shape (the point, the centre of a box, circle or sphere, the middle of a line), before the emitter's transform |
| `speed` | px/s | `[x, y, depth]`, in the same space; the speed the emitter carries is added |
| `size` | px | before the scale of the system; not below 0 |
| `turn` | deg | the angle at birth |
| `turn_speed` | deg/s | |
| `tilt` | 0..1 | the four numbers of the tilt of the particle, each below 1 |
| `life` | s | not below 0 |
| `colour_draw` | 0..1 | the number that chooses the birth colour: the place between two colours or along the stops, the entry of a palette, the hue of a hue range |
| `frame_draw` | 0..1 | the number that chooses the picture frame |

What a child takes from its parent (place, colour, size, speed) and the rules of the birth step apply after the given
values, as for any birth.

## What the listens hand over

`heard` is a list of `ListenRows { listen, frames, frames_32, frames_16 }`: `listen` is the index in the scene's
`listens`, and each of the three lists holds one entry per frame the render plays, `Some` row or `None`: 64 numbers in
`frames`, 32 in `frames_32`, 16 in `frames_16`. Frame 0 is the first frame played: with `simulate`, the step at second
0, then every step up to the last shown frame; without it, the first shown frame. A given row is what
`audio.heard(slot, size)` returns on that frame for its size, as given. A size with no row is reduced as usual from the
64 numbers of that frame, the given ones or the ones the engine hears. A given row wins over `audio` and `scene_sound`
for that listen and that frame. A listen that is not named, a `None` entry and a frame past the end of a list hear as
usual. Value links to the sound and `audio.bass`, `mid`, `treble`, `level` and `beat` do not read a listen and are not
changed.
