<!--
SPDX-License-Identifier: AGPL-3.0-or-later
SPDX-FileCopyrightText: 2026 Armagan Bice
-->

# Audio Visualizer

**Bars, rings, meters and waves that rise and fall with the sound of your video.** Lay it over a clip, choose *Follow the Sound*, and drag it where you want it. It is built into Concat: nothing to install, and nothing leaves your machine.

![The five styles: Bars, Radial, Double, Blocks and Wave](preview.jpg)

*Left to right: Bars, Radial, Double, Blocks, Wave.*

| | |
|---|---|
| **Package** | `concat.audio-visualizer` |
| **Where** | **Effects** tab, **Stylize** (also on the **Flash** shelf) |
| **Good for** | Music videos, podcasts, lyric clips, audiograms |
| **Drawn by** | One WGSL shader, the same in the preview and the export |

**Contents:** [Quick start](#quick-start) · [Styles](#styles) · [Recipes](#recipes) · [Settings](#settings) · [Placing it](#placing-it-on-the-preview) · [Follow the Sound](#follow-the-sound) · [Limits](#limits) · [Troubleshooting](#troubleshooting) · [For package authors](#for-package-authors) · [Development](#development)

## Quick start

1. Open the **Effects** tab in the media pane and go to **Stylize**.
2. Drag **Audio Visualizer** onto a lane **above** your video. An effect layer changes only the lanes beneath it.
3. Stretch the layer over the part of the video it should cover.
4. Right-click the layer and choose **Follow the Sound**.
5. With the layer selected, drag on the preview to place it, and set the look under **Effects** in the inspector.

Clicking the card only auditions the effect. Double-click it, or press **+**, to lay it at the playhead.

## Styles

| Style | What it draws | Lows and highs |
|---|---|---|
| **Bars** | A row of bars standing on a line near the bottom of the frame | Left to right |
| **Radial** | A ring of bars round the middle, its two halves mirrored | Top to bottom |
| **Double** | A row of bars growing up and down from a middle line | Left to right |
| **Blocks** | A level meter: each band is a stack of up to 14 lit segments | Left to right; the colour runs bottom to top |
| **Wave** | Three glowing lines swinging about a middle line, pinched at the ends | A wide slow line, a middle one and a tight quick one |

Bars, Double, Blocks and Wave share one strip, so switching between them keeps the visualizer in place. Radial sits round the middle of the frame instead.

## Recipes

Starting points, drawn by the effect itself. A knob that is not listed stays at its default.

![Five recipes: a strip along the bottom edge, a ring, a centred row, a corner meter and a wide wave](recipes.jpg)

| Recipe | Style | Bars | Height | Width | Move Across | Move Up |
|---|---|---|---|---|---|---|
| **Edge to edge**, along the bottom | Bars | 64 | 35 | 100 | 0 | −12 |
| **Ring** round a logo or cover | Radial | 96 | 80 | 80 | 0 | 0 |
| **Podcast row** across the middle | Double | 72 | 60 | 90 | 0 | 24.5 |
| **Corner meter**, bottom left | Blocks | 16 | 45 | 25 | −34 | 0 |
| **Wide wave** across the middle | Wave | 48 | 70 | 100 | 0 | 22 |

The picture has them in this order, left to right and top to bottom, with Sound Level at 85 (90 for the wave).

- **One solid colour:** set Low Color and High Color the same.
- **Subtler, over a busy picture:** lower Opacity.
- **A round logo in the middle:** the ring's inside stays clear, 28 % of the frame's height across at Width 80.

## Settings

| Setting | Range | Default | What it does |
|---|---|---|---|
| **Style** | five styles | Bars | How the bands are drawn. |
| **Bars** | 16–96 | 48 | How many bands. Radial shows half as many on each side. Wave always draws three lines, so this hardly changes it. |
| **Sound Level** | 0–100 % | 70 | How loud the sound is, so how tall the bands stand. **Follow the Sound** writes it as keyframes. |
| **Height** | 10–100 % | 60 | How far the bands can reach. At 100 % a row takes 45 % of the frame's height. |
| **Width** | 10–100 % | 80 | How much of the frame's width a row takes. For Radial, the size of the ring. |
| **Move Across** | −50–50 % | 0 | Right (positive) or left, as a share of the frame's width. |
| **Move Up** | −50–50 % | 0 | Up (positive) or down, as a share of the frame's height. |
| **Opacity** | 0–100 % | 92 | How strongly it covers the picture. |
| **Low Color** | colour | gold `#F5B842` | The low bands; in Blocks, the bottom segments. |
| **High Color** | colour | turquoise `#2ED4BF` | The high bands; in Blocks, the top segments. |

Sizes and places are shares of the frame, and edges are softened over a pixel, so it looks the same at any export size. It also draws over transparent pictures.

## Placing it on the preview

Select the layer, and a box appears round the visualizer. **Drag anywhere on the preview** to move it.

- It snaps to the frame's edges and centre, and to other pictures, as a clip does.
- Hold **Shift** to keep it on one axis.
- One drag is one undo step.
- If Move Across or Move Up has keyframes, the drag sets one at the playhead, so the visualizer can travel.

The box has no corner or rotation grips. Use **Width** and **Height** for the size.

## Follow the Sound

A shader is given the picture, not the sound. So Concat listens for it, and writes what it hears into **Sound Level** as ordinary keyframes.

```mermaid
flowchart LR
    A[Clips heard under the layer] --> B[Waveform data the timeline draws]
    B --> C[Loudness, 30 times a second]
    C --> D[Keyframes on Sound Level]
    D --> E[Shader: preview and export]
```

**What it hears.** Every video and audio clip under the layer, added together. It counts trims, constant speed, volume and fades, and skips muted lanes and clips.

**What it writes.**

- **100** is the loudest passage under the layer. The top 2 % is levelled off, so one click does not flatten everything else.
- **0** is silence: anything more than 42 dB below full scale.
- After a hit, the level falls from top to bottom in about half a second, like a meter's needle.
- Keyframes go only where the level turns or bends, so there are far fewer than thirty a second.

**What you can do with it.** The result is plain keyframes: edit, move or delete them like any others. The whole run is one undo step, and running it again replaces every keyframe on Sound Level.

**How the bands move.** The shader gets one number, the loudness, and spreads it over the bands:

- The lows rise first. A quiet passage moves them and leaves the highs low; a loud one lifts the whole row.
- Each band also wanders a little on its own, to a new height six times a second.
- In silence the bars rest at a thin floor instead of vanishing.

## Limits

- **It follows loudness, not frequencies.** The bands do not show the real bass and treble. It is a look, not a measuring instrument.
- **It does not update by itself.** Run Follow the Sound again after changing the sound, or after moving or trimming the layer.
- **It does not hear everything.** Volume keyframes and audio effects on a clip are not counted. A clip with a speed curve and its pitch kept is read at its average speed, so the match can drift.
- **It must be the first effect on its layer** to be dragged on the preview or to follow the sound.

## Troubleshooting

| What you see | What to do |
|---|---|
| Nothing appears | Put the layer on a lane **above** the video, and check that the playhead is inside it. |
| The bars move but ignore the sound | Run **Follow the Sound**. Until then Sound Level is one fixed height, and the bars only wander. |
| **Follow the Sound** is missing from the menu | Right-click the effect *layer*, not a clip. The visualizer must be the layer's first effect. |
| **Follow the Sound** is greyed out | Unlock the layer's lane. |
| "No sound plays under this layer" | The clips under it are muted, silent, or outside the layer's stretch. |
| The bars no longer match the sound | Something changed since the last run. Run it again. |
| The preview does not drag it | Select the layer, check that the lane is not locked, and make the visualizer its first effect. |
| The bars are too low | Raise **Height**. Sound Level is overwritten the next time the command runs. |

## For package authors

The visualizer brought two optional tables to `effect.toml`. Any effect drawn by a shader can use them.

### `[stage]`: dragged on the preview

For an effect that draws something in a place it chooses, such as a meter or a badge.

```toml
[stage]
across = "across"   # the knob a drag to the right raises
up = "up"           # the knob a drag towards the top raises
bounds = [          # centre across, centre down, width, height
    "50 + across",
    "50 - up",
    "width",
    "height",
]
```

- **`across` and `up`** name two different `float` or `int` knobs. A drag moves each by as much as the pointer travels, in percent of the frame, held to the knob's range.
- **`bounds`** is the box drawn round the drawing: four expressions over the knobs and `aspect`, the frame's width over its height. Values across are in percent of the frame's width, values down in percent of its height. Without it, the box is the whole frame.

### `[sound]`: moved by the sound

```toml
[sound]
level = "level"     # the knob Follow the Sound writes into
```

- **`level`** names a `float` knob with `animate = true` that holds 0 to 100.
- The effect's layers get **Follow the Sound** on their menu. The shader reads the knob like any other.

### What is refused

Both tables are checked when the package loads, and a wrong one is refused with the reason:

- either table on an effect that has no `[wgsl]` shader;
- a knob that does not exist, or is of the wrong kind;
- the same knob for `across` and `up`;
- a `level` knob that cannot be keyed, or does not hold 0 to 100;
- `bounds` that read an unknown name, or do not come to numbers at every knob's default, minimum and maximum.

## Development

| File | What it is |
|---|---|
| [`effect.toml`](effect.toml) | The manifest: the knobs, the shader entry, the card, `[stage]` and `[sound]` |
| [`effect.wgsl`](effect.wgsl) | The shader |
| [`fixtures.toml`](fixtures.toml) | Probes: flat colours through the shader, with the middle pixel pinned |
| `preview.jpg`, `recipes.jpg` | The pictures on this page |
| [`sound.rs`](../../../concat/src/studio/sound.rs) | Follow the Sound |
| [`stage.rs`](../../../concat/src/studio/stage.rs) | Dragging on the preview |
| [`manifest.rs`](../../src/manifest.rs) | Reading and checking the two tables |

**Test it.** The first checks every built-in package's manifest and fixtures; the second draws every probe on the GPU; the third covers Follow the Sound.

```sh
cd src
cargo test -p concat-effects --lib
cargo test -p concat-render --features gpu --lib every_package_probe_holds
cargo test -p concat --lib studio::sound
```

**Draw a still** without opening the editor. `--moment` is the time in seconds and `--set` turns a knob; styles count from 0 (Bars) to 4 (Wave).

```sh
cargo run -p concat-cli -- preview picture.png out.jpg --effect concat.audio-visualizer --width 1280 --height 720 --moment 1.1 --set style=1 --set bars=96 --set height=80 --set level=85
```

`concat-cli check` refuses packages named `concat.`, so it cannot be used on this one.

## Licence

AGPL-3.0-or-later, as the rest of Concat.
