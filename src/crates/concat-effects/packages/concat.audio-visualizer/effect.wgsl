// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Armagan Bice

// Audio Visualizer: spectrum bars drawn over the picture - in a row standing
// on a line near the bottom, mirrored up and down, as a meter's lit blocks,
// as swinging wave lines, or in a ring round the middle - as tall as the
// sound is loud. A shader hears no sound, so the window listens for it and
// writes the loudness into `level` as keys; see `[sound]` in effect.toml.
// Worked in the display
// encoding, where the two swatches were picked; edges are softened over a
// pixel so the bars stay clean at any size.

struct Params {
    style: f32,
    bars: f32,
    level: f32,
    height: f32,
    width: f32,
    across: f32,
    up: f32,
    opacity: f32,
    low: vec4<f32>,
    high: vec4<f32>,
}

const TAU: f32 = 6.28318531;

// How tall band `band` of `n` stands now, 0..1. The sound sets how tall:
// `level` is how loud it is - written as keys by Follow the Sound - and the
// lows take more of it than the highs, as music's spectrum does. A shader
// hears no frequencies, so each band wanders on its own about that, six
// new heights a second eased from one to the next, and stands still in
// silence.
fn level(band: f32, n: f32) -> f32 {
    let loud = clamp(params.level, 0.0, 100.0) / 100.0;
    let t = max(frame.clip_time, 0.0);
    let steps = t * 6.0;
    let k = floor(steps);
    let f = smoothstep(0.0, 1.0, fract(steps));
    let wander = mix(hash(vec2<f32>(band, k), 3.0), hash(vec2<f32>(band, k + 1.0), 3.0), f);
    let x = band / max(n - 1.0, 1.0);
    // The lows rise first: a quiet passage moves them and leaves the
    // highs low, a loud one lifts the whole row.
    let drive = mix(pow(loud, 0.6), loud * loud, x);
    let tilt = mix(1.0, 0.6, x);
    return clamp(drive * tilt * (0.45 + 0.55 * wander), 0.03, 1.0);
}
// Where wave line `line` (0..2) stands at `x` (0..1 across the row), as a
// share of half the strip, -1..1.
fn swing(line: f32, x: f32, n: f32) -> f32 {
    let t = max(frame.clip_time, 0.0);
    let band = floor(line * (n - 1.0) / 3.0);
    let cycles = 1.5 + line * 1.25;
    let speed = 0.45 + line * 0.35;
    let pinch = sin(3.14159265 * clamp(x, 0.0, 1.0));
    return level(band, n) * pinch * pinch * sin(TAU * (cycles * x - speed * t) + line * 2.1);
}

// 1 between `lo` and `hi`, 0 outside, softened over `soft` either side.
fn between(v: f32, lo: f32, hi: f32, soft: f32) -> f32 {
    return smoothstep(lo - soft, lo + soft, v) * (1.0 - smoothstep(hi - soft, hi + soft, v));
}

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let n = clamp(round(params.bars), 16.0, 96.0);
    let h = clamp(params.height, 10.0, 100.0) / 100.0;
    let px = texel();
    // How wide, and how far moved from where the style puts it: across to
    // the right and up, as shares of the frame.
    let width = clamp(params.width, 10.0, 100.0) / 100.0;
    let shift = vec2<f32>(clamp(params.across, -50.0, 50.0), -clamp(params.up, -50.0, 50.0)) / 100.0;

    var mask = 0.0;
    var ratio = 0.0;
    let style = round(params.style);
    if (style == 1.0) {
        // A ring round the middle, moved by `shift`, the lows at the top
        // and mirrored down both sides, so the two halves meet in the highs
        // at the bottom. Its size follows `width`: 80 % is the ring as
        // drawn by default.
        let aspect = frame.size.x / frame.size.y;
        let size = width / 0.8;
        let p = (uv - vec2<f32>(0.5) - shift) * vec2<f32>(aspect, 1.0) / size;
        let r = length(p);
        let slices = floor(n * 0.5);
        let around = fract(atan2(p.x, -p.y) / TAU + 1.0);
        let m = 1.0 - abs(around * 2.0 - 1.0);
        let band = min(floor(m * slices), slices - 1.0);
        let cell = fract(m * slices);
        let inner = 0.14;
        let reach = inner + level(band, slices) * 0.26 * h;
        // One pixel along the arc, as a fraction of a cell.
        let arc = max(r * size * frame.size.y * 3.14159265 / slices, 1.0);
        let rpx = 0.5 / (frame.size.y * size);
        mask = between(cell, 0.2, 0.8, 0.5 / arc) * between(r, inner, reach, rpx);
        ratio = band / max(slices - 1.0, 1.0);
    } else {
        // Every other style is a row `width` of the frame wide, centred
        // across it, in a strip `span` tall whose foot is a line 12 % up;
        // then moved by `shift`.
        let left = 0.5 - width * 0.5 + shift.x;
        let ground = 0.88 + shift.y;
        let span = 0.45 * h;
        let middle = ground - span * 0.5;
        let x = (uv.x - left) / width;
        if (x >= 0.0 && x < 1.0) {
            let band = min(floor(x * n), n - 1.0);
            let cell = fract(x * n);
            // Each bar fills the middle 64 % of its cell.
            let soft = 0.5 * px.x * n / width;
            if (style == 2.0) {
                // Double: each bar grows up and down from the strip's
                // middle line, mirrored.
                let reach = level(band, n) * span * 0.5;
                mask = between(cell, 0.18, 0.82, soft)
                    * between(uv.y, middle - reach, middle + reach, 0.5 * px.y);
                ratio = band / (n - 1.0);
            } else if (style == 3.0) {
                // Blocks: a meter's lit segments, stacked up from the foot,
                // coloured from the low colour at the bottom to the high at
                // the top.
                let segments = 14.0;
                let segment = span / segments;
                let d = (ground - uv.y) / segment;
                let lit = ceil(level(band, n) * segments);
                let dsoft = 0.5 * px.y / segment;
                mask = between(cell, 0.12, 0.88, soft)
                    * between(d, 0.0, lit, dsoft)
                    * between(fract(d), 0.16, 0.94, dsoft);
                ratio = clamp(floor(d) / (segments - 1.0), 0.0, 1.0);
            } else if (style == 4.0) {
                // Wave: three lines swinging about the middle line, each a
                // travelling sine whose swing is a band's height - the lows
                // the widest and slowest, the highs the tightest - pinched
                // to nothing at the ends, with a soft glow round each.
                let thick = max(1.0, frame.size.y / 600.0);
                var best = 0.0;
                for (var i = 0; i < 3; i = i + 1) {
                    let line = f32(i);
                    let y = middle + swing(line, x, n) * span * 0.5;
                    // The slope in pixels, so the line keeps its thickness
                    // where it climbs.
                    let nudge = 1.0 / max(frame.size.x * width, 1.0);
                    let rise = (swing(line, x + nudge, n) - swing(line, x, n)) * span * 0.5;
                    let slope = rise * frame.size.y / max(nudge * width * frame.size.x, 1e-6);
                    let d = abs(uv.y - y) * frame.size.y / sqrt(1.0 + slope * slope);
                    let core = 1.0 - smoothstep(thick, thick + 1.0, d);
                    let glow = 0.3 * (1.0 - smoothstep(thick, thick * 5.0 + 2.0, d));
                    let m = max(core, glow);
                    if (m > best) {
                        best = m;
                        ratio = line * 0.5;
                    }
                }
                mask = best;            } else {
                // Bars, standing on the foot.
                let top = ground - level(band, n) * span;
                mask = between(cell, 0.18, 0.82, soft) * between(uv.y, top, ground, 0.5 * px.y);
                ratio = band / (n - 1.0);
            }
        }
    }
    let low = clamp(params.low.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    let high = clamp(params.high.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    let colour = mix(low, high, ratio);
    // The bars laid over the picture, straight alpha: they show over a
    // transparent layer as well as an opaque one.
    let a = mask * clamp(params.opacity, 0.0, 100.0) / 100.0;
    let out_a = a + c.a * (1.0 - a);
    if (out_a < 1e-6) {
        return c;
    }
    let rgb = (colour * a + c.rgb * c.a * (1.0 - a)) / out_a;
    return vec4<f32>(rgb, out_a);
}
