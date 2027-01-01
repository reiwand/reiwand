# Space, forces and children

On this page: world space, control points, shapes, starting values, forces, emitters and children.

## Space, points, shapes and starting values

The fields behave as follows.

- **World space.** A `world` system moves in canvas pixels: the transform of its layer places,
  turns and scales particles, their speed and their shapes when they are born, and they are drawn
  without it, so moving the layer afterwards leaves them where they are. Gravity and the other
  forces act along the directions of the canvas, and targets, colliders and control points of the
  layer move with it. Each layer that draws a `world` system moves particles of its own.
- **Control points.** `at` is in pixels of the layer, or of the canvas with `space: world`; a point
  that follows the cursor goes back to the center of the canvas when the pointer leaves. A shape
  with `at` is drawn around that point, turned by its `angle`. The `points` of a layer's `instance`
  and the `point(n, [x, y])` of scripts move points `p0` to `p7` for that layer; a `null` entry
  of `points` leaves that point to the system.
  Without `points`, `p0` is the pixel (0, 0) of the layer, the top-left corner of its frame and not
  the middle of the canvas that the layer turns around; it moves, turns and scales with the layer in
  both spaces, exactly like a target or center given as `[0, 0]`. To aim at the middle of the system,
  give `p0` an `at` of half the canvas.
- **Shapes.** `inner` cuts a box of that size out of the middle of a `box`, which births fill evenly.
  `scale` stretches a `circle` into an ellipse and `sign` keeps its positive (1) or negative (−1)
  half along x and along y. A `sphere` draws the three coordinates of a point of the ball and uses
  its z as depth only with `perspective`: the depth of a birth is `init.depth` plus `depth` of the
  shape plus the z of the point (the same rule as `around`, so a system that wants only the ball
  has no `init.depth`, or one of `[0, 0]`), and a system without `perspective` drops z, which leaves
  births spread as the picture of a ball seen from the front, thicker towards the middle than a
  disc (the share of births inside 0.6 of the radius is 0.49, against 0.36 for a disc). The
  x and y of the point go through `space` and the control point `at` like those of a `circle`,
  so they are turned and scaled with the placement; z is not. `push` moves each point `v` of the
  ball (after `inner` and `sign`) to `v + push·v/|v|`, the length of `v` taken over x, y and z
  together, so a point keeps its direction and side and the middle gets an empty hole; a point at
  the very middle (`v = 0`) stays there. With `rz` 0 the result is a disc with a round hole of
  radius `push` whose births keep the spread of a ball seen from the
  front: the share at a normalised distance ρ from the hole (0 at the hole, 1 at the edge) has the
  density 3ρ√(1 − ρ²). Unlike `inner` of a `circle` (even by area, so loaded towards the edge) or
  of a `sphere` (a shell that leaves nothing when the ball is flat), it keeps the hole with any
  depth radius. The radius for the speed given by `radial` is measured from the
  middle in the plane. `tilt` of `init` and the turn of `around` do not depend on it. Both paths
  draw the same point from the same random numbers.
- **Starting values.** A range `[min, max, exponent]` picks `min + (max − min) · u^exponent`.
  `alpha` replaces the alpha of the color. `hsv` picks the hue in degrees (with `steps`, one of that
  many hues from one end of the range to the other), the saturation and the value from 0 to 1
  (prefilled `[1, 1]`);
  `palette` picks one of its colors and moves its hue by up to `noise[0]` half turns and its
  saturation and value by up to `noise[1]` and `noise[2]`. `radial` adds a speed away from the center
  of the shape (the center of the canvas for `edge` and `mask`, the direction of `angle` for a
  `point`), and `inherit` adds the velocity of the pointer or of a control point, times a number
  picked from `speed`.

## Forces, emitters and children

- **Forces.** `window` fades a force in between its first two fractions of the life and out between
  the last two. `attractor`, `vortex` and `orbit` weaken with distance as the inverse square, the
  inverse and not at all by default; with a `radius` they do nothing beyond it and weaken as
  `1 − d / radius` (`linear`) or its square (`inverse_square`). A `vortex` with `inner` and `outer`
  turns fully inside `inner` and fades out at `outer`, and its `ring` pulls particles toward a circle
  of that `radius` with `pull`, fully at `width` pixels away. `axis` is required in every `vortex` and
  every `around` shape: three numbers, a direction of length 1 (between 0.999 and 1.001; the editor
  pre-fills `[0, 0, 1]`, which is the plain turn on the screen). A `vortex` accelerates particles
  tangentially around the line through `center` along `axis`, and `inner`, `outer`, `falloff` and `ring`
  measure the distance to that line; an `around` shape places births on the circle of its `radius` that
  lies in the plane perpendicular to `axis`. Depth (z, towards the viewer) only moves with
  `canvas.perspective`: without it the z part of the axis is ignored and the particles see the axis
  projected on the screen. `turbulence` scrolls its noise `speed`
  pixels per second to the right, changes it `time_scale` times as fast and scales its x and y by
  `mask`. The `turbulence` force uses a periodic noise of 256 cells and the host wraps its phase,
  so it does not jump with the clock left on for days; with `smooth` and `gyro`,
  `depth_parallax` also follows the phone's tilt. `noise_field` picks one number `u` from 0 to 1
  for each particle (the random number every particle draws when it is born) and gives it the
  strength `s = strength.min + u·(strength.max − strength.min)` (pixels per second squared, negative
  pushes the other way) and the phase `φ = phase.min + u·(phase.max − phase.min)` (pixels). It reads
  the noise at `p = (x + φ + t·drift, y + φ + t·drift, z + φ + t·drift)·scale`, `t` being the
  seconds of the clock of the system and `drift` in pixels per second, and accelerates the particle by
  `s·mask·(N(p.x, p.y, p.z), N(p.z, p.x, p.y), N(p.y, p.z, p.x))`, times its `window`, read once per
  simulation step at the position and clock of the start of the step and integrated as a plain
  acceleration: the step adds acceleration·step to the velocity (1/60 s live), with no damping or
  scaling of its own (the `drag` force and `cap` of the system act on the sum of the forces as
  always), and the position then moves by velocity·step; the third part goes into the speed in depth
  the same way. `N` is a
  3D simplex noise of one octave over the standard table of 256 permutations `perm`: the point is
  skewed by 1/3 into the cells `i`, `j` and `k` of x, y and z and unskewed by 1/6, each of the four
  corners of its simplex adds `(0.6 − d²)⁴` times the dot product of its offset `d` with one of the
  12 edge gradients (nothing where `d²` is above 0.6), and the sum is multiplied by 32, so it stays
  within −1 and 1. The corner at cell offset `(a, b, c)` takes the gradient
  `perm[i + a + perm[j + b + perm[k + c]]] % 12`, all indices taken modulo 256, except the last
  corner `(1, 1, 1)`, which takes it from `perm[i + 1 + perm[j + 1 + perm[k]]] % 12`. Unlike the curl of `turbulence`
  it has divergence, so particles gather where it converges. `z` is the depth with `perspective`,
  and the third part moves the depth; a system without `perspective` reads the noise at `z = 0` and
  ignores the third part of `mask`. The noise repeats every 128 units along the diagonal, so the
  host wraps `t·drift·scale` by 128 and it does not jump with the clock left on for days. The GPU
  and the processor compute the same noise. `oscillate` picks a frequency, a scale and a phase for each particle (each from its own random number; `phase` is a range in turns, each end within −40 to 40, and a fixed phase repeats every turn) and moves it around
  where it would be without drifting (the up-and-down wave runs `y` turns ahead of the across one: 0.25, a quarter of a turn, traces a circle, 0 and 0.5 a diagonal line and the values between an ellipse; both scaled by `mask`; `y` is always written and acts only on a position sway), fades its
  alpha by up to the scale or grows and shrinks its size by that fraction. `cap` limits the speed,
  `torque` adds degrees per second to the spin each second, `spin_drag` slows the spin and
  `slow_near` multiplies the speed every 1/60 s by `factor` near its target, fading to no effect
  between `inner` and `outer`.
- **Emitters.** `delay` and `duration` count from the start of the system or from the last
  `play()`; a finished emitter, with no particle alive, lets the scene sleep. `periodic` alternates
  emission and pause for times picked from the seed. One-time bursts fire whenever the emitter
  starts: at first, after its `delay`, at each `periodic` window and after `play()`. `max_per_step`
  keeps the rest of the births for the next steps.
- **Children.** `static` children emit on their own around the origin of their parent. `spawn` and
  `death` children start the one-time bursts of their emitters (one particle when they have none, at
  most 1000) where each particle is born or dies, in the same step, and `follow` children are born
  `rate` times a second at each living particle, ride along with it unless their system is `world`,
  and die with it. The births of a `follow` child are counted on the age of the particle it follows:
  when the `rate` of its emitter is a plain number and the emitter has no `audio_gate`, the births of
  each step are `floor(rate·age) − floor(rate·age one step before)` (the age counted in seconds from
  the step after the particle is born, with 1/1000 of a birth of slack against rounding), at most
  `ceil(rate·step)` in a step, so the first child is born `1/rate` seconds after its particle and
  the frames do not depend on any seed. When the `rate` follows a value or the sound, or the emitter
  is gated by the sound, each step draws `floor(rate·step + r)` with `r` from 0 to 1
  drawn from the seeds, the same average with the frames of each birth drawn. The immediate bursts
  of the emitter of a `follow` child (the ones without `at`, `every` or `on`) fire once, in the first
  step of the particle it follows, as those of a `spawn` child do (a `follow` child with no bursts
  starts none there); the other bursts do not act on children. `prewarm_each` (seconds; it is a field of the
  entry of `children` that makes the system a child, so a system that is not a child has none and a scene that
  gives it one is refused; it is always written, `0` is a value written and not a default, and means the case above; 0 to 10; only on `follow` children whose emitters all have a plain-number `rate` and no
  `audio_gate`, and at most 100 particles for each particle of the parent, `rate·prewarm_each` summed over the
  emitters: otherwise the scene is invalid, and `pack check` says so) counts the births of a `follow` child on
  `age + prewarm_each` instead of `age`, as if its emitter had run `prewarm_each` seconds before the particle
  it follows was born. In the first step of that particle the births owed (`floor(rate·(age + prewarm_each))`,
  at most 1000 an emitter) are all made at once: the `b`-th (from 1) is already `age + prewarm_each − b/rate`
  seconds old (the ones whose `life` is already over are not born), moved along its velocity for that age; from
  the next step on the births are the ones of the formula above on the shifted age. Shapes of children are placed around the particle, moved by `offset` and turned
  by `angle`; `scale` also scales their sizes. `probability` is drawn once per particle and `max`
  limits the children born in a step; at most 1024 births and 1024 deaths of a system start children
  in a step. With `points_from` the child reads the control points of its parent instead of its own
  (*Control points of children* below). A child that is born from its
  parent (`spawn`, `death` or `follow`) cannot start particles from a `layer`. The systems of a flock are drawn
  in order, the root first and then its children, and each one with its own `render.blend` (`layer` is the blend
  of the layer that draws the flock): a smoke drawn `normal` can have sparks drawn `add`. Nothing is re-sorted.
- **Control points of children.** Where the points of a child are depends on its `on`, and
  `points_from` only changes whose list is read.
  - A `static` child stands at the `at` written in `p0` of its parent ([0, 0] when `p0` has none or
    follows the cursor), moved by `offset`, turned by `angle` and scaled by `scale`. Its points are
    measured from there, its own and the ones it takes with `points_from`, in shapes and in forces:
    with `p0` at (100, 60) and `p1` at (400, 60) in the parent, the child finds them at (200, 120)
    and (500, 120). They fall on the points of the parent when its `p0` is at [0, 0], when `offset`
    is minus that `p0`, or when the points have `space: world`, which nothing of this moves; a point
    that follows the cursor is at the cursor.
  - A `spawn`, `death` or `follow` child reads two lists. Its forces, the `distance:pN` of a remap and
    `init.inherit` take the points of the parent with `points_from`, and they are where the forces of
    the parent find them: `offset`, `angle` and `scale` do not move them. Its shapes always take its
    own points, with or without `points_from`, as distances from the particle it is born at, turned
    and scaled with the child.
  - A child of a child takes the points written in its direct parent, not the ones that parent takes
    with `points_from`. When the direct parent is a child, its own `offset`, `angle` and `scale` move
    the points that the forces of its children read.
  - A child may name only points of its own list, also with `points_from`: give it as many as it
    names. One that the parent does not have is read as [0, 0].
  - The points that a layer moves, with the `points` of its `instance` or with `point()`, are those
    of the system the layer draws. They do not reach its children: neither the points a child takes,
    nor its own, nor the place of a `static` child. An `at` that follows a value does reach them. The
    `speed`, `life` and `time_scale` of the `instance` act on the children too.
- **Children in depth.** A child of a system with `perspective` that has `perspective` of its own is
  born at the depth of its parent plus its own `init.depth`, and a `follow` child moves in depth
  with its parent; with `velocity` in `inherit` it also adds the speed in depth of its parent to its
  own `init.depth_speed` (and takes it every step with `follow_inherit`); a child without `perspective` is born where its parent is drawn, at
  `f / (f + z)` times its size and inherited speed, and a `follow` child moves as far as its parent
  is drawn to move.
