<!--
SPDX-License-Identifier: AGPL-3.0-or-later
SPDX-FileCopyrightText: 2026 Armagan Bice
-->

# Audio Visualizer

`concat.audio-visualizer`: a built-in Concat effect that draws spectrum bars over the picture. They stand as tall as the sound under them is loud and can be laid out as a row, a ring, a mirrored row, a meter's lit blocks or a set of waves.

![The five styles: Bars, Radial, Double, Blocks and Wave](preview.jpg)

*Left to right: Bars, Radial, Double, Blocks, Wave.*

## How it moves

A shader is given the picture, not the sound, so the window listens for it. The bars stand as tall as the **Sound Level** knob says, and **Follow the Sound** writes that knob from the sound itself:

1. Right-click the effect layer on the timeline and choose **Follow the Sound**.
2. Concat reads every clip heard under the layer, from the same waveform data the lanes draw. A muted lane is skipped; each clip's trims, speed, volume and fades are taken into account.
3. How loud they are together, thirty times a second, is laid on **Sound Level** as keys, in one undo step:
   - silence is 0;
   - the loudest the layer hears is 100;
   - after a hit the level falls back over about half a second, like a meter's needle.

Run it again after the sound or the layer changes; it replaces the keys it wrote before. Without keys, Sound Level is a fixed height that can be set or keyed by hand.

The shader cannot hear frequencies, so the bands do not split the sound into lows and highs. Instead:

- The lows rise first. A quiet passage moves them and leaves the highs low; a loud one lifts the whole row.
- Each band wanders on its own about the level, six new heights a second, eased from one to the next.
- In silence the bars rest at their floor.

## Using it

1. Open the **Effects** tab in the media pane and go to **Stylize** (it is also on the **Flash** shelf).
2. Drag **Audio Visualizer** onto a lane **above** the video. An effect layer changes the lanes beneath it, so on a lane below the video it shows nothing.
3. Drag the layer's end out to cover as much of the video as it should.
4. Right-click the layer and choose **Follow the Sound**.
5. Select the layer and set the knobs under **Effects** in the inspector.

Clicking the card only auditions the effect over the preview; double-click it or press **+** to lay it at the playhead.

### Placing it on the preview

With the layer selected, a box appears round the meter on the preview. **Drag anywhere on the preview** to move it:

- It snaps to the frame's edges and centre, and to other pictures, as a clip does.
- Hold **Shift** to keep it on one axis.
- One drag is one undo step.

The drag writes **Move Across** and **Move Up**, so the same place can also be typed in. The box has no corner or rotation grips; use **Width** and **Height** for its size.

A click inside the box selects the layer rather than the picture under it, because the layer is on top.

## Styles

| Style  | What it draws |
|--------|---------------|
| Bars   | A row of bars standing on a line near the bottom of the frame. |
| Radial | A ring of bars round the middle. The lows are at the top, mirrored down both sides to meet in the highs at the bottom. |
| Double | The row of bars growing up and down from a middle line, mirrored. |
| Blocks | A level meter: each band is a stack of lit segments, coloured from **Low Color** at the bottom to **High Color** at the top. |
| Wave   | Three lines swinging about a middle line: a wide slow one for the lows, a tight quick one for the highs and one between, each with a soft glow and pinched to nothing at the ends. |

Bars, Double, Blocks and Wave share one strip. Switching between them keeps the meter where it is; Radial sits round the middle instead.

## Settings

| Setting     | Range        | Default   | What it does |
|-------------|--------------|-----------|--------------|
| Style       | see above    | Bars      | How the bands are drawn. |
| Bars        | 16–96        | 48        | How many bands. Radial mirrors them, so it shows half as many around each side. |
| Sound Level | 0–100 %      | 70        | How loud the sound is, so how tall the bands stand. **Follow the Sound** writes it as keys. |
| Height      | 10–100 %     | 60        | How tall the bands can reach: up to 45 % of the frame's height for the row styles, or the ring's reach. |
| Width       | 10–100 %     | 80        | How much of the frame's width the row takes. For Radial, the ring's size, where 80 % is its default size. |
| Move Across | −50–50 %     | 0         | Moves it right (positive) or left, as a share of the frame's width. |
| Move Up     | −50–50 %     | 0         | Moves it up (positive) or down, as a share of the frame's height. |
| Opacity     | 0–100 %      | 92        | How strongly the bars cover the picture. It is the package's intensity knob. |
| Low Color   | colour       | gold      | The colour of the low bands (the bottom segments in Blocks). |
| High Color  | colour       | turquoise | The colour of the high bands (the top segments in Blocks). |

The bars are laid over the picture with straight alpha, so they show over a transparent layer as well as an opaque one. Their edges are softened over a pixel, so they stay clean at any export size.

## Files

| File            | What it is |
|-----------------|------------|
| `effect.toml`   | The manifest: the knobs, the shader entry, the card, and the `[stage]` and `[sound]` tables. |
| `effect.wgsl`   | The shader. It is worked in the display encoding (`space = "display"`), where the two default colours were picked. |
| `fixtures.toml` | Probes: flat-colour pictures through the shader, with the middle pixel pinned from the GPU's own rendering. |
| `preview.jpg`   | The picture at the top of this file. It is not part of the package. |

The shelf's card is `src/crates/concat/cards/concat.audio-visualizer.jpg`, drawn by the app on a GPU.

## For package authors: the `[stage]` table

This package introduced an optional manifest table that lets any effect which draws something in a place it chooses (a meter, a badge) be dragged on the preview:

```toml
[stage]
across = "across"   # the knob a drag to the right raises
up = "up"           # the knob a drag towards the top raises
bounds = [          # centre across, centre down, width, height
    "50 + across",
    "if(style == 1, 50 - up, 88 - up - 22.5 * height / 100)",
    "if(style == 1, 2 * (14 + 26 * height / 100) * width / 80 / aspect, width)",
    "if(style == 1, 2 * (14 + 26 * height / 100) * width / 80, 45 * height / 100)",
]
```

- **`across` and `up`** name two of the package's `float` or `int` knobs.
  - A drag moves each by as much as the pointer travels, in percent of the frame, held to the knob's range.
  - A knob that has keys gets a key at the playhead.
- **`bounds`** is the box drawn round the drawing.
  - It is four expressions in the package expression language, over the knobs and `aspect` (the frame's width over its height).
  - They give the centre across, the centre down, the width and the height. Across values are in percent of the frame's width, down values in percent of its height.
  - Without `bounds` the box is the whole frame.
- The manifest is refused at load when the table:
  - is on anything but an effect with a `[wgsl]` shader;
  - names a knob that does not exist or is not a number;
  - names the same knob twice;
  - reads a name in `bounds` that is neither a knob nor `aspect`;
  - has `bounds` that do not come to numbers at every knob's default, minimum and maximum.

The drag only works when the package is the **first** effect on the layer.

## For package authors: the `[sound]` table

A second optional table lets any effect move with the sound:

```toml
[sound]
level = "level"   # the knob Follow the Sound writes the loudness into
```

- **`level`** names a `float` knob with `animate = true` whose range covers 0 to 100.
- With the table, an effect layer whose **first** effect is the package gets **Follow the Sound** on its right-click menu. The command writes the loudness under the layer into the knob as keys: 0 for silence, 100 for the loudest the layer hears.
- The shader reads the knob as it reads any other. It still hears nothing itself.
- The manifest is refused at load when the table is on anything but an effect with a `[wgsl]` shader, or names a knob that does not exist, is not a keyable `float`, or does not hold 0 to 100.

## Testing

```powershell
cd src
cargo test -p concat-effects --lib
cargo test -p concat-render --features gpu --lib every_package_probe_holds
```

- The first loads every built-in package, checks its manifest (including `[stage]` and `[sound]`) and its fixtures.
- The second draws every probe on the GPU.
- `concat-cli check` refuses `concat.` packages, so it cannot be used on this one.

To see a still of the effect:

```powershell
concat-cli preview picture.png out.jpg --effect concat.audio-visualizer --width 540 --height 960 --moment 1.1 --set style=4 --set height=80 --set level=90
```

## Licence

AGPL-3.0-or-later, as the rest of Concat.
