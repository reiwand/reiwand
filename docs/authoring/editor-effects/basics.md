# Adding effects

On this page: what each thing is, adding effects and arranging them.

## What each thing is

- An **effect** changes how a layer is drawn: it blurs it, tints it, warps it, moves it. A layer can have several; each one works on the result of the previous one.
- A **parameter** is a setting of an effect (a radius, a color, an image, a point).
- A **mask** limits where the effect is seen, or where the whole layer is seen.
- An **adjustment layer** draws nothing of its own: it applies its effects to everything below it.
- A **package effect** is one that you write yourself, with a descriptor (the list of its parameters) and a shader in WGSL code. It travels inside the scene.

## How to add an effect to a layer

**Where it is:** the inspector of a layer (any but a sound layer), in the button bar at the top.

**Steps:**

1. In the **Layers** tab, choose the layer.
2. In the inspector, click **Add an effect**.
3. The **Add an effect** dialog opens. Type in the search box to find an effect by its name or its description, or go through the list, grouped by category.
4. Click the effect. It is added at the end of the layer's effect list and the dialog closes. **Cancel** closes the dialog without adding anything.

The **Add** button in the **Effects** row of the inspector does the same: it opens this dialog and creates nothing until you choose an effect.

Each entry in the list shows the effect's name, its description (in Spanish if the system is in Spanish) and its cost, for example “(cost 2.2)”. The cost is the work it asks of the graphics card; see [How to see what an effect costs](adjust-and-cost.md#how-to-see-what-an-effect-costs).

The effects you write in the package appear in the same list, with their category and their description.

**In the terminal:** the `effects` action with `add`; also `reiwand-ctl scene act DIR effects`. The catalog list comes from `reiwand-ctl scene catalog DIR [--category CATEGORY] [--json]`. See [actions](../actions.md).

## How to see the effects of a layer, reorder them and remove them

**Where it is:** in the layer's inspector, the **Effects** field.

**Steps:**

1. Choose the layer. The **Effects** field says how many items it has (“2 items”).
2. Open the **Edit…** dropdown and choose an **Item** (1, 2, 3…). The inspector switches to that effect.
3. With the effect chosen, the buttons of the inspector bar are:
   - **Up**: goes back to the layer.
   - **Raise** and **Lower**: change the effect's place in the list. Changing the order changes the result, because each effect works on what the previous one left.
   - **Remove** (the trash icon): removes the effect.
4. The fields of the chosen effect are **Effect** (switches to another effect), **Enabled** (a switch to turn it off without removing it), **Name** (a name of your own, optional), **Optional** and **Mask**, and below them its parameters.

**Optional:** if the scene is too heavy for the computer, the program first skips the effects marked **Optional**. See [How to see what an effect costs](adjust-and-cost.md#how-to-see-what-an-effect-costs).

**In the terminal:** the `effects` action with `add`, `set` (parameters, name, **Enabled**, **Optional**), `remove` and `move`; also `reiwand-ctl scene act DIR effects`. See [actions](../actions.md).

## How to choose where the effects run

**Where it is:** in the **Effects** panel, the menu under the list of effects (in the layer's inspector when Effects is not its own panel). It shows on an image, video or mesh layer that has effects.

**Steps:**

1. Choose the layer.
2. Open the menu under the effects and choose:
   - **On screen pixels**: the effects read the picture as the screen shows it. This is how every scene made before drew.
   - **On picture texels**: a picture shown smaller than its size runs its effects on its own texels, and only the last step is drawn per pixel of the screen. Waves, shake and masks on such a picture then keep its own detail instead of a fixed outline around the areas they move. It costs more.

On a picture shown at its size or larger, both choices draw the same. The first effect you add to a layer chooses **On screen pixels**.

**In the terminal:** the `layer` action with `effect_density`; also `reiwand-ctl scene act DIR layer '{"effect_density":{"layer":"background","density":"picture"}}'`. See [actions](../actions.md).

Two more menus under the effects choose how the result of the effects is drawn on the screen at the end:

- **Edge to edge** or **0.15 texel inside**: the second reads the result a little inside every side, stretched over the same box, as some other programs do. This is `effect_edge`, `exact` or `inset`.
- **Multiplied by alpha** or **Multiplied last**: the second takes the colour the effects wrote as it is and multiplies it by their alpha while drawing, each read on its own. This is `effect_output`, `premultiplied` or `straight`.

The first effect you add writes **from edge to edge** and **already multiplied**, as every scene drew before. In the terminal: `reiwand-ctl scene act DIR layer '{"effect_edge":{"layer":"title","edge":"inset"}}'` and `'{"effect_output":{"layer":"title","output":"straight"}}'`.

One more menu chooses where the effects of a turned layer run: **With the screen**, as every scene drew before, or **In the layer's plane**, where they run before the turn and the result is turned once, with one bilinear sample per pixel of the screen. With the texels of the picture, a turned image then keeps its own detail as one that is not turned. This is `effect_plane`, `screen` or `layer`; the first effect writes `screen`. In the terminal: `reiwand-ctl scene act DIR layer '{"effect_plane":{"layer":"title","plane":"layer"}}'`.

The next menu chooses what of the layer the effects see: **Only inside the canvas**, as every scene drew before, or **The whole layer**, where a wave, shake or shift on a layer larger than the canvas shows its own pixels past the canvas edge instead of a flat band. It costs more, because the effects run on the whole layer. This is `effect_area`, `canvas` or `layer`; the first effect writes `canvas`. In the terminal: `reiwand-ctl scene act DIR layer '{"effect_area":{"layer":"background","area":"layer"}}'`.

A text layer has one more menu, what its effects are given: **Multiplied by alpha**, as every scene drew before, or **Over what is behind**, where the colour of the text is mixed over what is behind the layer by how much of each pixel the letters cover and that coverage squared is the alpha. With **Multiplied last**, a text then draws as some other programs draw it. This is `effect_input`, `premultiplied` or `blended`; the first effect on a text writes `premultiplied`. In the terminal: `reiwand-ctl scene act DIR layer '{"effect_input":{"layer":"title","input":"blended"}}'`.
