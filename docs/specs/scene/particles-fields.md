# Particle fields

Systems may also use these fields. A scene with particle systems names `particles`; some fields
name a feature of their own. A scene holds up to 32 systems, each with up to 8 emitters, 16 forces
and 8 colliders and 30 s of `prewarm`. Control points are named `p0` to `p7`: `p0` is the origin of the system unless `points`
sets it, and every other name must be one of `points`. Targets and centers of forces, `around`,
`between` and `init.inherit` take a point, `"cursor"` or a control point.

The particle fields, part by part:

- [The fields](particles-fields/fields.md): every field with its meaning and feature.
- [Space, forces and children](particles-fields/space-forces-children.md): world space, control points, shapes, starting values, forces, emitters and children.
- [Looks and births](particles-fields/look-and-births.md): how particles look and where they are born.
- [Shaders, colliders and limits](particles-fields/shaders-colliders-limits.md): particle shaders, keeping distance, flocks, colliders, ropes, long trails, limits and instances.
