// Blood marks. The four channels of the atlas are the tone of wet blood, its
// gloss, the tone of dried blood and the coverage. `tint` holds the ink as sRGB
// with straight alpha, not the linear premultiplied color of a plain image.
constant uint BLOOD_MASK = 1u;    // The ink at the coverage of the texel.
constant uint BLOOD_TURNED = 8u;  // `clip.xy` is the cosine and sine of a turn.
constant uint BLOOD_WET = 64u;
constant uint BLOOD_DRY = 128u;
constant uint BLOOD_ANY = 193u;

// These numbers are the ones in crates/ui/src/blood/config.rs.
constant float2 DRY_LIGHTNESS = float2(0.42f, 1.30f);
constant float2 THICK_LIGHTNESS = float2(0.24f, 0.72f);
constant float2 THIN_LIGHTNESS = float2(1.14f, 0.03f);
constant float HUE_THICK = 354.0f / 360.0f;
constant float HUE_THIN = 5.0f / 360.0f;
constant float3 GLOSS_HSL = float3(8.0f / 360.0f, 1.0f, 0.92f);
constant float GLOSS_COVER = 0.92f;

static inline float3 blood_rgb(float3 hsl) {
    float3 k = fract(float3(hsl.x, hsl.x - 1.0f / 3.0f, hsl.x + 1.0f / 3.0f));
    float3 ramp = clamp(abs(k * 6.0f - 3.0f) - 1.0f, 0.0f, 1.0f);
    float chroma = (1.0f - abs(2.0f * hsl.z - 1.0f)) * hsl.y;
    return hsl.z + chroma * (ramp - 0.5f);
}

static inline float3 blood_hsl(float3 c) {
    float high = max(c.r, max(c.g, c.b));
    float low = min(c.r, min(c.g, c.b));
    float span = high - low;
    float light = (high + low) * 0.5f;
    if (span < 1e-5f) return float3(0.0f, 0.0f, light);
    float sat = span / max(1.0f - abs(2.0f * light - 1.0f), 1e-5f);
    float hue = high == c.r ? (c.g - c.b) / span
              : high == c.g ? 2.0f + (c.b - c.r) / span
                            : 4.0f + (c.r - c.g) / span;
    return float3(fract(hue / 6.0f), sat, light);
}

static inline float3 blood_linear(float3 c) {
    return select(pow((c + 0.055f) / 1.055f, 2.4f), c / 12.92f, c <= 0.04045f);
}

static inline float3 blood_srgb(float3 c) {
    return select(1.055f * pow(c, 1.0f / 2.4f) - 0.055f, c * 12.92f, c <= 0.0031308f);
}

// One image instance is its rect as two triangles, its texture coordinates spread across it.
vertex ImageVOut image_vs(
    uint vid [[vertex_id]],
    uint iid [[instance_id]],
    device const ImageInst *images [[buffer(0)]],
    constant FrameUniforms &u      [[buffer(1)]]
) {
    device const ImageInst &m = images[iid];
    float2 offs[6] = {
        float2(0.0f, 0.0f), float2(1.0f, 0.0f), float2(0.0f, 1.0f),
        float2(1.0f, 0.0f), float2(1.0f, 1.0f), float2(0.0f, 1.0f)
    };
    float2 o = offs[vid];
    float2 pt = m.rect.xy + o * m.rect.zw;
    if ((m.flags & BLOOD_TURNED) != 0u) {
        float2 middle = m.rect.xy + m.rect.zw * 0.5f;
        float2 arm = pt - middle;
        pt = middle + float2(arm.x * m.clip.x - arm.y * m.clip.y, arm.x * m.clip.y + arm.y * m.clip.x);
    }
    ImageVOut out;
    out.pos = float4(to_ndc_pt(pt, u.viewport_pt), 0.0f, 1.0f);
    out.pt = pt;
    out.uv = mix(m.uv.xy, m.uv.zw, o);
    out.iid = iid;
    out.base = float3(m.tint.rgb);
    out.dark = out.base;
    out.light = out.base;
    if ((m.flags & (BLOOD_WET | BLOOD_DRY)) != 0u) {
        float3 hsl = blood_hsl(out.base);
        if ((m.flags & BLOOD_DRY) != 0u) {
            out.dark = blood_rgb(float3(hsl.xy, saturate(hsl.z * DRY_LIGHTNESS.x)));
            out.light = blood_rgb(float3(hsl.xy, saturate(hsl.z * DRY_LIGHTNESS.y)));
        } else {
            float pale = saturate((hsl.z - 0.5f) * 2.0f);
            float thin = min(hsl.z * THIN_LIGHTNESS.x + THIN_LIGHTNESS.y, hsl.z + (1.0f - hsl.z) * 0.5f);
            out.dark = blood_rgb(float3(HUE_THICK, hsl.y, hsl.z * mix(THICK_LIGHTNESS.x, THICK_LIGHTNESS.y, pale)));
            out.light = blood_rgb(float3(HUE_THIN, hsl.y, saturate(thin)));
        }
    }
    return out;
}

// The texture holds sRGB texels the sampler reads back linear, straight alpha unless bit 0 of
// `texels` says an external texture's are premultiplied already: premultiply, then tint.
fragment float4 image_fs(
    ImageVOut in                   [[stage_in]],
    device const ImageInst *images [[buffer(0)]],
    constant uint &texels          [[buffer(1)]],
    device const ClipRect *clips   [[buffer(2)]],
    constant FrameUniforms &u      [[buffer(3)]],
    constant float2 &target_px     [[buffer(4)]],
    texture2d<float> tex           [[texture(0)]]
) {
    device const ImageInst &m = images[in.iid];
    float clip_cov = 1.0f;
    float2 pt = frag_pt(in.pos, u.viewport_pt, target_px, u.scale);
    if ((m.flags & 32u) != 0u) {
        uint cslot = m.flags >> 16u;
        if (cslot >= 16384u) discard_fragment();
        clip_cov = clip_coverage(clips[cslot], pt, 0.5f / max(u.scale, 1.0f));
        if (clip_cov <= 0.0005f) discard_fragment();
    } else if (clip_reject(m.clip, pt)) {
        discard_fragment();
    }
    constexpr sampler s(mag_filter::linear, min_filter::linear, address::clamp_to_edge);
    float4 c = tex.sample(s, in.uv);
    if ((m.flags & BLOOD_ANY) != 0u) {
        float alpha = c.a * float(m.tint.a) * clip_cov;
        if (alpha <= 0.0005f) discard_fragment();
        float3 ink = in.base;
        if ((m.flags & BLOOD_MASK) == 0u) {
            float3 channels = blood_srgb(c.rgb);
            bool wet = (m.flags & BLOOD_WET) != 0u;
            float tone = wet ? channels.r : channels.b;
            ink = tone < 0.5f ? mix(in.dark, in.base, tone * 2.0f) : mix(in.base, in.light, tone * 2.0f - 1.0f);
            if (wet) ink = mix(ink, blood_rgb(GLOSS_HSL), channels.g * GLOSS_COVER);
        }
        return float4(blood_linear(ink) * alpha, alpha);
    }
    float4 pm = (texels & 1u) != 0u ? c : float4(c.rgb * c.a, c.a);
    float4 out_col = pm * float4(m.tint) * clip_cov;
    if (out_col.a <= 0.0005f) discard_fragment();
    return out_col;
}

