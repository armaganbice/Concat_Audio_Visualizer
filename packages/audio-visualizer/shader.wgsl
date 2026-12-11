struct EffectUniforms {
    time: f32,
    audio_rms: f32,
    bar_count: f32,
    sensitivity: f32,
    style_mode: f32,
    _pad0: f32,
    resolution: vec2<f32>,
};

@group(0) @binding(0) var input_tex: texture_2d<f32>;
@group(0) @binding(1) var input_sampler: sampler;
@group(0) @binding(2) var<uniform> u: EffectUniforms;

fn band_energy(band_idx: f32, total_bands: f32) -> f32 {
    let norm = band_idx / max(total_bands, 1.0);
    let wave_a = abs(sin(u.time * (5.0 + norm * 14.0) + band_idx * 0.7));
    let wave_b = abs(cos(u.time * (3.2 + norm * 9.0) - band_idx * 0.4));
    let raw = mix(wave_a, wave_b, 0.45) * (0.35 + u.audio_rms * u.sensitivity * 1.8);
    return clamp(raw, 0.04, 0.92);
}

@fragment
fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let base_color = textureSample(input_tex, input_sampler, uv);
    let aspect = u.resolution.x / max(u.resolution.y, 1.0);
    let bars = floor(u.bar_count);

    var mask = 0.0;
    var ratio = 0.0;

    if (u.style_mode < 0.5) {
        if (uv.x > 0.15 && uv.x < 0.85 && uv.y > 0.45 && uv.y < 0.90) {
            let local_x = (uv.x - 0.15) / 0.70;
            let bar_id = floor(local_x * bars);
            let cell_x = fract(local_x * bars);
            ratio = bar_id / bars;

            if (cell_x > 0.18 && cell_x < 0.82) {
                let h = band_energy(bar_id, bars) * 0.40;
                let dist_from_bottom = 0.90 - uv.y;
                if (dist_from_bottom >= 0.0 && dist_from_bottom <= h) {
                    mask = 0.92;
                }
            }
        }
    } else {
        let centered = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);
        let dist = length(centered);
        let angle = atan2(centered.y, centered.x) + 3.14159265;
        let norm_angle = angle / 6.2831853;
        let bar_id = floor(norm_angle * bars);
        let cell_a = fract(norm_angle * bars);
        ratio = bar_id / bars;

        let inner_r = 0.14;
        let bar_len = band_energy(bar_id, bars) * 0.24;
        if (cell_a > 0.2 && cell_a < 0.8 && dist >= inner_r && dist <= inner_r + bar_len) {
            mask = 0.92;
        }
    }

    let gold = vec3<f32>(0.96, 0.72, 0.26);
    let turquoise = vec3<f32>(0.18, 0.83, 0.75);
    let viz_color = mix(gold, turquoise, ratio);

    let out_rgb = mix(base_color.rgb, viz_color, mask);
    return vec4<f32>(out_rgb, base_color.a);
}
