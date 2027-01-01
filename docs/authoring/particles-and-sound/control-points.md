# Control points, children and depth

`points` defines up to 8 points (`p0` to `p7`) with `at` (which can follow a value), `follow:
"cursor"`, `space` and `angle`. Points can be used in shapes, forces and `init.inherit`. `p0` is
the origin of the system unless `points` changes it. A point that follows the pointer returns to
the center when the pointer leaves.

`children` adds other systems to this one, on their own or born from its particles: each child is `{ "system", "on",
"probability", "max", "offset", "angle", "scale", "points_from", "inherit", "follow_inherit", "prewarm_each" }`.
`on` is `static` (emits on its own, around the origin of the parent), `spawn` or `death` (a burst where each
particle of the parent is born or dies) or `follow` (born at their own rate on each live particle
and go with it: with a `rate` that is a plain number the first one is born 1/`rate` seconds after the
particle and the rest at that pace, on the same frames with any seed; a `rate` that follows a value
or the sound is drawn step by step; a burst of the child's emitter fires in the step the
particle is born). `inherit` copies `color`, `size`, `alpha` or `velocity`. They can nest two levels
and never loop back to themselves.

`points_from` makes the child use the points of its parent, where the parent has them, instead of its own.
To end a branch where a beam ends, put the ends of the beam in two points of the parent, give the child as
many points and set `points_from`: a `static` child can use them in its shapes and forces, and a `spawn`,
`death` or `follow` child in its forces (its shapes keep its own points, measured from the particle).
When an end moves, by a value in its `at`, by the `instance` of a layer or by a script's `point()`, the
branches go with it.

`prewarm_each` is a number of seconds, always written (`0.0` leaves the child as it was): on a `follow`
child it makes each particle of the parent be born with the trail its child would have grown in that many
seconds. The child emitter must have a plain-number `rate` and no `audio_gate`; at most 10 seconds,
and at most 100 particles (`rate` times `prewarm_each`, summed over the child's emitters) for each particle of
the parent. The particles of the trail are born together in the step the parent particle is born, each one
already as old as its birth moment makes it and moved along its own velocity for that age (forces and
colliders of the child act from then on; a particle whose `life` has already passed is not born), and the next
one is born when the count of `rate·(age + prewarm_each)` completes the next whole particle. Other kinds
(`static`, `spawn`, `death`) must write `0.0`. `pack check` and every scene reader refuse a value that breaks this.

With `perspective`, each particle keeps a depth `z` and is drawn smaller the farther away it is.
`init.depth` and `init.depth_speed` set it.

```json
    {
      "id": "stars", "type": "particles", "system": "stars",
      "blend": "add", "cache": false, "color": "#ffffff", "depth_test": false, "effects": [],
      "opacity": 1.0, "parallax": [0, 0], "solid": false,
      "transform": { "origin": "anchor", "rotation": 0.0, "scale": [1.0, 1.0], "skew": [0.0, 0.0] },
      "visible": true
    }
```

```json
  "particles": {
    "rockets": {
      "capacity": 200,
      "emitters": [
        {
          "shape": { "point": [960, 1040] }, "rate": 0,
          "bursts": [{ "count": 1, "every": 1.6, "at": 0 }], "audio_gate": false, "delay": 0,
          "duration": null, "inherit": 0
        }
      ],
      "init": {
        "life": [1.1, 1.5, 1], "speed": [700, 850, 1], "angle": [255, 285, 1], "size": [10, 12, 1],
        "color": ["#ffe9a8", "#ffb347", 1], "frame": [0.0, 0.0, 1], "gradient": [], "remap": [],
        "rotation": [0.0, 0.0, 1], "spin": [0.0, 0.0, 1],
        "tilt": { "angle": [[0, 0], [0, 0]], "angle_exponent": 1.0, "spin": [[0, 0], [0, 0]] }
      },
      "forces": [{ "gravity": { "plane": [0, 500], "depth": 0 }, "window": [0, 0, 1, 1] }],
      "render": {
        "trail": {
          "length": 12, "width": 0.6, "segments": null, "subdivide": 0, "textured": false, "look": "kept",
          "uv_scale": 1, "uv_scroll": 0
        },
        "angle": null, "aspect": 1, "blend": "layer", "color_over_life": [], "cycles": null, "fps": 12.0, "lit": false,
        "mix": false, "size_over_life": []
      },
      "children": [
        {
          "system": "stars", "on": "death", "inherit": ["color"], "angle": 0,
          "follow_inherit": false, "offset": [0, 0], "points_from": false, "prewarm_each": 0.0, "probability": 1.0,
          "scale": 1.0
        },
        {
          "system": "trail", "on": "follow", "inherit": [], "angle": 0,
          "follow_inherit": false, "offset": [0, 0], "points_from": false, "prewarm_each": 0.5, "probability": 1.0,
          "scale": 1.0
        }
      ],
      "collide": [], "lock": [], "points": [], "prewarm": 0.0, "seed": 0, "space": "local"
    },
    "fireflies": {
      "capacity": 600, "space": "world", "prewarm": 3,
      "points": [
        { "at": [960, 540], "angle": 0, "space": "local" },
        { "follow": "cursor", "angle": 0, "space": "local" }
      ],
      "emitters": [
        {
          "shape": {
            "around": {
              "at": "p0", "count": 24, "radius": 420, "speed": 20, "arc": 360.0, "axis": [0, 0, 1],
              "mode": "repeat", "restart": false
            }
          },
          "rate": 40, "periodic": { "on": [4, 6], "off": [1, 2] }, "max_per_step": 4,
          "audio_gate": false, "bursts": [], "delay": 0, "duration": null, "inherit": 0
        }
      ],
      "init": {
        "life": [3, 6, 1], "speed": [10, 30, 2], "angle": [0, 360, 1], "size": [6, 14, 1],
        "hsv": { "hue": [50, 120], "sat": [0.5, 0.9], "val": [0.9, 1], "steps": 0 },
        "alpha": [0.5, 1, 1],
        "remap": [
          {
            "input": "life", "in": [3, 6], "output": "size", "out": [1, 0.3], "op": "mul",
            "clamp_in": false, "clamp_out": false, "wave": "none"
          }
        ],
        "color": ["#ffffff", "#ffffff", 1], "frame": [0.0, 0.0, 1], "gradient": [],
        "rotation": [0.0, 0.0, 1], "spin": [0.0, 0.0, 1],
        "tilt": { "angle": [[0, 0], [0, 0]], "angle_exponent": 1.0, "spin": [[0, 0], [0, 0]] }
      },
      "forces": [
        {
          "turbulence": {
            "strength": 40, "scale": 0.003, "mask": [1, 1], "speed": 0, "time_scale": 1
          },
          "window": [0, 0, 1, 1]
        },
        {
          "attractor": { "target": "p1", "strength": 4000, "radius": 500, "falloff": "linear" },
          "window": [0, 0, 1, 1]
        },
        {
          "oscillate": {
            "what": "alpha", "from": "top", "freq": [0.5, 1.5], "scale": [0.2, 0.5], "mask": [1, 1],
            "phase": [0.0, 0.0], "y": 0.25
          },
          "window": [0, 0, 1, 1]
        },
        { "drag": 0.3, "window": [0, 0.2, 0.8, 1] }
      ],
      "render": {
        "size_over_life": [[0, 0], [0.2, 1], [1, 0]], "cutout": [0.1, 0.9, 1], "order": "newest",
        "angle": null, "aspect": 1, "blend": "layer", "color_over_life": [], "cycles": null, "fps": 12.0, "lit": false,
        "mix": false
      },
      "children": [], "collide": [], "lock": [], "seed": 0
    },
    "stars": {
      "capacity": 3000,
      "emitters": [
        {
          "shape": { "point": [0, 0] }, "rate": 0,
          "bursts": [{ "count": 60, "at": 0, "every": null }], "audio_gate": false, "delay": 0,
          "duration": null, "inherit": 0
        }
      ],
      "init": {
        "life": [0.9, 1.6, 1], "speed": [80, 320, 1], "angle": [0, 360, 1], "size": [5, 9, 1],
        "color": ["#ffffff", "#9ad1ff", 1], "frame": [0.0, 0.0, 1], "gradient": [], "remap": [],
        "rotation": [0.0, 0.0, 1], "spin": [0.0, 0.0, 1],
        "tilt": { "angle": [[0, 0], [0, 0]], "angle_exponent": 1.0, "spin": [[0, 0], [0, 0]] }
      },
      "forces": [
        { "gravity": { "plane": [0, 160], "depth": 0 }, "window": [0, 0, 1, 1] }, { "drag": 0.8, "window": [0, 0, 1, 1] }
      ],
      "render": {
        "size_over_life": [[0, 1], [1, 0]], "color_over_life": [[0, "#ffffff"], [1, "#ffffff00"]],
        "angle": null, "aspect": 1, "blend": "layer", "cycles": null, "fps": 12.0, "lit": false, "mix": false
      },
      "children": [], "collide": [], "lock": [], "points": [], "prewarm": 0.0, "seed": 0,
      "space": "local"
    },
    "trail": {
      "capacity": 400,
      "children": [],
      "collide": [],
      "emitters": [
        {
          "audio_gate": false,
          "bursts": [],
          "delay": 0,
          "duration": null,
          "inherit": 0,
          "rate": 20,
          "shape": {
            "point": [
              0,
              0
            ]
          }
        }
      ],
      "forces": [
        {
          "gravity": {
            "plane": [
              0,
              160
            ],
            "depth": 0
          },
          "window": [
            0,
            0,
            1,
            1
          ]
        },
        {
          "drag": 0.8,
          "window": [
            0,
            0,
            1,
            1
          ]
        }
      ],
      "init": {
        "angle": [
          0,
          360,
          1
        ],
        "color": [
          "#ffffff",
          "#9ad1ff",
          1
        ],
        "frame": [
          0.0,
          0.0,
          1
        ],
        "gradient": [],
        "life": [
          0.5,
          0.8,
          1
        ],
        "remap": [],
        "rotation": [
          0.0,
          0.0,
          1
        ],
        "size": [
          5,
          9,
          1
        ],
        "speed": [
          80,
          320,
          1
        ],
        "spin": [
          0.0,
          0.0,
          1
        ],
        "tilt": {
          "angle": [
            [
              0,
              0
            ],
            [
              0,
              0
            ]
          ],
          "angle_exponent": 1.0,
          "spin": [
            [
              0,
              0
            ],
            [
              0,
              0
            ]
          ]
        }
      },
      "lock": [],
      "points": [],
      "prewarm": 0.0,
      "render": {
        "angle": null,
        "aspect": 1,
        "blend": "layer",
        "color_over_life": [
          [
            0,
            "#ffffff"
          ],
          [
            1,
            "#ffffff00"
          ]
        ],
        "cycles": null,
        "fps": 12.0,
        "lit": false,
        "mix": false,
        "size_over_life": [
          [
            0,
            1
          ],
          [
            1,
            0
          ]
        ]
      },
      "seed": 0,
      "space": "local"
    }
  }
```
