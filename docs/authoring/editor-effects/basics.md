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

## Where the effects run

A picture the screen shows smaller than its size (up to 2.5 times) runs its effects on its own texels, and only the last step is drawn per pixel of the screen, so waves, shake and masks keep its fine detail. It costs more, as many texels as the picture shows. A picture shown larger follows the same rule: its texels for every step but the last, which is drawn per pixel of the screen with the picture's own filter. A text with **Fit letters to pixels** on `auto` runs every step on its own pixels, however small the screen shows it.

A menu under the effects chooses where the effects of a turned layer run: **With the screen**, after the turn, or **In the layer's plane**, where they run before the turn and the result is turned once, with one bilinear sample per pixel of the screen. A turned image then has its effects run on its own texels, as one that is not turned. The turn itself is one more read of the result: a picture with detail of one or two texels, whose last effect moves it (a wave, a shake), comes out a little softer turned than upright. An effect that does not move the picture (a tint, an opacity) loses nothing. **In the layer's plane, sharp** does the same and draws the last pass of the last effect through the turn, once per pixel of the screen: the turned picture is then as sharp as the upright one. This is `effect_plane`, `screen`, `layer` or `layer_sharp`; the first effect writes `screen`. In the terminal: `reiwand-ctl scene act DIR layer '{"effect_plane":{"layer":"title","plane":"layer"}}'`.

On a layer larger than the canvas, a wave, shake or shift shows the layer's own pixels past the canvas edge instead of a flat band.

