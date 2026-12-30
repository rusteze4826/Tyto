// All that shines while music plays: one light, in twenty-two shapes, twenty-one drawings for one artist, thirty-seven of machines, shining things and what is made of itself, and nine rooms. Every shape only says how bright it is somewhere and which
// of the five colours it wants; colour, heat and glow are the same for all, so they belong together and pass into one another.
// It is drawn small and stretched, since light has no edges, and it keeps to the rim of the screen unless `full` lets it in.
cbuffer Now : register(b0)
{
    float4 view;    // width, height, width / height, full
    float4 time;    // runs with the music, runs evenly, place in the beat, how sure that is
    float4 feel;    // energy, brightness, flow, lift
    float4 hit;     // the last beat dying away, the last drop dying away, strength, how many hits
    float4 low;     // the lower four bands
    float4 high;    // the fifth, how much is still hidden, as it comes out of the upper right corner; and in the bar there: how much smaller it is, how wide the bar
    float4 bar[6];
    float4 ring[4]; // where, how long ago, how strong
    float4 tone[5]; // and in their fourth parts: how far what comes is there, in which way, whether this one stays, goes or comes, and a number
    float4 own;     // how far this one jumps with the beat, the last drop dying away slowly, the beat without its sudden start, how loud it is
};
#define COME tone[0].w
#define WAY tone[1].w
#define ROLE tone[2].w
#define SEED tone[3].w
#define WILD tone[4].w
static const float TAU = 6.2831853;

float4 vs(uint i : SV_VertexID) : SV_Position { return float4(i == 1 ? 3 : -1, i == 2 ? -3 : 1, 0, 1); }

float hash(float2 p) { float3 q = frac(p.xyx * .1031); q += dot(q, q.yzx + 33.33); return frac((q.x + q.y) * q.z); }
float4 hash4(float2 p) { float4 q = frac(p.xyxy * float4(.1031, .1030, .0973, .1099)); q += dot(q, q.wzxy + 33.33); return frac((q.xxyz + q.yzzw) * q.zywx); }
float noise(float2 p)
{
    float2 i = floor(p), f = frac(p); f = f * f * (3 - 2 * f);
    return lerp(lerp(hash(i), hash(i + float2(1, 0)), f.x), lerp(hash(i + float2(0, 1)), hash(i + 1), f.x), f.y);
}
// The same along the rim, which closes after `n` steps.
float round_(float x, float n, float seed)
{
    float i = floor(x), f = frac(x); f = f * f * (3 - 2 * f);
    return lerp(hash(float2(i, seed)), hash(float2(i + 1 < n ? i + 1 : 0, seed)), f);
}
float band(uint i) { return i == 4 ? high.x : low[min(i, 3u)]; }
float level(uint i) { i = min(i, 23u); return bar[i / 4][i % 4]; }
float3 pal(float x)
{
    x = frac(x) * 5; uint i = min((uint)x, 4u); float k = smoothstep(0, 1, frac(x));
    return lerp(tone[i].rgb, tone[(i + 1) % 5].rgb, k);
}
float sq(float x) { return x * x; }
float2 turn(float2 p, float a) { float s, c; sincos(a, s, c); return float2(c * p.x - s * p.y, s * p.x + c * p.y); }

struct At { float2 p; float d, a, mask, full, t; float2 n; };

// ---- calm ----
float2 silk(At q)
{
    float t = q.t * .22; float2 p = q.p * float2(.8, 1.1);
    p += .45 * sin(p.yx * float2(1.3, 1.7) + t * float2(1, .8) + float2(0, 1.7));
    p += .28 * sin(p.yx * 2.6 - t * 1.3 + 2.1);
    p += .13 * sin(p.yx * 5.1 + t * 1.7);
    float f = p.x * 1.9 + p.y * 1.3;
    float i = 1.15 * pow(1 - abs(sin(f * 2.1 + t)), 3.2) + .42 * sq(.5 + .5 * sin(f * 1.15 - t * .7));
    // Close by it has threads, and a second cloth hangs behind it.
    [branch] if (q.full > .01) { float g = q.p.x * 1.1 - q.p.y * 1.7 + .5 * sin(q.p.y * 1.4 + t * .9) + .22 * sin(q.p.x * 3.3 - t); i += q.full * (.42 * pow(1 - abs(sin(g * 1.8 - t * .8)), 5) * (.5 + band(2)) + .16 * pow(1 - abs(sin(f * 8.4 + t * 2)), 4) * (.4 + band(3)) + .30 * hit.x * pow(1 - abs(sin(f * 2.1 + t)), 9)); }
    return float2(i * q.mask * (.75 + .6 * low.x), f * .13);
}
float2 aurora(At q)
{
    float y = (q.p.y + 1) * .5, x = q.p.x, i = 0, h = 0;
    [branch] if (y > lerp(.86, 2, q.full)) return 0;
    [unroll] for (int k = 0; k < 3; k++)
    {
        float base = .03 + .085 * k + .13 * noise(float2(x * 1.1 + k * 7.3, q.t * .10));
        float ray = noise(float2(x * (6 + 3 * k) + q.t * .35 * (k - 1), q.t * .22 + k * 5));
        float v = y - base, long = lerp(12, 4.4, q.full) / (.75 + .9 * band(k));
        float s = (v < 0 ? exp(v * 26) : exp(-v * long)) * (.22 + 1.05 * pow(abs(ray), 1.6));
        i += s * .62; h += s * (.2 * k + y * .55);
    }
    return float2(i, h / max(i / .62, .001));
}
float2 motes(At q)
{
    float i = 0, h = 0;
    [unroll] for (int k = 0; k < 3; k++)
    {
        float2 g = q.p * (2.1 + 1.3 * k) + float2(q.t * .05 * (k - 1) + k * 3.7, q.t * (.07 + .05 * k));
        g.x += hash(float2(floor(g.y), k)) * 7;
        float4 r = hash4(floor(g) + k * 17.0);
        float size = lerp(.10, .34, r.z * r.z) * (1 + .16 * hit.x * feel.x);
        float d = length(frac(g) - .5 - (r.xy - .5) * float2(.3, .5));
        float s = smoothstep(size, size * .78, d) * (.34 + .66 * smoothstep(size * .3, size, d)) + .30 * exp(-sq(d / size) * 1.1);
        s *= (.35 + .65 * sq(.5 + .5 * sin(time.y * (.35 + .5 * r.w) + r.x * 40))) * (.55 + .8 * band(k * 2)) * step(.28, r.y);
        i += s; h += s * (r.w * .8 + k * .2);
    }
    return float2(i * .95 * q.mask, h / max(i, .001));
}
float2 petals(At q)
{
    float i = 0, h = 0;
    [unroll] for (int k = 0; k < 3; k++)
    {
        float2 g = q.p * (3.1 + 1.1 * k); g += float2(-q.t * (.20 + .06 * k), -q.t * (.13 + .05 * k)) + k * 5.1;
        g.x += hash(float2(floor(g.y), k + 9)) * 7;
        float4 r = hash4(floor(g) + k * 31.0);
        float2 f = turn(frac(g) - .5 - (r.xy - .5) * float2(.35, .55), r.z * TAU + q.t * (.25 + .4 * r.w));
        float size = lerp(.17, .31, r.w); f /= size;
        f.x /= .35 + .65 * abs(sin(q.t * (.3 + .35 * r.x) + r.y * 9));
        // Pointed at one end and round at the other.
        float wide = .62 * sqrt(saturate(1 - f.y * f.y)) * (.45 + .55 * saturate((f.y + 1) * .62));
        float s = smoothstep(0, .16, wide - abs(f.x)) * (.45 + .55 * saturate(.5 + .5 * f.y)) * (1 - .3 * exp(-abs(f.x) * 14)) * step(.34, r.x);
        s = s * (.7 + .5 * band(k + 1)) + .10 * exp(-dot(f, f) * .9);
        i += s; h += s * (r.y * .45 + .1 * k);
    }
    return float2(i * .95 * q.mask, h / max(i, .001));
}
float2 rain(At q)
{
    float i = 0, h = 0; float here = lerp(q.mask, 1, .22 + .4 * q.full);
    [unroll] for (int k = 0; k < 2; k++)
    {
        float x = q.p.x * (15 + 9 * k) + q.p.y * 1.3; float4 r = hash4(float2(floor(x), k * 7 + 3));
        float on = frac(q.p.y * (.34 + .1 * k) - q.t * (.42 + .30 * r.x) + r.y * 5);
        float s = pow(on, 9) * smoothstep(.26, .04, abs(frac(x) - .5)) * step(.42, r.z) * (.6 + .6 * band(3 + (k & 1)));
        i += s; h += s * r.w * .6;
    }
    i *= here; h *= here;
    // Where it lands.
    float2 g = float2(q.p.x * 3.4, (q.p.y - .70) * 11); float4 r = hash4(floor(g) + 5);
    float age = frac(time.y * (.45 + .2 * r.w) + r.x), d = length((frac(g) - .5 - (r.yz - .5) * .3) * float2(1, .9));
    float s = exp(-sq((d - age * .42) * 20)) * sq(1 - age) * step(.70, q.p.y) * (.7 + .7 * low.x);
    return float2(i * 1.5 + s * .9, (h + s * .5) / max(i + s, .001));
}
float2 tide(At q)
{
    float b = (1 - q.p.y) * .5, x = q.p.x, i = 0, h = 0, up = 1 + .9 * q.full;
    [unroll] for (int k = 0; k < 5; k++)
    {
        float top = (.045 + .040 * k + .045 * band(k)) * up + .022 * sin(x * (1.3 + .3 * k) + q.t * (.42 + .1 * k) * (k % 2 ? 1 : -1) + k * 1.9) + .011 * sin(x * 3.7 - q.t * .6 + k);
        float v = top - b;
        float s = .85 * exp(-abs(v) * 85) + (v > 0 ? .30 * exp(-v * 13) : .22 * exp(v * 26));
        i += s; h += s * k * .14;
    }
    // Light plays on the ground, and the crests glitter.
    [branch] if (q.full > .01) { float2 p = q.p * 3.4; p += .5 * sin(p.yx * 1.4 + q.t * float2(.5, .4)); float c = pow(1 - abs(sin(p.x + sin(p.y * 1.3 + q.t * .6))), 5) + pow(1 - abs(sin(p.y * 1.7 - p.x * .6 + q.t * .5)), 5), s = q.full * smoothstep(.62, .0, b) * (.30 * c * (.4 + low.y) + .16); i += s; h += s * .55; }
    return float2(i * .8, h / max(i, .001));
}
// ---- in between ----
float2 smoke(At q)
{
    float2 p = q.p * 1.25, w = float2(noise(p + q.t * .11), noise(p + 7.7 - q.t * .09));
    p += 1.5 * w; float f = 0, a = .55;
    [unroll] for (int k = 0; k < 4; k++) { f += a * noise(p + q.t * .06 * k); p = turn(p, .6) * 2.03; a *= .5; }
    return float2(1.9 * pow(saturate(f), 2.7) * q.mask * (.75 + .75 * low.x), w.x * .8);
}
float2 ribbons(At q)
{
    float th = q.a * TAU, i = 0, h = 0;
    // On the whole screen they are banners that blow across it.
    [branch] if (q.full > .5)
    {
        float x = q.p.x; [unroll] for (int j = 0; j < 7; j++)
        {
            float b = band(j % 5), go_ = q.t * (.50 + .11 * j) * (j & 1 ? 1 : -1), y = (j - 3) * .17 + (.11 + .20 * b) * sin(x * (1.25 + .22 * j) + go_ + j * 1.3) + (.05 + .10 * b) * sin(x * (3.1 + .4 * j) - go_ * 1.7 + j * 2) + .05 * hit.x * sin(x * 9 + j), w = (.055 + .10 * b) * (1.15 + .85 * sin(x * 1.7 - go_ * .8 + j)), d = q.p.y - y;
            float u = saturate(d / w), s = step(0, d) * step(d, w) * (.20 + .55 * sq(1 - u) + .35 * pow(u, 7)) + 1.1 * pow(.0065 / (abs(d) + .0065), 1.3) + .30 * exp(-abs(d) * 16) * (.4 + b); s *= .60 + .75 * b; i += s; h += s * (j * .125 + .10 * u);
        }
        return float2(i, h / max(i, .001));
    }
    [unroll] for (int k = 0; k < 6; k++)
    {
        float b = band(k % 5), amp = (.012 + .075 * b) * (1 + .7 * q.full);
        float at = (.035 + .036 * k) * (1 + 1.1 * q.full) + amp * (sin(th * (3 + k) + q.t * (.55 + .13 * k) * (k % 2 ? 1 : -1) + k) + .5 * sin(th * (8 + 2 * k) - q.t * .9 + k * 2));
        float s = pow(.0062 / (abs(q.d - at) + .0062), 1.45) * (.5 + .8 * b);
        i += s; h += s * k * .13;
    }
    return float2(i * 1.15, h / max(i, .001));
}
float2 ripples(At q)
{
    float w = 0;
    [unroll] for (int k = 0; k < 4; k++)
    {
        float r = length(q.p - ring[k].xy) - ring[k].z * 1.05;
        w += ring[k].w * (exp(-sq(r * 6.5)) + .5 * exp(-sq(r * 26))) * saturate(1 - ring[k].z * .62);
    }
    w += .22 * q.mask * (.4 + low.x);
    w *= lerp(q.mask, 1, .16 + .5 * q.full);
    // Dots that swell as the wave passes, as on a loudspeaker's cloth.
    float dots = smoothstep(.10, -.02, length(frac(q.p * 17) - .5) + .03 - .5 * saturate(w * 1.1));
    return float2(w * .42 + dots * w * 1.15, q.a + w * .2);
}
float2 pillars(At q)
{
    // On the whole screen they stand on a floor of glass, and what is loud throws light upwards.
    [branch] if (q.full > .5)
    {
        float2 p = q.p; float floor_ = .46, back = 1; if (p.y > floor_) { back = .42 * exp(-(p.y - floor_) * 2.4); p.y = 2 * floor_ - p.y; p.x += .014 * sin(q.p.y * 60 + q.t * 3) * (q.p.y - floor_) * 4; }
        float u = saturate(1 - abs(p.x) / (view.z * .94)) * 24, l = level((uint)u), high_ = .035 + 1.18 * l * (1 + .10 * hit.x), y = floor_ - p.y, side_ = abs(frac(u) - .5), here = step(abs(p.x), view.z * .94), bar_ = smoothstep(.40, .33, side_), v = y / max(high_, .01), cut = smoothstep(.10, .17, frac(y * 26)); float g = here * bar_ * step(y, high_) * (.34 + .85 * sq(saturate(v))) * lerp(1, cut, .75) * (.75 + .5 * smoothstep(.33, .0, side_));
        g += here * (1.5 * exp(-abs(y - high_ - .02) * 75) * bar_ + .34 * exp(-max(y - high_, 0) * 3.6) * l * smoothstep(.75, .1, side_) + .22 * l * exp(-max(side_ - .4, 0) * 12)); return float2(g * back * 1.1 + .35 * exp(-abs(q.p.y - floor_) * 60), u * .026 + v * .20);
    }
    float x = (1 - abs(q.p.x) / view.z) * 24; int k = (int)x; float up = 1 - q.p.y;
    float tall = .02 + level(k) * lerp(.40, .85, q.full), side = abs(frac(x) - .5);
    float on = smoothstep(.37, .29, side), in_ = smoothstep(.012, -.006, up - tall);
    float s = on * (in_ * (.16 + .75 * sq(saturate(up / tall))) + .9 * exp(-abs(up - tall) * 55)) + .24 * exp(-max(up - tall, 0) * 9) * level(k);
    // And faintly the same above.
    float down = 1 + q.p.y, small = .01 + level(k) * lerp(.12, .3, q.full);
    s += .45 * on * smoothstep(.012, -.006, down - small) * (.25 + .7 * saturate(down / small));
    return float2(s * 1.1, x * .024 + up * .18);
}
float2 prism(At q)
{
    float2 p = q.p * float2(lerp(1.25 / view.z, 1, q.full), 1); float r = length(p), th = atan2(p.y, p.x) + q.t * .045;
    th = (abs(frac(th / TAU * 8) - .5)) * TAU / 8;
    float s_, c_; sincos(th, s_, c_); p = r * float2(c_, s_);
    float m = 9, k_ = 1; float2 step_ = float2(.36, .21) * (1 + .10 * low.x + .05 * hit.x);
    [unroll] for (int k = 0; k < 5; k++)
    {
        p = turn(abs(p) - step_, .55 + .10 * sin(q.t * .10 + k)) * 1.27; k_ *= 1.27;
        m = min(m, abs(length(p) - .42) / k_);
    }
    float i = pow(.0058 / (m + .0058), 1.35) * 1.35 + .10 * exp(-m * 18);
    return float2(i * q.mask * (.65 + .8 * low.y), r * .35 + k_ * .01);
}
// ---- fierce ----
float2 beams(At q)
{
    float i = 0, h = 0;
    [unroll] for (int k = 0; k < 4; k++)
    {
        float side = k % 2 ? 1 : -1, far = k < 2 ? .98 : .42;
        float2 v = q.p - float2(side * view.z * far, 1.12);
        float to = -side * (k < 2 ? .52 : .16) + .34 * sin(q.t * (.33 + .07 * k) + k * 2.1);
        float a = (atan2(v.x, -v.y) - to) / (.050 + .045 * band(k)), l = length(v);
        float s = (exp(-a * a) + .55 * exp(-a * a * 14)) * exp(-l * .72) * (.55 + .7 * noise(q.p * 3.2 + float2(q.t * .3, -q.t * .5)));
        s *= .45 + .75 * hit.x + .45 * band(k); i += s; h += s * k * .2;
    }
    // And on the whole screen a second row from above, which meets them, with their spots on the floor.
    [branch] if (q.full > .01) [unroll] for (int j = 0; j < 6; j++)
    {
        float x0 = (j - 2.5) * .62, to = .42 * sin(q.t * (.41 + .06 * j) + j * 1.7) * (1 + .4 * hit.x); float2 v = q.p - float2(x0, -1.10); float l = length(v), a = (atan2(v.x, v.y) - to) / (.030 + .040 * band((uint)j % 5)), s = (exp(-a * a) + .7 * exp(-a * a * 18)) * exp(-l * .50) * (.45 + .8 * noise(q.p * 3.4 + float2(-q.t * .4, q.t * .3 + j)));
        float2 spot = float2(q.p.x - x0 - tan(to) * 1.95, (q.p.y - .86) * 4.2); s += .75 * exp(-dot(spot, spot) * 9); s *= (.30 + .70 * hit.x + .60 * band((uint)j % 5)) * q.full; i += s; h += s * (j * .16 + .3);
    }
    return float2(i * lerp(lerp(q.mask, 1, .30), 1, q.full) * 1.45, h / max(i, .001));
}
float2 embers(At q)
{
    float i = 0, h = 0;
    [unroll] for (int k = 0; k < 3; k++)
    {
        float x = q.a * (70 + 34 * k); float4 r = hash4(float2(floor(x), k * 13 + 1));
        float on = frac(q.t * (.16 + .20 * r.x) + r.y), l = q.d - on * lerp(.62, 1.1, q.full);
        float s = (l < 0 ? exp(l * 13) : exp(-l * 110)) * smoothstep(.30, .02, abs(frac(x) - .5 - (r.w - .5) * .3)) * pow(1 - on, 1.3) * step(.40, r.z);
        i += s; h += s * r.w * .7;
    }
    return float2(i * (1.0 + .9 * hit.x), h / max(i, .001));
}
float2 volt(At q)
{
    // A new path eight times a second, but one passes into the next: it crackles and does not flash.
    float clock = time.y * 8, k_ = smoothstep(.35, 1, frac(clock)), i = 0;
    // On the whole screen it strikes right through the middle, from cloud to cloud.
    [branch] if (q.full > .5)
    {
        float h = 0; [unroll] for (int b = 0; b < 5; b++)
        {
            bool flat_ = b > 2; float2 p = flat_ ? q.p.yx : q.p; float s0 = ((floor(clock * .5 + b * .37)) % 997) * 3.17 + b * 11, s1 = s0 + 3.17, f = smoothstep(.45, 1, frac(clock * .5 + b * .37)), y = p.y, far = flat_ ? view.z : 1; float2 w = 0;
            w.x = (noise(float2(y * 2.1, s0)) - .5) * .85 + (noise(float2(y * 6.3, s0 + 5)) - .5) * .34 + (noise(float2(y * 19, s0 + 9)) - .5) * .12; w.y = (noise(float2(y * 2.1, s1)) - .5) * .85 + (noise(float2(y * 6.3, s1 + 5)) - .5) * .34 + (noise(float2(y * 19, s1 + 9)) - .5) * .12;
            float x0 = flat_ ? (b - 3.5) * 1.1 : (b - 1) * 1.05 + .2 * sin(q.t * .3 + b), d = abs(p.x - x0 - lerp(w.x, w.y, f) * (.7 + .7 * hit.x)), on = (.30 + 1.0 * band(b) + .9 * hit.x * step(.4, hash(float2(floor(hit.w), b)))) * (.55 + .45 * abs(y) / far), t_ = .0052 * (.6 + on);
            float s = (1.25 * pow(t_ / (d + t_), 1.35) + .22 * exp(-d * 9)) * on; i += s; h += s * (.13 * b + .2 * d);
        }
        return float2(i, h / max(i, .001));
    }
    [unroll] for (int k = 0; k < 3; k++)
    {
        float now[2];
        [unroll] for (int s = 0; s < 2; s++)
        {
            float seed = ((floor(clock) + s) % 997) * 3.17 + k * 11;
            now[s] = (round_(q.a * 30, 30, seed) - .5) * .20 + (round_(q.a * 88, 88, seed) - .5) * .10 + (round_(q.a * 240, 240, seed) - .5) * .045;
        }
        float at = (.055 + .06 * k) * (1 + .8 * q.full) + lerp(now[0], now[1], k_) * (.45 + .75 * hit.x + .3 * low.x);
        float some = smoothstep(.28, .62, noise(q.n * (2.2 + .6 * k) + float2(q.t * .5, k * 9)));
        i += pow(.0060 / (abs(q.d - at) + .0060), 1.3) * some * (1 - .22 * k);
    }
    return float2(i * (.85 + .85 * hit.x + .35 * high.x), q.a + .15 * i);
}

// ---- more of all kinds ----
// Paper lanterns rising.
float2 lanterns(At q)
{
    float i = 0, h = 0;
    [loop] for (int k = 0; k < 3; k++)
    {
        float2 g = q.p * (1.9 + 1.0 * k) + float2(.25 * sin(q.t * .2 + k * 2) + k * 3.3, q.t * (.10 + .05 * k)); g.x += hash(float2(floor(g.y), k + 70)) * 7;
        float4 r = hash4(floor(g) + k * 19.0); [branch] if (r.y < .38) continue;
        float2 f = turn(frac(g) - .5 - (r.xw - .5) * float2(.4, .3), .14 * sin(q.t * .6 + r.x * 9)) / (.10 + .10 * r.z);
        float wide = .72 + .22 * f.y * -1, body = max(abs(f.x) - wide, abs(f.y) - 1), s = smoothstep(.10, -.10, body);
        s = s * (.35 + .75 * saturate(.5 + .5 * f.y) + .5 * exp(-dot(f - float2(0, .6), f - float2(0, .6)) * 3)) * (1 - .35 * smoothstep(.09, .03, abs(abs(f.x) - wide * .45))) + .26 * exp(-dot(f, f) * .55);
        s *= .55 + .7 * band(k + 1); i += s; h += s * (r.w * .5 + .1 * k);
    }
    return float2(i * .95 * lerp(q.mask, 1, .8 * q.full), h / max(i, .001));
}
// Comets on their tracks around the screen.
float2 orbit(At q)
{
    float i = 0, h = 0;
    // On the whole screen: worlds around a sun, seen from the side, and each draws its own light behind it.
    [branch] if (q.full > .5)
    {
        float2 p = turn(q.p, -.22 + .05 * sin(q.t * .1)); p.y /= .36; float r = length(p), a = atan2(p.y, p.x) / TAU, sun = length(q.p) / (.17 + .035 * low.x + .03 * hit.x); [unroll] for (int j = 0; j < 7; j++)
        {
            float R = .42 + .24 * j, dir = j & 1 ? 1 : -1, on = band((uint)j % 5), behind = frac(a * dir - q.t * (.085 - .0085 * j) + j * .37), d = abs(r - R) * lerp(.36, 1, saturate(abs(p.x) / max(r, .01))), w = .0035 + .0075 * exp(-behind * 7) * (.7 + on), tail = exp(-behind * (4.2 - 2 * on)); float s = .20 * exp(-d * 150) + tail * (.50 + 1.1 * on) * pow(w / (d + w), 1.35);
            float at_ = (q.t * (.085 - .0085 * j) - j * .37) * dir * TAU; float2 c = R * float2(cos(at_), sin(at_)); float2 v = (p - c) * float2(1, .36); float size = .022 + .010 * (j % 3) + .020 * on, l = length(v) / size; s += 1.5 * smoothstep(1.1, .85, l) + .55 * exp(-l * .55) * (.5 + on); i += s; h += s * (j * .13 + .05);
        }
        float g = 1.5 * smoothstep(1.06, .94, sun) + .9 * exp(-max(sun - 1, 0) * 1.1) * (.6 + .6 * low.x + .5 * hit.x); i += g; h += g * .72; return float2(i, h / max(i, .001));
    }
    [unroll] for (int k = 0; k < 5; k++)
    {
        float at = (.045 + .050 * k) * (1 + 1.7 * q.full) + .010 * sin(q.a * TAU * 2 + q.t * .3 + k), d = abs(q.d - at), go = k % 2 ? 1 : -1;
        float a = frac((q.a * go) - q.t * (.030 + .009 * k) + k * .37), b = frac(a + .5), tail = exp(-a * 9) * smoothstep(0, .012, a) + .7 * exp(-b * 9) * smoothstep(0, .012, b), w = .0035 + .004 * exp(-min(a, b) * 60) * (1 + band(k));
        float s = .16 * exp(-d * 260) + tail * (.35 + .95 * band(k)) * pow(w / (d + w), 1.7);
        i += s; h += s * k * .17;
    }
    return float2(i * 1.35, h / max(i, .001));
}
// A city at night. Its windows are the music.
float2 skyline(At q)
{
    float up = 1 - q.p.y, i = 0, h = 0;
    [unroll] for (int k = 0; k < 2; k++)
    {
        float x = (q.p.x + q.t * .010 * (k + 1)) * (5.2 + 2.6 * k) + k * 9.4; float n = floor(x); float4 r = hash4(float2(n, k + 50));
        float tall = (.14 + .40 * r.x) * lerp(.52, 1.25, q.full) * (k ? 1.35 : .9) * (.82 + .36 * level((uint)(abs(n) * 5 + k) % 24)), side = abs(frac(x) - .5);
        float2 g = float2(frac(x) * (4 + floor(r.y * 3)), up * (34 + 10 * k)), w = abs(frac(g) - .5); float in_ = step(up, tall) * step(side, .46);
        float lit = hash(floor(g) + n * 7 + floor(time.y * .16 + r.z) * 3), on = smoothstep(.62 - .42 * level((uint)(floor(g.y) * 3 + abs(n)) % 24), .72, lit);
        float s = in_ * (on * smoothstep(.34, .24, w.x) * smoothstep(.36, .24, w.y) * (k ? .55 : 1.05) + .05) + .8 * exp(-abs(up - tall) * 130) * step(side, .46) * (k ? .4 : .8);
        s *= k ? 1 - .85 * saturate(i * 3) : 1; i += s; h += s * (r.w * .5 + .1 * k);
    }
    // The moon over it, and lamps that search the sky.
    [branch] if (q.full > .01) { float m = length(q.p - float2(.62, -.42)), R = .20 + .012 * low.x; i += q.full * (1 - saturate(i * 4)) * (.80 * smoothstep(R + .006, R - .006, m) * (.70 + .5 * noise(q.p * 7 + 3)) + .40 * exp(-max(m - R, 0) * 4.5) * (.6 + .5 * low.x)); [unroll] for (int j = 0; j < 3; j++) { float2 v = q.p - float2((j - 1) * 1.15, 1.0); float a = (atan2(v.x, -v.y) - .5 * sin(q.t * (.23 + .05 * j) + j * 2)) / (.030 + .03 * band(j)); float s = exp(-a * a) * exp(-length(v) * .8) * (.30 + .8 * hit.x) * q.full * (1 - saturate(i * 2)); i += s; h += s * (.3 + .2 * j); } }
    return float2(i + .16 * exp(-up * 7), h / max(i, .001));
}
// The road that never ends.
float2 grid(At q)
{
    float y0 = lerp(.58, .10, q.full), v = q.p.y - y0, i = 0; float z = .30 / max(abs(v), .012);
    float gx = q.p.x * z * 1.5, gz = z * 2.2 + q.t * .9, wx = .010 + .012 * z, wz = .012 + .030 * z, ground = step(0, v);
    float a = (.5 - abs(frac(gx) - .5)), b = (.5 - abs(frac(gz) - .5));
    i = ground * (exp(-a / wx * .8) + exp(-b / wz * .9) * (.6 + 1.1 * hit.x)) * saturate(1.5 - z * .11) * (.5 + .5 * low.x);
    i += exp(-abs(v) * 34) * (.6 + .5 * low.x);
    // A low sun in stripes.
    float r = length(float2(q.p.x, (q.p.y - y0) * 1.0)), R = .44 * (1 + .05 * low.x); i += q.full * (1 - ground) * smoothstep(R + .008, R - .008, r) * smoothstep(-.10, .12, frac(v * 15) - .75 - v * 1.5) * 1.05;
    // Its light in the air, mountains at the edge of the world that move with the song, and what flies over the road.
    [branch] if (q.full > .01) { float x = abs(q.p.x), l = level((uint)min(x / view.z * 23, 23)), m = (noise(float2(q.p.x * 2.6 + 9, 2)) * .34 + noise(float2(q.p.x * 8.5, 7)) * .10) * smoothstep(.40, 1.3, x) * (.75 + .7 * l), e = -v - m; i += q.full * (1 - ground) * (.50 * exp(-max(r - R, 0) * 3.2) * (.6 + .6 * low.x) + .85 * exp(-abs(e) * 90) * step(.42, x) + .10 * step(e, 0) * step(.42, x)); i += q.full * ground * .55 * exp(-abs(q.p.x) * 3.2) * exp(-v * 2.2) * (.4 + low.x + .5 * hit.x); }
    return float2(i * lerp(smoothstep(1.78, .9, abs(q.p.x)) * .35 + .65, 1, q.full), .10 + z * .035 + (1 - ground) * v * .5);
}
// ---- in between and fierce ----
// The ring that everybody knows: around the cover on the whole screen, along the rim on the desktop.
float2 ring_(At q)
{
    float a = abs(frac(q.a * 2) * 2 - 1) * 24, l = level((uint)a), on = smoothstep(.40, .30, abs(frac(a * 2) - .5));
    float s = on * (smoothstep(.008, -.004, q.d - .012 - .26 * l) * (.30 + 2.2 * q.d) + .8 * exp(-abs(q.d - .012 - .26 * l) * 70)) * (1 - q.full), h = q.a * 2;
    [branch] if (q.full > .01)
    {
        float r = length(q.p), th = abs(atan2(q.p.x, q.p.y)) / 3.14159 * 24, R = .60 + .035 * low.x + .03 * hit.x; l = level((uint)th); on = smoothstep(.40, .28, abs(frac(th * 2) - .5));
        float d = r - R; s += q.full * (step(0, d) * on * (smoothstep(.008, -.004, d - .02 - .36 * l) * (.35 + 1.8 * d) + .9 * exp(-abs(d - .02 - .36 * l) * 60)) + 1.1 * exp(-abs(d + .018) * 110) + .35 * exp(-abs(d) * 9));
        s += q.full * .45 * step(d, -.03) * on * smoothstep(.008, -.004, -d - .04 - .10 * l); h = lerp(h, th / 24, q.full);
        // Rays between the bars, a second ring that listens to the bass, and every beat leaves the ring as a wave.
        float a_ = atan2(q.p.y, q.p.x); s += q.full * (.26 * exp(-max(d, 0) * 2.1) * step(0, d) * l * (.4 + .6 * on) + .75 * exp(-abs(r - .30 - .05 * low.x - .035 * band(1) * sin(a_ * 5 + q.t) - .02 * band(3) * sin(a_ * 13 - q.t * 2)) * 85) * (.4 + .9 * low.x) + .30 * exp(-r * 5.5) * (.3 + low.x + .7 * hit.x)); [unroll] for (int j = 0; j < 4; j++) s += q.full * ring[j].w * .55 * exp(-abs(r - R - ring[j].z * .85) * 24) * saturate(1 - ring[j].z * .8);
    }
    return float2(s * 1.15, h * .8);
}
// Honeycomb. Cells light up with their part of the sound.
float2 hive(At q)
{
    float2 p = q.p * 5.2 + float2(q.t * .06, 0), s_ = float2(1, 1.7320508), a = p - s_ * floor(p / s_) - s_ * .5, b = p - s_ * .5 - s_ * floor((p - s_ * .5) / s_) - s_ * .5, g = dot(a, a) < dot(b, b) ? a : b, id = floor((p - g) * 2 + .5);
    float2 e = abs(g); float d = .5 - max(e.x, dot(e, float2(.5, .8660254))); float4 r = hash4(id);
    float on = sq(level((uint)(r.x * 24))) * (.4 + .6 * r.y) * (.7 + .6 * hit.x), s = exp(-abs(d - .035) * 34) * (.16 + 1.0 * on) + smoothstep(.05, .10, d) * on * (.75 + .5 * saturate(1 - d * 2.2));
    return float2(s * 1.35 * q.mask, r.z * .5 + .12 * length(q.p));
}
// Down the tunnel, turning.
float2 tunnel(At q)
{
    float2 p = q.p + lerp(0, .10, q.full) * float2(sin(q.t * .4), cos(q.t * .31)); float r = pow(pow(abs(p.x / lerp(view.z, 1.25, q.full)), 5) + pow(abs(p.y), 5), .2) + .02, z = .55 / r + q.t * .55, a = atan2(p.y, p.x) / TAU + .06 * sin(z * .7);
    float n = floor(z * 2.2), w = .5 - abs(frac(z * 2.2) - .5), u = .5 - abs(frac(a * 16) - .5), far = saturate(r * 1.25);
    float s = exp(-w * 13 * far) * (.55 + 1.1 * hit.x) + exp(-u * 15 * sqrt(far)) * .55 + step(.72, hash(float2(floor(a * 16 + 32) % 16, n))) * level((uint)(abs(n) * 7) % 24) * .55;
    [branch] if (q.full > .01) { float g = exp(-sq((frac(z * .12 + q.t * .22) - .5) * 9)); s += q.full * (.65 * g * (.4 + hit.x) + .55 * step(.62, hash(float2(floor(a * 16 + 32) % 16 + 40, n))) * sq(level((uint)(abs(n) * 5 + 3) % 24)) * smoothstep(.0, .2, min(w, u))); return float2(s * lerp(far * far, far, q.full) * q.mask * 1.35 + .9 * exp(-length(p) * 5) * (.4 + low.x + hit.x) * q.full, n * .07 + .1 * r); }
    return float2(s * far * far * q.mask * 1.1, n * .07 + .1 * r);
}
// Everything out of step.
float2 glitch(At q)
{
    float clock = time.y * 5, k_ = smoothstep(.55, 1, frac(clock)), i = 0, h = 0;
    [unroll] for (int s = 0; s < 2; s++)
    {
        float seed = (floor(clock) + s) % 509; [unroll] for (int k = 0; k < 2; k++)
        {
            float row = floor(q.p.y * (9 + 14 * k)), x = q.p.x * (1.3 + 1.7 * k) + hash(float2(row, seed)) * 9; float4 r = hash4(float2(floor(x), row + seed * 1.7));
            float v = step(.72 - .30 * hit.x - .15 * low.x, r.x) * smoothstep(.5, .46, abs(frac(x) - .5) / (.35 + .65 * r.y)) * (.35 + .65 * step(.5, frac(q.p.y * 46))) * (s ? k_ : 1 - k_);
            i += v * (.35 + .5 * r.z); h += v * r.w * .4;
        }
    }
    return float2((i * (.75 + .6 * hit.x) + .25 * exp(-abs(q.p.y - 1.3 + 2.6 * frac(time.y * .13)) * 30)) * q.mask * 1.2, h / max(i, .001));
}
// ---- One artist's own ----
// Drawn by hand instead of lit: flat colours, thick black ink, and every line is drawn anew eight times a second. The five
// colours have parts to play here: the ground, the main one, the second, the paler one, and the spark.
#define GROUND tone[0].rgb
#define MAIN tone[1].rgb
#define SECOND tone[2].rgb
#define PALE tone[3].rgb
#define SPARK tone[4].rgb
static const float3 INK = float3(.027, .026, .038);
float px() { return 2 / view.y * max(high.z, 1); }
float in_(float d) { return saturate(.5 - d / px()); }
void lay(inout float4 c, float3 col, float a) { a = saturate(a); c = float4(c.rgb * (1 - a) + col * a, c.a * (1 - a) + a); }
void glow(inout float4 c, float3 col, float a) { c.rgb += col * a; c.a = saturate(c.a + a * .55); }
// A shape with its outline.
void put(inout float4 c, float3 col, float d, float line_) { lay(c, INK, in_(d - line_)); lay(c, col, in_(d)); }
float2 boil(float2 p, float much) { float b = floor(time.y * 8) % 61; return p + much * .27 * (sin(p.yx * float2(9, 11) + b * float2(2.4, 3.7)) + sin(p.yx * float2(23, 19) + p * 7 + b * float2(5.3, 1.9))); }
float seg(float2 p, float2 a, float2 b) { p -= a; b -= a; return length(p - b * saturate(dot(p, b) / dot(b, b))); }
float oval(float2 p, float2 r) { return (length(p / r) - 1) * min(r.x, r.y); }
// Straight from one height to the next, as peaks are: how high, and whether it goes up. Every other one is a valley.
float2 jag(float x, float seed) { float i = floor(x), odd = i - 2 * floor(i * .5); float a = hash(float2(i, seed)) * .45 + .55 * odd, b = hash(float2(i + 1, seed)) * .45 + .55 * (1 - odd); return float2(lerp(a, b, x - i), b - a); }

// Dandelions, and the wind that takes them.
// What a drawing has behind it on the whole screen: light that folds over itself, and a ring from the middle for each beat.
float3 behind_(At q, float3 dark, float3 mid, float3 light_, float2 from)
{
    float2 p = q.p; float n1 = noise(p * 1.2 + float2(q.t * .08, -q.t * .05)), n2 = noise(p * 2.6 + n1 * 2.8 - q.t * .07), f = n1 * .55 + n2 * .45, r = length(p - from); float3 col = lerp(lerp(light_, mid, saturate(r * .95 - .10 - .35 * low.x)), dark, saturate(r * .85 - .55)); col = lerp(col, lerp(mid, light_, n2), smoothstep(.50, .80, f) * .45);
    [unroll] for (int k = 0; k < 4; k++) col += light_ * ring[k].w * .20 * exp(-abs(r - ring[k].z * 1.25) * 11) * saturate(1.1 - ring[k].z * .7); return col;
}
// Streaks that fly in towards a point, or away from it.
float streaks(float2 p, float turn_, float speed, float many)
{
    float r = length(p) + .001, a = (atan2(p.y, p.x) + turn_ * log(r)) / TAU, s = 0; [unroll] for (int k = 0; k < 2; k++) { float n = many * (1 + k * .62), i = floor(frac(a + 1) * n), h = hash(float2(i, k + 41)), u = abs(frac(frac(a + 1) * n) - .5), run = frac(log(r) * .55 + speed * (.6 + .8 * h) + h * 7); s += step(.42, hash(float2(i, k + 77))) * smoothstep(.34, .10, u) * smoothstep(0, .08, run) * smoothstep(.55, .08, run) * (.45 + .9 * level((uint)(h * 24))); } return s * smoothstep(.02, .35, r);
}
float4 clocks(At q)
{
    float4 c = 0; [branch] if (q.full > .01) { float2 s = q.p - float2(0, .52); float sun = length(s), R = .50 + .03 * low.x; float3 col = lerp(lerp(GROUND, SECOND, .75), lerp(MAIN, PALE, .30), smoothstep(-1.0, .95, q.p.y)); col = lerp(col, lerp(SPARK, PALE, .55), .88 * in_(sun - R) + .45 * exp(-max(sun - R, 0) * 2.6) * (.6 + .6 * low.x)); [unroll] for (int h = 0; h < 3; h++) { float top = .60 + .13 * h - .10 * sin(q.p.x * (1.1 + .5 * h) + h * 2.2) - .02 * sin(q.p.x * 7 + h) - .012 * abs(sin(q.p.x * 41 + h * 3 + q.t * .8)) * h; col = lerp(col, lerp(lerp(MAIN, SECOND, .45 + .25 * h), GROUND, .20 + .28 * h), in_(top - q.p.y)); } lay(c, col, q.full); }
    [loop] for (int k = 0; k < 6; k++)
    {
        float side = k % 2 ? 1 : -1, n = k / 2, tall = (.92 - .23 * n + .07 * (k % 2)) * lerp(.62, 1.15, q.full), wide = tall * .21;
        float foot = side * (view.z - .15 - .27 * n - .05 * (k % 2)), sway = .05 * sin(q.t * .55 + k * 1.4) + .03 * low.x * side;
        [branch] if (abs(q.p.x - foot) > wide * 1.3 + .20 || q.p.y < 1 - tall - wide * 1.3) continue;
        float2 head = float2(foot - side * .06 * n + sway, 1 - tall), v = q.p - head;
        float up = saturate((1 - q.p.y) / tall);
        lay(c, SECOND, in_(abs(q.p.x - lerp(foot, head.x, up * up) - .012 * sin(up * 5 + k)) - .0045) * step(head.y, q.p.y) * .9);
        float r = length(v) / wide;
        [branch] if (r < 1.25)
        {
            float a = atan2(v.y, v.x) + sway * 2, n1 = 34, gone = smoothstep(.0, .25, abs(frac(a / TAU + .13 * k + .1) - .5) - .09);
            float h1 = abs(frac(a / TAU * n1) - .5) * TAU / n1 * r * wide, h2 = abs(frac(a / TAU * 21 + .3) - .5) * TAU / 21 * r * wide;
            float hair = in_(h1 - .0012) * step(r, .97) * .5 + in_(h2 - .0014) * step(r, .66) * .55;
            float tuft = (in_(h1 - .010 * smoothstep(.80, .98, r)) * step(r, 1.0) * step(.80, r) + in_(h2 - .010 * smoothstep(.52, .66, r)) * step(r, .67) * step(.52, r) * .7);
            float3 col = lerp(PALE, k % 3 == 0 ? MAIN : k % 3 == 1 ? SPARK : SECOND, .30 + .4 * r);
            lay(c, col, (.16 * smoothstep(1.02, .2, r) + saturate(hair + tuft)) * lerp(step(r, .4), 1, gone));
            lay(c, lerp(INK, SECOND, .5), in_((r - .13) * wide));
        }
    }
    [loop] for (int j = 0; j < 2; j++)
    {
        float2 g = q.p * (2.5 + 1.5 * j) + float2(-q.t * (.17 + .05 * j), q.t * (.06 + .03 * j)) + j * 4.3; g.x += hash(float2(floor(g.y), j + 60)) * 7;
        float4 r = hash4(floor(g) + j * 23.0); float2 f = turn(frac(g) - .5 - (r.xy - .5) * .4, .55 * sin(q.t * .5 + r.z * 9) + .35) / (.16 + .10 * r.w);
        [branch] if (r.z < .40 || dot(f, f) > 1.6) continue;
        float a = atan2(f.x, -f.y), l = length(f), w = px() * (2.5 + 1.5 * j) / (.16 + .10 * r.w);
        float s = saturate(1 - (seg(f, 0, float2(.03, .95)) - .03) / w) + saturate(1 - (abs(frac(a * 3.2 + .5) - .5) / 3.2 * l - .025) / w) * step(abs(a), 1.12) * step(l, .92);
        s += saturate(1 - (abs(l - .92) - .05) / w) * step(abs(a), 1.18) * .8 + saturate(1 - (oval(f - float2(.03, 1), float2(.07, .17))) / w);
        lay(c, lerp(PALE, r.w > .5 ? MAIN : SPARK, .3), saturate(s) * .9 * lerp(smoothstep(.62, .3, q.d), 1, q.full));
    }
    return c;
}
// Mushrooms that shine in the dark, tall grass and fireflies.
float4 woods(At q)
{
    float4 c = 0; float b = 1 - q.p.y, size = lerp(.55, 1.05, q.full); float2 p = boil(q.p, .008);
    float fog = noise(float2(q.p.x * 1.4 + q.t * .1, q.p.y * 2 - q.t * .05));
    lay(c, GROUND, q.full * .72); lay(c, lerp(SPARK, SECOND, fog), exp(-b * lerp(6, 2.2, q.full)) * .55 * (.6 + .6 * fog));
    // Only those that stand near.
    int near = (int)floor(p.x / (view.z - .16) * 3 + 3.5);
    [loop] for (int k = max(near - 1, 0); k <= min(near + 1, 6); k++)
    {
        static const float3 all[7] = { float3(.52, .71, .30), float3(.18, .58, .72), float3(.93, .80, .41), float3(.66, .22, .55), float3(.35, .12, .28), float3(.08, .05, .64), float3(.74, .60, .47) };
        float3 r = all[k]; float w = (.20 + .15 * r.x) * size, tall = (.30 + .62 * r.y) * size * (1 + .10 * band(k % 5));
        float x = (k - 3) / 3.0 * (view.z - .16) + .14 * (r.z - .5), lean = .05 * sin(q.t * .4 + k);
        [branch] if (abs(p.x - x) > w * 1.9 + .05) continue;
        float2 v = p - float2(x + lean, 1 - tall); float3 col = k % 3 == 0 ? MAIN : k % 3 == 1 ? SPARK : SECOND;
        // Its light in the air.
        lay(c, col, .30 * saturate(exp(-dot(v, v) / (w * w) * 1.4) - .008) * (.6 + .8 * band((k + 1) % 5)));
        [branch] if (abs(v.x) < w * 1.4 && v.y > -w * 1.2)
        {
            float up = saturate(v.y / tall), stem = abs(v.x + lean * up * up) - w * (.13 + .10 * up * up);
            put(c, lerp(PALE, col, .25 + .4 * up), max(stem, -v.y), .010);
            float squash = 1 - .10 * hit.x * feel.x, cap = max(oval(v, float2(w, w * .78 * squash)), v.y - w * .10);
            put(c, col, cap, .012);
            lay(c, PALE, in_(max(oval(v - float2(-.35, -.34) * w, float2(.20, .15) * w), cap + .01)) + in_(max(oval(v - float2(.32, -.42) * w, float2(.15, .12) * w), cap + .01)) + in_(max(oval(v - float2(.62, -.10) * w, float2(.11, .10) * w), cap + .01)));
            lay(c, INK, in_(max(cap + .008, w * .02 - v.y)) * .45);
        }
    }
    float gx = p.x * 26, tip = (.05 + .17 * hash(float2(floor(gx), 3))) * size * (1 + .3 * low.y), bend = .35 * sin(q.t * .7 + q.p.x * 3) * b / .2;
    lay(c, INK, in_(b - tip * (1 - abs(frac(gx + bend) - .5) * 2) - .012));
    [unroll] for (int j = 0; j < 2; j++)
    {
        float2 g = q.p * (3.2 + j) + float2(sin(q.t * .3 + j) * .4, q.t * (.10 + .06 * j)); g.x += hash(float2(floor(g.y), j + 20)) * 7; float4 r = hash4(floor(g) + j * 9.0);
        float d = length(frac(g) - .5 - (r.xy - .5) * .6), on = sq(.5 + .5 * sin(time.y * (.8 + r.w) + r.x * 30)) * step(.55, r.z) * lerp(smoothstep(.6, .25, q.d), 1, q.full);
        lay(c, SPARK, on * .5 * exp(-d * 11)); lay(c, PALE, on * smoothstep(.055, .03, d));
    }
    return c;
}
// Far out: hand-cut stars, a few worlds with rings, and mist between them.
float4 space(At q)
{
    float4 c = 0; float2 p = q.p; float t = q.t * .05, n = noise(p * 1.3 + t) * .6 + noise(p * 2.9 - t * 1.6 + 5) * .4, here = lerp(q.mask, 1, q.full);
    lay(c, GROUND, q.full * .82); lay(c, lerp(MAIN, SECOND, smoothstep(.35, .7, n)), here * smoothstep(.34, .85, n) * (.62 + .35 * low.x));
    [loop] for (int k = 0; k < 3; k++)
    {
        float2 g = p * (3.2 + 2.4 * k) + float2(q.t * (.05 + .05 * k), k * 3.1); float4 r = hash4(floor(g) + k * 41.0); float2 f = abs(frac(g) - .5 - (r.xy - .5) * .7);
        [branch] if (r.y < .5 || max(f.x, f.y) > .33) continue;
        float size = (.08 + .22 * r.w * r.w) * (.7 + .6 * sin(time.y * (.6 + r.z) + r.x * 20) * .5 + .5 * band(k + 1));
        // Four points, drawn in towards the middle.
        float s = saturate((sqrt(size) - sqrt(f.x + .0005) - sqrt(f.y + .0005)) * 14);
        lay(c, r.z > .8 ? SPARK : PALE, s * lerp(smoothstep(.65, .2, q.d), 1, q.full));
    }
    [loop] for (int j = 0; j < 3; j++)
    {
        float2 at = float2((j == 0 ? -.80 : j == 1 ? .84 : .30) * view.z, j == 0 ? -.62 : j == 1 ? .58 : -.93) + .03 * float2(sin(q.t * .2 + j), cos(q.t * .17 + j * 2));
        float R = (j == 0 ? .20 : j == 1 ? .27 : .11) * lerp(.62, 1.05, q.full) * (1 + .06 * hit.x); float2 v = boil(p, .006) - at;
        [branch] if (length(v) < R * 2.6)
        {
            float2 l = turn(v, .45 - j * .5); float ring_ = abs(length(l * float2(1, 3.6)) - R * 1.75) / 1.6 - R * .10; float3 col = j == 0 ? SECOND : j == 1 ? MAIN : SPARK;
            put(c, PALE, max(ring_, l.y), .008);
            float d = length(v) - R; put(c, col, d, .012);
            lay(c, lerp(col, INK, .45), in_(max(d, R * .92 - length(v + float2(.42, .34) * R))));
            lay(c, lerp(col, PALE, .45), in_(max(d, abs(l.y + R * .22 + .02 * sin(l.x / R * 5)) - R * .10)));
            put(c, PALE, max(ring_, -l.y), .008);
        }
    }
    return c;
}
// Cold mountains in layers of paper, a low sun, and snow on the wind.
float4 peaks(At q)
{
    float4 c = 0; float2 p = boil(q.p, .005); float b = 1 - p.y, much = lerp(.36, 1, q.full);
    // From the nearest to the farthest, and no further than can be seen.
    [loop] for (int k = 3; k >= 0; k--)
    {
        float tall = (1.02 - .23 * k) * much;
        [branch] if (c.a > .99 || b > tall * 1.2 + .06) continue;
        float x = p.x * (1.5 + .55 * k) + q.t * (.012 + .016 * k) + k * 7.7; float2 rock = jag(x, k), chip = jag(x * 4.3, k + 9);
        float top = tall * (.30 + .72 * rock.x + .13 * chip.x) + .04 * band(k) * much, d = (b - top) * .62;
        float3 col = lerp(lerp(SECOND, GROUND, k / 3.0), INK, .12 * k); float4 s = 0; put(s, col, d, .007);
        // Snow lies on the heights, with a torn lower edge, and most where the light falls.
        lay(s, lerp(PALE, col, .10 * k), in_(max(d + .006, tall * .62 - b + .10 * much * abs(frac(x * 5.3) - .5) + .05 * much * chip.x)) * (rock.y < 0 ? 1 : .5));
        c += s * (1 - c.a);
    }
    [branch] if (c.a < .99)
    {
        float4 s = 0; lay(s, lerp(SECOND, GROUND, saturate(b * .6)), q.full * .9);
        float2 sun = p - float2(-.52 * view.z, lerp(-.94, -.36, q.full)); float R = .22 * lerp(.8, 1, q.full) * (1 + .10 * low.x), l = length(sun);
        lay(s, SPARK, .35 * exp(-l * 5) + in_(l - R)); lay(s, MAIN, in_(abs(l - R * 1.22 - .03 * hit.x) - .006)); c += s * (1 - c.a);
    }
    [unroll] for (int j = 0; j < 2; j++)
    {
        float2 g = turn(q.p, .22) * float2(1.6, 9 + 4 * j) + float2(-q.t * (.7 + .4 * j) * (1 + low.x), j * 5.0); float4 r = hash4(floor(g) + j * 13.0); float2 f = frac(g) - .5;
        lay(c, PALE, smoothstep(.10, .03, abs(f.y - (r.x - .5) * .6)) * smoothstep(.42 * r.y, .1 * r.y, abs(f.x)) * step(.55, r.z) * .85 * lerp(smoothstep(.55, .2, q.d), 1, q.full));
    }
    return c;
}
// ---- in between ----
// A web in every corner, and the gang on its threads.
float4 web(At q)
{
    float4 c = 0; lay(c, GROUND, q.full * .78); float2 half_ = float2(view.z, 1); float shake = .012 * hit.x * sin(time.y * 34);
    // A whole web hangs behind them, and trembles with what is loud.
    [branch] if (q.full > .01) { lay(c, behind_(q, GROUND, SECOND, lerp(MAIN, PALE, .35), 0), q.full); float2 u = q.p + .02 * float2(sin(q.t * .7), cos(q.t * .5)); float l = length(u) + .001, A = (atan2(u.y, u.x) / TAU + 1) * 16, f = frac(A), way = l * (1 + .10 * (1 - sq(f * 2 - 1))) * 7 - .25 * low.x, n = floor(way), w = .0022 + .0060 * level((uint)min(n * 2, 23)); lay(c, PALE, q.full * .80 * max(in_(min(f, 1 - f) / 16 * TAU * l - .0016), step(.4, way) * in_(abs(frac(way) - .5) / 7 - w)) * exp(-l * .30)); }
    float2 v = half_ - abs(q.p) + shake; float r = length(v), a = atan2(v.y, v.x) / (TAU * .25), long = lerp(.52, .84, q.full) * (1 + .07 * low.x) + .07 * hash(sign(q.p));
    [branch] if (r < long * 1.15)
    {
        float spoke = abs(frac(a * 6) - .5), n = floor(a * 6), sag = 1 + .16 * (1 - sq(frac(a * 6) * 2 - 1));
        float turns = r * sag / long * 6; float line_ = min((.5 - spoke) / 6 * TAU * .25 * r, abs(frac(turns) - .5) * long / 6 / sag + (turns > 6.2 ? 1 : 0));
        float w = .0032 + .004 * band((uint)(n + 5) % 5) * smoothstep(long, 0, r);
        lay(c, lerp(PALE, MAIN, saturate(turns / 6)), in_(line_ - w) * smoothstep(long * 1.12, long * .85, r));
    }
    float there = (q.p.x / (view.z * .92) + 1) * 3 - .5;
    [loop] for (int k = max((int)floor(there), 0); k <= min((int)floor(there) + 1, 5); k++)
    {
        static const float2 all[6] = { float2(.75, .62), float2(.25, .30), float2(.60, .12), float2(.88, .20), float2(.15, .47), float2(.52, .78) };
        float2 h = all[k]; float size = (.075 + .05 * h.x) * lerp(.9, 1.35, q.full), x = ((k + .5) / 3 - 1) * view.z * .92 + .02 * sin(q.t * .9 + k * 1.9);
        [branch] if (abs(q.p.x - x) > size * 2.4) continue;
        float y = -1 + (.16 + .62 * h.y * lerp(.45, 1, q.full)) + .05 * sin(q.t * .7 + k) + .09 * band(k % 5) + .07 * hit.x;
        lay(c, PALE, in_(abs(q.p.x - x) - .0022) * step(q.p.y, y) * .8);
        float2 f = turn(q.p - float2(x, y), .16 * sin(q.t * 1.3 + k * 2)) / size;
        [branch] if (dot(f, f) < 5.5)
        {
            f.x = abs(f.x); float kick = .16 * hit.x * (k % 2 ? 1 : -1);
            float leg = min(min(min(seg(f, float2(.15, -.1), float2(.95, -.85 - kick)), seg(f, float2(.95, -.85 - kick), float2(1.35, .1))), min(seg(f, float2(.2, 0), float2(1.15, -.32)), seg(f, float2(1.15, -.32), float2(1.55, .62 + kick)))),
                min(min(seg(f, float2(.2, .1), float2(1.08, .22 + kick)), seg(f, float2(1.08, .22 + kick), float2(1.30, 1.10))), min(seg(f, float2(.15, .2), float2(.78, .70)), seg(f, float2(.78, .70), float2(.85, 1.50 - kick)))));
            float body = min(oval(f - float2(0, .48), float2(.50, .62)), oval(f + float2(0, .22), float2(.32, .32))), d = min(leg - .075, body);
            lay(c, k % 2 ? MAIN : PALE, in_((d - .10) * size)); lay(c, INK, in_(d * size));
            // The mark on its back, and its eyes.
            lay(c, k % 2 ? PALE : MAIN, in_(max(f.x - .20 * abs(f.y - .5) / .28 - .03, abs(f.y - .5) - .28) * size)); lay(c, PALE, in_((length(f - float2(.12, -.30)) - .075) * size));
        }
    }
    return c;
}
// Rows and rows of old cartoon eyes. They look about together, blink, and open wide on the beat.
float4 eyes(At q)
{
    float4 c = 0; float cell = lerp(.23, .40, q.full); float2 p = boil(q.p, .005), g = p / float2(cell, cell * 1.12); float row = floor(g.y); g.x += .5 * (row % 2 != 0) + q.t * .06 * (row % 2 != 0 ? 1 : -1);
    float2 i = floor(g), f = (g - i - .5) * float2(cell, cell * 1.12); float4 r = hash4(i + 77); float2 at = float2(i.x + .5 - (g.x - p.x / cell), i.y + .5) * float2(cell, cell * 1.12);
    float2 e = float2(view.z, 1) - abs(at); float some = q.full > .5 ? 1 : step(min(e.x, e.y), cell * .62);
    lay(c, INK, q.full); 
    // What hangs between them.
    float2 h = float2(cell * .5 - abs(f.x), f.y); float drop = max(h.x - cell * .105 * saturate((h.y / cell + .34) * 1.7), abs(h.y) - cell * .30);
    lay(c, hash(floor(g - float2(.5, 0)) + 5) > .5 ? MAIN : SECOND, in_(drop * .9) * q.full);
    float open = 1 + .20 * hit.x * feel.x, blink = saturate(abs(frac(time.y * (.11 + .07 * r.x) + r.y) - .5) * 26); float R = cell * .31 * (.88 + .24 * band((uint)(r.w * 5)));
    float2 size = float2(R * .80, R * 1.22 * open * max(blink, .06));
    [branch] if (some > 0)
    {
        float d = oval(f, size); lay(c, r.z > .82 ? SPARK : PALE, in_(d - .010) * (q.full > .5 ? 0 : 1)); put(c, r.z > .82 ? SPARK : PALE, d, .008);
        float2 to = float2(sin(q.t * .55), sin(q.t * .83 + 1)) * float2(view.z, .9) - at, v = f - normalize(to + .001) * R * .30 * float2(1, 1.1);
        // A slice is missing, as it was drawn a hundred years ago.
        float2 w = turn(v, -.7); float slice = max(-w.x, abs(w.y) - w.x * .55);
        lay(c, INK, in_(max(max(oval(v, float2(.40, .62) * R), d + .004), -slice)));
    }
    return c;
}
// An old television between two stations.
float4 tube(At q)
{
    float2 p = q.p; float line_ = floor(p.y * 60), roll = frac(time.y * .11) * 2.6 - 1.3, torn = exp(-sq((p.y - roll) * 7));
    p.x += (.05 * torn + .10 * hit.x * feel.x * step(.80, hash(float2(line_, floor(time.y * 12) % 97)))) * (hash(float2(line_, 2)) - .3) * 2;
    float x = (p.x / view.z * .5 + .5) * 7 + q.t * .12; uint n = (uint)(floor(x) + 70) % 7; float edge_ = abs(frac(x) - .5);
    float3 col = n == 0 ? PALE : n == 1 ? SPARK : n == 2 ? SECOND : n == 3 ? lerp(SECOND, PALE, .45) : n == 4 ? MAIN : n == 5 ? lerp(MAIN, INK, .45) : GROUND;
    float tall = (.16 + .55 * level(n * 3 + 1)) * lerp(.55, 1.15, q.full), v = abs(p.y) - 1 + tall;
    float4 c = 0; lay(c, GROUND, q.full * .92);
    // The bars of the test card stand as high as the music, above and below.
    lay(c, INK, in_((-v - .012) * 1) * step(edge_, .5) * lerp(smoothstep(.6, .25, q.d), 1, q.full)); lay(c, col, in_(-v) * in_((edge_ - .47) * .4) * lerp(smoothstep(.6, .25, q.d), 1, q.full));
    // Rings in the middle, as if something were about to begin.
    float r = length(p), w = abs(frac(r * 3.2 - q.t * .25) - .5) / 3.2; lay(c, lerp(PALE, MAIN, saturate(r)), in_(w - .012 - .03 * hit.x) * step(r, .92) * q.full * .55);
    float snow = hash(floor(q.p * 150) + floor(time.y * 24) % 113); lay(c, PALE, (snow > .86 ? .5 : 0) * lerp(q.mask * .8, .25, q.full) * (.4 + .8 * torn + .5 * high.x));
    float scan = .82 + .18 * sin(q.p.y * view.y * .5236 * .5); c.rgb *= scan * (1 + .25 * torn);
    return saturate(c);
}
// ---- fierce ----
// The sun behind the king: rays, thick lines, and dots as in a cheap comic.
float4 rays(At q)
{
    float4 c = 0; float2 p = boil(q.p, .010), v = p - float2(0, lerp(0, .62, q.full)); float a = atan2(v.x, -v.y) / TAU + .5 + q.t * .012, r = length(v); float n = 28, i = floor(a * n), e = min(frac(a * n), 1 - frac(a * n)) / n * TAU * r;
    uint k = (uint)(i + n * 40) % (uint)n; float3 col = k % 2 ? MAIN : k % 4 ? SPARK : SECOND;
    float on = q.full > .5 ? 1 : in_(q.d - (.05 + .30 * level((k * 5) % 24)) * smoothstep(0, .06, e * 1.2 + .012));
    lay(c, INK, q.full > .5 ? 0 : in_(q.d - .02 - (.05 + .30 * level((k * 5) % 24)) * smoothstep(0, .06, e * 1.2 + .022)));
    lay(c, col, on); lay(c, INK, on * in_(e - .004 - .004 * r));
    // Dots that grow outwards.
    float2 g = turn(q.p, .6) * 26; float dot_ = length(frac(g) - .5) / 26; lay(c, k % 2 ? GROUND : MAIN, on * in_(dot_ - .019 * saturate((q.full > .5 ? r * .72 : 1 - q.d * 4) - .25 + .25 * low.x)));
    float R = .40 * (1 + .14 * low.x + .16 * hit.x), spike = .5 + .5 * cos(atan2(v.x, -v.y) * 18 + q.t * .6);
    [branch] if (q.full > .01) { float d = (r - R * (1 + .16 * spike)) * .8; float4 s = 0; put(s, PALE, d, .018); put(s, SPARK, r - R * .86, .010); c = c * (1 - s.a * q.full) + s * q.full; }
    return c;
}
// Flat fire: three sheets of it, each with its outline.
float4 fire(At q)
{
    float4 c = 0; float2 p = q.p; float t = q.t * .9, b = lerp(q.d + .10 * (1 - p.y) * step(p.y, 1), (1 - p.y) * .62, q.full); lay(c, GROUND, q.full * .9);
    float n = noise(float2(p.x * 2.6, p.y * 1.7 + t)) * .62 + noise(float2(p.x * 6.1 + 3, p.y * 3.4 + t * 1.8)) * .28 + noise(float2(p.x * 13, p.y * 7 + t * 2.7)) * .10;
    float hot = lerp(.36, .98, q.full) * (.60 + .40 * low.x + .25 * hit.x), v = n * 1.55 - b / hot, w = px() * 3.2, o = .055;
    float3 all[4] = { MAIN, SECOND, SPARK, PALE };
    [unroll] for (int k = 0; k < 4; k++) { float at = .10 + .235 * k; lay(c, INK, k < 2 ? saturate((v - at + o) / w + .5) : 0); lay(c, all[k], saturate((v - at) / w + .5)); }
    float2 g = p * float2(5, 3.4) + float2(sin(t + p.y * 3) * .3, t * 1.5); g.x += hash(float2(floor(g.y), 4)) * 9; float4 r = hash4(floor(g)); float d = length(frac(g) - .5 - (r.xy - .5) * .6);
    lay(c, SPARK, smoothstep(.09, .05, d / (.4 + r.w)) * step(.66, r.z) * lerp(smoothstep(.55, .2, q.d), 1, q.full));
    return c;
}
// Everything rushes to the middle, and every hit cuts the picture in two.
float4 slash_(At q)
{
    float4 c = 0; float2 p = q.p; lay(c, GROUND, q.full * .95); [branch] if (q.full > .01) { lay(c, behind_(q, GROUND, SECOND, lerp(MAIN, SPARK, .35), 0), q.full); lay(c, MAIN, q.full * .75 * saturate(streaks(p, 0, -q.t * .8, 54))); glow(c, PALE, q.full * exp(-length(p) * 3.6) * (.30 + .6 * low.x + .9 * hit.x)); } float fr = floor(time.y * 12) % 101, r = length(p), a = atan2(p.y, p.x) / TAU + .5;
    [unroll] for (int k = 0; k < 2; k++)
    {
        float n = 70 + 50 * k, x = a * n, i = floor(x); float4 h = hash4(float2(i, fr + k * 50)); float side = (.5 - abs(frac(x) - .5)) / n * TAU * r;
        // A wedge: wide at the rim and thin as a hair where it ends.
        float from = q.full > .5 ? lerp(1.25, .50, h.x * (.55 + .45 * low.x)) : 0, into = q.full > .5 ? saturate((r - from) * 1.6) : saturate(1 - q.d / (.05 + (.10 + .24 * band(k)) * h.x));
        lay(c, k ? MAIN : (q.full > .5 ? INK : PALE), step(.45, h.y) * in_((.5 - .5 * into * h.z) / n * TAU * r * 1.0 - side) * (into > 0));
    }
    // Splinters.
    float2 g = float2(a * 24, r * 2.2 - q.t * 1.1); float4 s = hash4(floor(g) + 3); float2 f = turn(frac(g) - .5 - (s.xy - .5) * .4, s.z * TAU + q.t) * float2(1.0, 1.4);
    float tri = max(dot(f, float2(.86, .5)), max(dot(f, float2(-.86, .5)), -f.y)) - .13 * s.w; float near = q.full > .5 ? smoothstep(.45, .8, r) : smoothstep(.5, .2, q.d);
    lay(c, INK, saturate(.5 - (tri - .035) * 26) * step(.5, s.z) * near); lay(c, s.x > .5 ? SPARK : SECOND, saturate(.5 - tri * 26) * step(.5, s.z) * near);
    [unroll] for (int j = 0; j < 2; j++)
    {
        float age = ring[j * 2].z, n = j * 2 + 1, w = .055 * ring[j * 2].w * sq(saturate(1 - age * 2.1)); float2 d = turn(p, .5 + 2.1 * hash(float2(n, floor(hit.w / 4)))); float at = d.y - .5 * (hash(float2(n + 4, floor(hit.w / 4))) - .5);
        float thin = w * saturate(1 - abs(d.x) / 2.2 ) - abs(at), here = q.full > .5 ? 1 : smoothstep(.45, .2, q.d);
        lay(c, INK, in_(-thin - .016 * step(.001, w)) * step(.001, w) * here); lay(c, PALE, in_(-thin) * step(.001, w) * here);
    }
    return c;
}
// Crooked teeth. They bite on the beat.
float4 jaws(At q)
{
    float4 c = 0; float2 p = boil(q.p, .012), half_ = float2(view.z, 1), e = half_ - abs(p); bool side = q.full < .5 && e.x < e.y;
    float x = side ? p.y : p.x, d = side ? e.x : e.y, seed = side ? sign(p.x) + 5 : sign(p.y); float big = lerp(.42, 1, q.full);
    lay(c, INK, q.full * .96);
    float shut = .5 + .5 * hit.x * (.4 + .6 * feel.x), bow = q.full * .22 * sq(p.x / view.z);
    [unroll] for (int k = 0; k < 2; k++)
    {
        // The back row is darker and stands between the front ones.
        float wide = (k ? .185 : .150) * big, u = x / wide + (k ? 0 : .5) + seed * .37, i = floor(u); float4 h = hash4(float2(i, seed * 3 + k * 9 + 20)); float at = (u - i - .5) * wide - (h.x - .5) * wide * .25;
        float gum = (.05 + .035 * k) * big + bow, long = (k ? .30 + .30 * h.y : .42 + .30 * h.y) * big * (.55 + .45 * low.x) * (.62 + .55 * shut), v = (d - gum) / long;
        float half1 = wide * .56 * pow(saturate(1 - v), h.z > .45 ? .62 : .95), tooth = max((abs(at + (h.w - .5) * .22 * long * v) - half1) * .8, d - gum - long);
        put(c, k ? PALE : lerp(PALE, SECOND, .55), tooth, .012);
        lay(c, lerp(PALE, MAIN, .35), in_(max(tooth + .010, at - half1 * .1 - wide * .02 + .0)) * .0 + in_(max(tooth + .012, wide * .16 - at)) * .55 * k);
    }
    float edge_ = (.085 + .018 * sin(x * 9 + seed * 2) + .016 * sin(x * 23)) * big + bow; put(c, MAIN, d - edge_, .014);
    lay(c, SECOND, in_(d - edge_ * .45)); lay(c, SPARK, in_(max(abs(d - edge_ * .72) - .006 * big, abs(frac(x * 3.1 / big) - .5) - .16)));
    return c;
}
// The clown from his channel, twice: white paint, a red stripe, blue diamonds, and a grin that sings along.
float4 clown(At q)
{
    float4 c = 0; float2 p = boil(q.p, .007); float a0 = atan2(q.p.y, q.p.x) / TAU * 16 + q.t * .1; lay(c, frac(a0) > .5 ? GROUND : lerp(GROUND, INK, .45), q.full);
    float side = p.x < 0 ? -1 : 1, R = lerp(.24, .50, q.full) * (1 + .05 * hit.x), jump = (.06 * hit.x + .05 * low.x) * (side < 0 ? 1 : .8);
    float2 at = float2(side * (view.z - lerp(.30, .66, q.full)), lerp(.76, .06, q.full) + .03 * sin(q.t * .8 + side) - jump);
    float2 v = turn(p - at, side * (.10 * sin(q.t * .6) + .08)) / R; float w = .030;
    [branch] if (dot(v, v) > 4.8) return c;
    float x = abs(v.x), an = atan2(v.x, v.y - .95) / TAU * 14; float collar = length(v - float2(0, .95)) - (.98 + .24 * (1 - 2 * abs(frac(an) - .5)) * (1 + .3 * low.x));
    put(c, MAIN, collar * .7 * R, .010); lay(c, SECOND, in_((length(v - float2(0, .95)) - .92) * R)); lay(c, INK, in_((abs(length(v - float2(0, .95)) - .92) - w * .5) * R));
    put(c, PALE, oval(float2(x - .84, v.y + .05), float2(.19, .23)) * R, .009); lay(c, MAIN, in_(oval(float2(x - .86, v.y + .05), float2(.09, .13)) * R));
    float head = min(oval(v, float2(.80, 1.0)), oval(v - float2(0, .26), float2(.87, .72))); put(c, PALE, head * R, .012);
    lay(c, MAIN, in_(max(x - .17 * saturate((-.22 - v.y) / .78), max(head + .02, v.y + .22)) * R));
    // Eyes that follow the song around the room.
    float blink = max(saturate(abs(frac(time.y * .17 + side * .2) - .5) * 24), .07); float2 e = float2(x - .31, v.y + .26), size = float2(.23, .37 * blink * (1 + .14 * hit.x)); float eye = oval(e, size);
    lay(c, SECOND, in_((abs(x - .31) / .085 + abs(v.y + .76) / .13 - 1) * .07 * R) + in_((abs(x - .40) / .095 + abs(v.y - .24) / .15 - 1) * .08 * R));
    put(c, PALE, eye * R, .009); float2 u = float2(v.x - (v.x < 0 ? -.31 : .31), v.y + .26) - float2(.08 * sin(q.t * .7) - side * .04, .06 + .08 * sin(q.t * .5)), z = turn(u, -.7);
    lay(c, INK, in_(max(max(oval(u, float2(.115, .20)), eye + .02), -max(-z.x, abs(z.y) - z.x * .5)) * R));
    put(c, MAIN, (length(v - float2(0, .13)) - .125) * R, .008);
    float open = .10 + .13 * band(1) + .07 * hit.x, bend = v.y - (.55 - .42 * x * x), half1 = open * sqrt(saturate(1 - sq(x / .66))), mouth = abs(bend) - half1;
    float lips = max(mouth - .085, x - .74); put(c, MAIN, lips * .8 * R, .008); lay(c, INK, in_((mouth - .012) * .8 * R) * step(x, .66)); lay(c, PALE, in_((mouth + .012) * .8 * R) * step(x, .64));
    lay(c, INK, in_(max(min(abs(frac(v.x / .19) - .5) * .19 - .010, abs(bend) - .010), mouth + .01) * R) * step(x, .64));
    return c;
}
// A clown's collar and his patches, wheeling around.
float4 ruff(At q)
{
    float4 c = 0; float2 p = boil(q.p, .008); 
    [branch] if (q.full > .01)
    {
        float r = length(p); float2 g = turn(p * (1 - .10 * hit.x * exp(-r)), q.t * .05 + .35 * exp(-r * 1.4) * sin(q.t * .3)) * 2.7; g = float2(g.x + g.y * .56, g.x - g.y * .56); float2 i = floor(g), f = abs(frac(g) - .5); uint n = (uint)((i.x + 2 * i.y) + 300) % 5;
        lay(c, n == 0 || n == 3 ? INK : n == 1 ? MAIN : n == 2 ? PALE : SECOND, q.full); lay(c, INK, in_((.47 - max(f.x, f.y)) / 2.7 ) * q.full);
        lay(c, SPARK, in_((max(f.x, f.y) - .10 - .10 * band(n)) / 2.7) * (n == 0) * q.full);
    }
    float2 e = float2(view.z, 1) - abs(p); bool side = e.x < e.y; float x = (side ? p.y : p.x) * 5.2 + q.t * .16, d = side ? e.x : e.y, big = lerp(1, 1.5, q.full);
    [unroll] for (int k = 0; k < 3; k++)
    {
        float u = x * (1 + .0 * k) + .5 * k, i = floor(u), tri = 1 - 2 * abs(frac(u) - .5), b = level((uint)(abs(i) * 7 + k * 5) % 24);
        float top = ((.15 - .045 * k) + (.17 - .035 * k) * tri * (.45 + .85 * b + .4 * hit.x)) * big * .75; put(c, k == 0 ? MAIN : k == 1 ? PALE : SECOND, (d - top) * .62, .010);
    }
    return c;
}
// A bright sky with clouds cut from paper.
float puffs(float2 p, float seed)
{
    float i = floor(p.x), d = 9; [unroll] for (int k = -1; k <= 1; k++) { float2 r = float2(hash(float2(i + k, seed)), hash(float2(i + k, seed + 7))); d = min(d, length(p - float2(i + k + .5 + (r.x - .5) * .3, .10 - .42 * r.y)) - .50 - .22 * r.x); }
    return min(d, .10 - p.y);
}
float4 clouds(At q)
{
    float4 c = 0; float2 p = boil(q.p, .005); float much = lerp(.40, 1, q.full);
    [loop] for (int k = 0; k < 4; k++)
    {
        [branch] if (c.a > .99) continue;
        float size = (.42 - .05 * k) * lerp(.62, 1, q.full), base = 1 - (.10 + .21 * k) * much - .03 * band(k) ; float2 v = float2(p.x + q.t * (.055 - .011 * k) + k * 5.3, p.y - base) / size; [branch] if (v.y < -1.12) continue;
        float d = puffs(v, k + 11);
        float4 s = 0; put(s, lerp(PALE, SECOND, .13 * k), d * size * .8, .009); [branch] if (d < 0) lay(s, lerp(SECOND, PALE, .45 - .08 * k), in_((puffs(v + float2(.05, -.24), k + 11) + .02) * size) * .55);
        c += s * (1 - c.a);
    }
    [branch] if (c.a < .99)
    {
        float4 s = 0; float2 sun = p - float2(.50 * view.z, lerp(-.92, -.50, q.full)); float l = length(sun), a = atan2(sun.y, sun.x) / TAU * 18 + q.t * .12;
        lay(s, lerp(SECOND, GROUND, saturate(.5 - q.p.y * .5)), q.full * .92); lay(s, PALE, step(.5, frac(a)) * smoothstep(lerp(.62, 2.3, q.full), .2, l) * .28);
        float R = .19 * lerp(.85, 1.1, q.full) * (1 + .10 * low.x); put(s, SPARK, l - R, .009); lay(s, PALE, in_(abs(l - R * .72) - .006));
        // Birds, two strokes each.
        [unroll] for (int j = 0; j < 3; j++) { float2 b = p - float2(frac(j * .37 + q.t * .012) * 2.4 * view.z - 1.2 * view.z, -.72 + .17 * j); float x = abs(b.x); lay(s, INK, in_(max(abs(b.y + x * (.55 + .5 * sin(q.t * 2.4 + j)) - 5 * x * x) - .005, x - .055))); }
        c += s * (1 - c.a);
    }
    return c;
}
// Black water, reeds, and somebody who looks out of it.
float4 swamp(At q)
{
    float4 c = 0; float2 p = boil(q.p, .006); float b = 1 - p.y, much = lerp(.46, 1, q.full);
    lay(c, GROUND, q.full * .9); [branch] if (q.full > .01) { float2 from = float2(.46 * view.z, -.48); lay(c, behind_(q, GROUND, SECOND, lerp(MAIN, PALE, .3), from), q.full); float2 u = q.p - from; glow(c, PALE, q.full * .30 * sq(noise(normalize(u + 1e-4) * 6 + q.t * .07)) * exp(-length(u) * .9) * (.6 + low.x)); float2 g = q.p * 6 + float2(q.t * .1, sin(q.t * .3 + q.p.x)); float4 h = hash4(floor(g)); float d = length(frac(g) - .5 - (h.xy - .5) * .6); glow(c, SPARK, q.full * step(.60, h.z) * (exp(-d * d * 420) * 1.6 + .30 * exp(-d * 9)) * sq(sin(time.y * (.6 + h.w) + h.x * 20)) * saturate(q.p.y * 1.5 + .7)); } float2 moon = p - float2(.46 * view.z, lerp(-.95, -.48, q.full)); float R = .24 * lerp(.8, 1, q.full); lay(c, PALE, in_(length(moon) - R) + .28 * exp(-length(moon) * 4) * (.6 + .6 * low.x)); lay(c, lerp(PALE, SECOND, .4), in_(max(length(moon) - R + .01, .92 * R - length(moon - R * float2(.30, -.18)))) * .7);
    [unroll] for (int j = 0; j < 2; j++)
    {
        float x = p.x * (4.2 + 1.7 * j) + j * 3.7, n = floor(x); float4 r = hash4(float2(n, j + 90)); float tall = (.34 + .52 * r.x) * much, bend = .10 * sin(q.t * .6 + n) * b * b / (4.2 + 1.7 * j) * 6, dx = (abs(frac(x) - .5 - (r.y - .5) * .5 - bend)) / (4.2 + 1.7 * j);
        lay(c, j ? INK : lerp(INK, SECOND, .35), step(.35, r.z) * in_(max(dx - .005, b - tall))); lay(c, j ? INK : lerp(INK, MAIN, .5), step(.35, r.z) * in_(oval(float2(dx, b - tall), float2(.019, .085))));
    }
    [loop] for (int k = 3; k >= 0; k--)
    {
        float top = (.13 + .125 * k) * much + .018 * sin(p.x * (3.1 + k) + q.t * (.5 + .1 * k) * (k % 2 ? 1 : -1)) + .012 * sin(p.x * 8.3 - q.t * .7 + k * 2) + .03 * band(k), d = b - top; float3 col = lerp(SECOND, INK, .16 + .17 * (3 - k));
        // Between two waves a pair of eyes comes up, higher the louder it is.
        float x = (k - 1.5) * .46 * view.z + .10 * sin(q.t * .13 + k * 2), size = .085 * lerp(.85, 1.3, q.full); float2 v = p - float2(x, 1 - top - size * (.9 * saturate(band((k + 1) % 5) * 2.2 - .35) - .25)); v.x = abs(v.x) - size * 1.02;
        [branch] if (dot(v, v) < size * size * 5)
        {
            float blink = max(saturate(abs(frac(time.y * .13 + k * .31) - .5) * 24), .06); put(c, col, length(v) - size * 1.16, .009); put(c, SPARK, oval(v, size * float2(.92, .92 * blink)), .006); lay(c, INK, in_(max(oval(v - float2(.012 * sin(q.t * .6), 0), size * float2(.22, .74)), oval(v, size * float2(.9, .9 * blink)))));
        }
        put(c, col, d * .9, .009); lay(c, lerp(col, PALE, .35), in_(max(abs(d + .035 + .006 * sin(p.x * 21 + k)) - .004, abs(frac(p.x * 2.3 + k * .4 + q.t * .03) - .5) - .17)));
    }
    return c;
}
// A record on worn paper, as on the first of his collections.
float4 vinyl(At q)
{
    float4 c = 0; float2 p = boil(q.p, .003); lay(c, GROUND, q.full * .96);
    float worn = noise(q.p * 3.1 + 9), speck = noise(q.p * 38); lay(c, INK, q.full * smoothstep(.98, 1.05, speck + .24 * worn + .16 * (1 - saturate(q.d * 2.4))) * .8);
    // Behind it the light turns the other way, and what it plays stands around it.
    [branch] if (q.full > .5)
    {
        float l = length(p), A = atan2(p.y, p.x) / TAU + .5, f = abs(frac(A * 14 - q.t * .10) - .5); lay(c, behind_(q, GROUND, SECOND, MAIN, 0), 1); lay(c, lerp(MAIN, SPARK, .35), .42 * smoothstep(.22, .28, f) * saturate(1.5 - l * .6)); lay(c, INK, .55 * smoothstep(1.02, 1.09, speck + .20 * worn));
        float n = 72, i = floor(A * n), v_ = level((uint)abs(fmod(i, 48) < 24 ? fmod(i, 48) : 47 - fmod(i, 48))), g = abs(frac(A * n) - .5) / n * TAU * l, high_ = .965 + .60 * v_ + .05 * hit.x; lay(c, lerp(SPARK, PALE, saturate((l - .95) * 2)), in_(max(g - .021, max(.965 - l, l - high_)))); glow(c, SPARK, .35 * v_ * exp(-abs(l - high_) * 9));
    }
    float side = p.x < 0 ? -1 : 1; float2 at = q.full > .5 ? float2(0, 0) : float2(side * (view.z - .10), .94); float R = (q.full > .5 ? .90 : .46) * (1 + .025 * hit.x), r = length(p - at) / R, a = atan2(p.y - at.y, p.x - at.x) + q.t * .55 * side;
    [branch] if (r < 1.12)
    {
        put(c, INK, (r - 1) * R, .0); lay(c, MAIN, in_((abs(r - 1.035) - .012) * R));
        // Grooves, quiet and loud ones, and the light that lies on them.
        float g = floor(r * 44), shine_ = pow(abs(cos((atan2(p.y - at.y, p.x - at.x) - .7))), 14) + .6 * pow(abs(cos((atan2(p.y - at.y, p.x - at.x) + .9))), 22), on = step(.36, r) * step(r, .965);
        float groove = smoothstep(.30, .12, abs(frac(r * 44) - .5)); lay(c, PALE, on * groove * (.07 + .34 * shine_ + .55 * sq(level((uint)(g * 7) % 24)) * step(.70, hash(float2(g, floor(a / TAU * 9 + 90) % 9)))));
        lay(c, MAIN, in_((r - .345) * R)); lay(c, PALE, in_((abs(r - .300) - .008) * R)); float n = floor(a / TAU * 12 + 24) % 12; lay(c, n % 2 ? SPARK : MAIN, in_((abs(r - .205) - .055) * R) * in_((abs(frac(a / TAU * 12 + 24) - .5) - .36) * .2));
        lay(c, GROUND, in_((r - .035) * R));
    }
    return c;
}
// The crowd, with its lights up.
float4 crowd(At q)
{
    float4 c = 0; float2 p = boil(q.p, .004); float b = 1 - p.y, much = lerp(.55, 1.1, q.full); lay(c, GROUND, q.full * .92);
    // The stage: a wall of light that plays, and beams over the heads.
    [branch] if (q.full > .5)
    {
        lay(c, behind_(q, GROUND, SECOND, MAIN, float2(0, -.1)), 1); float2 w = q.p - float2(0, -.16), h = float2(.96, .46); float d = max(abs(w.x) - h.x, abs(w.y) - h.y); glow(c, SPARK, .55 * exp(-max(d, 0) * 5) * (.35 + low.x + .5 * hit.x)); lay(c, INK, in_(d - .02)); float2 g = (w + h) / (2 * h) * float2(48, 23), f = abs(frac(g) - .5); float i = floor(g.x), v_ = level((uint)(i < 24 ? 23 - i : i - 24)), up = floor(g.y) / 22; float on = step(abs(up - .5) * 2, v_ * 1.05 + .04); lay(c, lerp(lerp(SECOND, GROUND, .5), lerp(MAIN, lerp(SPARK, PALE, .4), abs(up - .5) * 2), on), step(d, 0) * smoothstep(.44, .34, max(f.x, f.y)));
        [unroll] for (int m = 0; m < 6; m++) { float2 v = q.p - float2((m - 2.5) * .46, -1.05); float a = (atan2(v.x, v.y) - .75 * sin(q.t * (.7 + .1 * m) + m)) / .012; glow(c, m & 1 ? SPARK : PALE, exp(-a * a) * exp(-length(v) * .45) * (.25 + hit.x + .5 * band((uint)m % 5))); }
    }
    [unroll] for (int j = 0; j < 3; j++) { float2 v = q.p - float2((j - 1) * .62 * view.z, -1.08); float a = (atan2(v.x, v.y) - .42 * sin(q.t * .5 + j * 2.1)) / (.10 + .05 * band(j)); lay(c, j == 1 ? SPARK : MAIN, exp(-pow(abs(a), 3)) * exp(-length(v) * .55) * (.30 + .45 * low.x + .25 * hit.x) * lerp(.7 * smoothstep(-.30, -.95, q.p.y), 1, q.full)); }
    [loop] for (int k = 2; k >= 0; k--)
    {
        [branch] if (b > (.20 + .115 * k) * much + .16) continue;
        float wide = (.115 + .045 * (2 - k)) * lerp(.8, 1.15, q.full), x = p.x / wide + k * .37 + .5, n = floor(x); float4 r = hash4(float2(n, k + 130)); float2 v = float2((x - n - .5) * wide, b);
        float tall = (.09 + .115 * k + .05 * r.x) * much + .035 * band((uint)(r.y * 5)) + .03 * hit.x * step(.4, r.z); float R = wide * (.25 + .05 * r.w); float3 col = lerp(INK, SECOND, .22 * k);
        v.x += .012 * sin(q.t * 1.2 + r.x * 9);
        // One arm in three is up, with a light.
        float2 h = float2(v.x - wide * .30, b - tall - R * (1.7 + .5 * r.y)); float arm = max(abs(v.x - wide * .30) - wide * .07, b - tall - R * (1.5 + .5 * r.y)), up = step(.62, r.w);
        lay(c, SPARK, up * .55 * exp(-dot(h, h) / (wide * wide) * 7)); 
        float d = min(length(v - float2(0, tall)) - R, max(abs(v.x) - wide * (.34 + .12 * saturate((tall - b) * 9)), b - tall + R * 1.05)); d = lerp(d, min(d, arm), up); put(c, col, d, .007);
        lay(c, PALE, up * in_(max(abs(h.x) - wide * .10, abs(h.y) - wide * .16)));
    }
    return c;
}
// White gloves that reach for the song.
float4 hands(At q)
{
    float4 c = 0; float2 p = boil(q.p, .006); float fan = atan2(q.p.x, 1.5 - q.p.y) * 11; lay(c, frac(fan + q.t * .05) > .5 ? GROUND : lerp(GROUND, MAIN, .30), q.full * .94);
    float at = (p.x / view.z + 1) * 3.5 - .5; int first = (int)floor(at);
    [loop] for (int k = max(first, 0); k <= min(first + 1, 6); k++)
    {
        static const float3 all[7] = { float3(.62, .2, 1), float3(.95, .7, -1), float3(.48, .5, 1), float3(.80, .1, -1), float3(.55, .9, -1), float3(1.0, .4, 1), float3(.66, .6, -1) };
        float3 r = all[k]; float size = (.17 + .035 * r.y) * lerp(.72, 1.25, q.full), x = ((k + .5) / 3.5 - 1) * view.z, y = 1 - (.10 + .42 * r.x * lerp(.55, 1, q.full)) - .16 * band(k % 5) - .07 * hit.x;
        float2 f = turn(p - float2(x, y), .16 * sin(q.t * .9 + k * 1.7)) / size; f.x *= r.z; [branch] if (f.y < -1.75 || abs(f.x) > 1.3) continue;
        put(c, k % 2 ? MAIN : SECOND, max(abs(f.x) - .23 - .03 * f.y, -f.y - .02) * size, .009);
        float grab = .16 + .16 * hit.x, d = oval(f + float2(0, .46), float2(.40, .42)); [unroll] for (int j = 0; j < 4; j++) { float u = j - 1.5; d = min(d, seg(f, float2(u * .19, -.66), float2(u * (.34 - grab * .5), -1.30 + .09 * u * u + grab * .5)) - .125); }
        d = min(d, seg(f, float2(.26, -.36), float2(.72, -.66 - grab * .3)) - .13); put(c, PALE, d * size, .010); put(c, PALE, (max(abs(f.x) - .33, abs(f.y + .05) - .11) - .03) * size, .008);
        lay(c, INK, in_(max(min(min(abs(f.x), abs(f.x - .15)), abs(f.x + .15)) - .018, abs(f.y + .50) - .13) * size));
    }
    return c;
}
// Wax crayon, pressed too hard, and always somewhere else.
float4 scrawl(At q)
{
    float4 c = 0; lay(c, INK, q.full * .96); float seed = floor(time.y * 6) % 83, beat = floor(hit.w / 2); float2 p = boil(q.p, .016);
    float grain = .62 + .55 * noise(q.p * 90 + seed * 3); float3 all[4] = { SECOND, MAIN, SPARK, PALE };
    [unroll] for (int k = 0; k < 4; k++)
    {
        float n = 9 + 3 * k; float2 g = turn(p, .55 + k * .83 + .5 * hash(float2(beat, k))); float zig = abs(frac(g.x * n + .22 * sin(g.y * 5 + seed) + g.y * .7) - .5) / n;
        float some = noise(q.p * (1.5 + .3 * k) + float2(beat * 3.1 + k * 7, k * 5 - beat)) + .22 * band(k) + .12 * hit.x + lerp(.42 - q.d * 1.6, .02, q.full) - .10 * k * q.full;
        lay(c, all[k], in_((zig - .012 - .010 * band(k)) ) * smoothstep(.58, .66, some) * saturate(grain));
    }
    return c;
}
// A sky of torn paper, a lawn, and billboards that show nothing but the music.
float4 billboard(At q)
{
    float4 c = 0; float2 p = boil(q.p, .003); float b = 1 - p.y, much = lerp(.42, 1, q.full); lay(c, GROUND, q.full * .97);
    static const float4 sheet[6] = { float4(-.62, -.55, .62, .34), float4(.10, -.98, .80, .30), float4(.74, -.66, .52, .36), float4(-.98, .02, .34, .52), float4(.98, .10, .30, .60), float4(.02, -.30, .56, .30) };
    static const float4 rim[6] = { float4(-.86, -.98, .34, .15), float4(-.10, -1.05, .42, .13), float4(.80, -1.00, .40, .17), float4(-1.02, -.35, .10, .40), float4(1.02, -.20, .11, .46), float4(.40, -1.06, .30, .10) };
    [loop] for (int k = 0; k < 6; k++)
    {
        float4 r = q.full > .5 ? sheet[k] : rim[k]; float2 v = turn(p - float2(r.x * view.z, r.y - .012 * band(k % 5)), .30 * sin(k * 2.4 + 1) * lerp(.4, 1, q.full) + .012 * sin(q.t * .5 + k)); float2 e = abs(v) - r.zw * float2(view.z * .72, 1);
        [branch] if (max(e.x, e.y) > .10) continue;
        float d = max(e.x, e.y), rim_ = step(-.09, d); [branch] if (rim_ > 0) d += .075 * (noise(v * 4.2 + k * 7) - .5) + .016 * (noise(v * 27 + k) - .5);
        [branch] if (d > .05) continue;
        float3 col = k == 2 ? lerp(SPARK, PALE, .75 * smoothstep(.45, .7, noise(v * float2(3, 13) + 4))) : lerp(GROUND, k % 2 ? SECOND : PALE, .16 + .10 * k);
        lay(c, INK, .30 * smoothstep(.05, -.02, d - .012)); lay(c, PALE, in_(d)); [branch] if (rim_ > 0) d += .012 + .018 * noise(v * 11 + k * 3);
        lay(c, col, in_(d));
    }
    [unroll] for (int j = 1; j >= 0; j--)
    {
        float size = (j ? .62 : 1) * lerp(.50, 1, q.full), foot = .24 * much + (j ? .05 : 0) * much; float2 at = float2((j ? .70 : -.64) * view.z, 1 - foot - .74 * size), v = turn(p - at, (j ? .05 : -.04) + .012 * sin(q.t * .7 + j)) / size; v.y += .025 * hit.x;
        lay(c, INK, in_(max(abs(v.x) - .022, abs(v.y - .45) - .36) * size)); lay(c, PALE, in_(max(abs(v.x + .004) - .010, abs(v.y - .45) - .35) * size) * .8);
        float2 e = abs(v) - float2(.40, .20); float d = max(e.x, e.y) * size; put(c, PALE, d, .010);
        float x = (v.x + .37) / .74 * 12, n = floor(x), l = level((uint)clamp(n, 0, 11) * 2), up = (.165 - v.y) / .33;
        lay(c, ((uint)n) % 3 == 0 ? SPARK : ((uint)n) % 3 == 1 ? MAIN : SECOND, in_(d + .030 * size) * step(up, .06 + .94 * l) * smoothstep(.44, .36, abs(frac(x) - .5)));
        // Lamps below it, brighter on the beat.
        float u = frac((v.x + .40) / .20) - .5; lay(c, INK, in_(max(abs(u) * .20 - .008, abs(v.y - .225) - .03) * size) * step(abs(v.x), .40)); lay(c, SPARK, (.35 + .65 * hit.x) * exp(-(u * u * .04 + sq(v.y - .25)) * 900) * step(abs(v.x), .40));
    }
    float hill = (.26 + .03 * sin(p.x * 1.3 + .6)) * much + .012 * band(0), blade = .030 * much * abs(frac(p.x * 31 + .4 * noise(float2(p.x * 9, 3)) + .25 * sin(q.t + p.x * 3)) - .5), g = b - hill - blade;
    [branch] if (g < .02) { put(c, MAIN, g, .007); lay(c, lerp(MAIN, INK, .35), in_(g + .02) * smoothstep(.50, .72, noise(float2(p.x * 42 + b * 9, b * 15))) * .55); lay(c, lerp(MAIN, PALE, .5), in_(g + .02) * smoothstep(.62, .8, noise(float2(p.x * 3 + q.t * .08, b * 7))) * .6); }
    return c;
}
// A flower bed in the sun. The flowers open with the sound.
float4 garden(At q)
{
    float4 c = 0; float2 p = boil(q.p, .004); float b = 1 - p.y, much = lerp(.46, 1, q.full); lay(c, GROUND, q.full * .95);
    [branch] if (q.full > .01)
    {
        // Light that falls through leaves.
        float2 v = turn(q.p, .5); lay(c, SECOND, q.full * .50 * smoothstep(.50, .72, noise(q.p * 3.1 + float2(q.t * .05, 0)))); lay(c, SPARK, q.full * (.10 + .10 * low.x) * smoothstep(.55, .85, noise(float2(v.x * 3.4 + q.t * .06, v.y * .35))));
    }
    [loop] for (int k = 0; k < 3; k++)
    {
        float f = 3.1 + 1.25 * (2 - k), x = p.x * f + k * 5.7, n = floor(x), hedge = (.50 - .17 * k) * much;
        [branch] if (b > (.98 - .22 * k) * much + .12) continue;
        float d = b - hedge - .030 * much * sin(x * 2.1 + k) - .045 * much * noise(float2(x * 3.2, k * 5)); float3 leaf = lerp(GROUND, SECOND, .30 + .28 * k);
        put(c, leaf, d * .8, .007); lay(c, lerp(leaf, PALE, .22), in_(d + .02) * smoothstep(.60, .74, noise(float2(x * 3.6, b * 15 + k * 4))) * .8);
        float4 r = hash4(float2(n, k + 210)); [branch] if (r.w < .16) continue;
        float tall = hedge + (.10 + .25 * r.x) * much, sway = .05 * sin(q.t * .8 + n * 1.7 + k), rise = saturate((b - hedge * .6) / (tall - hedge * .6)); float2 v = float2(frac(x) - .5 - (r.y - .5) * .30 - sway * rise * rise, (b - tall) * f) / f;
        lay(c, INK, in_(max(abs(v.x) - .0075, max(v.y, hedge * .5 - b)))); lay(c, SECOND, in_(max(abs(v.x) - .0035, max(v.y, hedge * .5 - b))));
        float open = (.62 + .55 * band((uint)(r.y * 5)) + .14 * hit.x) * (.78 + .3 * r.z), R = min(.21 * open, .30) / f * 1.45, l = length(v), a = atan2(v.x, v.y) + .2 * sin(q.t * .5 + n); float3 col = r.z < .45 ? MAIN : r.z < .8 ? SPARK : PALE;
        [branch] if (l < R * 1.35) { put(c, col, l - R * (.86 + .15 * cos(a * 9)), .007); lay(c, lerp(col, INK, .28), in_(abs(l - R * .56 * (.9 + .16 * cos(a * 7 + 1))) - .003)); put(c, lerp(MAIN, INK, .45), l - R * .27, .004); }
    }
    // Butterflies.
    [unroll] for (int j = 0; j < 3; j++)
    {
        float2 v = q.p - float2(sin(q.t * (.16 + .03 * j) + j * 2.3) * view.z * .88, lerp(-.86, -.45, q.full) + .16 * sin(q.t * .7 + j * 4) - .10 * j); float2 w = turn(v, .4 * sin(q.t * .5 + j)); w.x = abs(w.x) / (.35 + .65 * abs(sin(q.t * 5 + j)));
        [branch] if (dot(v, v) < .02) { float d = min(oval(w - float2(.030, -.014), float2(.030, .026)), oval(w - float2(.022, .020), float2(.020, .020))); put(c, j == 1 ? PALE : SPARK, d, .006); lay(c, INK, in_(oval(float2(w.x * .5, w.y), float2(.004, .030)))); }
    }
    return c;
}
// ---- Machines, and what shines ----
// Clean instead of inked: metal, glass, vapour, and what they mirror. The five colours have the same parts as above.
float rim(At q, float deep) { return lerp(smoothstep(deep, deep * .25, q.d), 1, q.full); }
// What is too bright turns white and never into another colour.
float3 tame(float3 c) { float top = max(max(c.r, max(c.g, c.b)), 1); return lerp(c / top, 1, saturate((top - 1) * .45)); }
// What shining things mirror: light from above, a bright band at the horizon, dark ground below. `d` points up with y.
float3 sky(float3 d)
{
    float h = d.y + .10 * sin(d.x * 3 + time.x * .35);
    float3 c = lerp(lerp(MAIN, PALE, smoothstep(.02, .72, h)), lerp(SECOND, GROUND, smoothstep(0, -.75, h)), smoothstep(.05, -.05, h));
    return tame(c + SPARK * exp(-sq((h - .05) * 8)) * (.45 + .8 * low.x) + PALE * pow(saturate(dot(d, float3(.45, .74, -.5))), 36) * 1.1);
}
// A race car as they drive for a day and a night, low and closed, seen from the side.
float body(float u)
{
    float h = .098 + .046 * exp(-sq((u - .57) / .20)) + .138 * exp(-sq((u - .02) / .27)) + .062 * exp(-sq((u + .56) / .34));
    return lerp(h, .050, smoothstep(.76, 1, u)) * step(u, 1) * step(-.99, u);
}
float4 racer(At q)
{
    float4 c = 0; float t = q.t; float2 p = q.p; float road = lerp(.90, .72, q.full), big = lerp(.44, .98, q.full);
    [branch] if (q.full > .01)
    {
        float3 back = lerp(MAIN, PALE, smoothstep(.75, -.9, p.y) * .75 + .10 * low.x); back = lerp(back, SECOND, smoothstep(.30, .72, p.y)); lay(c, back, q.full);
    }
    // What rushes past.
    [unroll] for (int k = 0; k < 2; k++)
    {
        float row = floor(p.y * (16 + 14 * k)); float4 r = hash4(float2(row, k + 40)); float x = frac(p.x * (.10 + .10 * r.x) + t * (.35 + .5 * r.y) + r.z * 7);
        float s = smoothstep(0, .02, x) * smoothstep(.10 + .30 * r.w, 0, x) * step(.62 - .2 * low.x, r.x) * smoothstep(.5, .2, abs(frac(p.y * (16 + 14 * k)) - .5));
        lay(c, k ? PALE : SPARK, s * .55 * lerp(smoothstep(.55, .95, p.y), smoothstep(road + .1, road - .1, p.y) * .8 + .2, q.full));
    }
    [branch] if (p.y > road) lay(c, lerp(SECOND, GROUND, saturate((p.y - road) * 3)), lerp(.75, 1, q.full));
    float at_ = sin(time.y * .13) * lerp(view.z * .62, .16, q.full); p.y += .004 * sin(time.y * 31) * (.4 + low.x);
    // Below the wheels the wet road shows it once more, upside down.
    float up = road - p.y, wet = step(up, 0); float2 m = float2(p.x - at_ + wet * .012 * sin(p.y * 90 + t * 9), abs(up)) / big; float4 a = 0;
    [branch] if (abs(m.x) < 1.35 && m.y < .5)
    {
        float hw = .072, top = body(m.x), e = 1.4 * px() / big, d = max(m.y - top, .030 - m.y) * .75; d = max(d, hw * 1.16 - min(length(m - float2(.60, hw)), length(m - float2(-.60, hw))));
        float fin = max(max(m.x + .10, -.90 - m.x), max(m.y - .215 + .05 * (m.x + .5), .05 - m.y)) * .8, wing = max(abs(m.x + .90) - .085, abs(m.y - .235) - .010);
        lay(a, SECOND, saturate(.5 - fin / e)); lay(a, INK, saturate(.5 - wing / e));
        // White paint that mirrors the sky, a stripe, and dark glass.
        float bend = saturate(m.y / max(top, .02)); float3 paint = lerp(lerp(PALE * .62, MAIN, .25), PALE, smoothstep(.25, .85, bend)); paint = lerp(paint, sky(normalize(float3(m.x * 1.5 + t * .4, bend * 1.6 - .75, -.8))), .28);
        paint = lerp(paint, MAIN, smoothstep(.02, .01, abs(bend - .42 - .10 * m.x) - .07)); paint = lerp(paint, SPARK, step(abs(bend - .30 - .10 * m.x), .022));
        lay(a, paint, saturate(.5 - d / e));
        float glass = max(max(abs(m.x - .13) - .145 + (m.y - .15) * .7, .148 - m.y), m.y - top + .014); lay(a, lerp(INK, SPARK, .35 * smoothstep(.15, .24, m.y)), saturate(.5 - glass / e));
        [unroll] for (int j = -1; j < 2; j += 2)
        {
            float2 w = m - float2(.60 * j, hw); float l = length(w), an = atan2(w.y, w.x) + t * 9; lay(a, INK, saturate(.5 - (l - hw) / e));
            lay(a, lerp(SECOND, PALE, .35 + .5 * smoothstep(-.2, .6, cos(an * 5))), saturate(.5 - (l - hw * .66) / e)); lay(a, SPARK, saturate(.5 - (abs(l - hw * .70) - .004) / e));
        }
        lay(a, PALE, saturate(.5 - oval(m - float2(.85, .084), float2(.045, .012)) / e)); lay(a, SPARK, saturate(.5 - (abs(m.x + .955) + abs(m.y - .11) - .022) / e));
    }
    c = lerp(c, c * (1 - a.a) + a, wet > .5 ? .42 * saturate(1 - abs(up) * 3 / big) : 1);
    // The lights reach ahead, and behind it burns what it runs on.
    float2 b = float2(p.x - at_, road - p.y) / big - float2(.88, .085); glow(c, PALE, step(0, b.x) * exp(-sq(b.y / (.02 + b.x * .16))) * exp(-b.x * 1.9) * .55);
    b = float2(-1.0 - (p.x - at_) / big, (road - p.y) / big - .07); float long = .10 + .45 * hit.x + .22 * low.x; glow(c, lerp(PALE, SPARK, saturate(b.x / long * 1.6)), step(0, b.x) * exp(-sq(b.y / (.030 * (1 - .6 * saturate(b.x / long))))) * smoothstep(long, 0, b.x) * 1.2);
    return c;
}
// Nitrous let off: white jets that burst with the beat.
float4 purge(At q)
{
    float4 c = 0; float t = q.t; lay(c, lerp(MAIN, SECOND, saturate(.35 + .5 * q.p.y)), q.full); lay(c, PALE, q.full * .35 * exp(-dot(q.p, q.p) * 1.1));
    // What was blown off hangs in the air, lit from behind, and streams away with the bass.
    [branch] if (q.full > .01) { lay(c, behind_(q, SECOND, MAIN, lerp(SPARK, PALE, .5), 0), q.full * .75); float s = streaks(q.p, .22, -t * .55 - .3 * low.x, 34); lay(c, SPARK, q.full * saturate(s) * .45); float2 g = q.p * 1.5 + float2(0, t * .35); float a = noise(g + 1.7 * noise(g * 1.6 - t * .2)), b = noise(g * 3.6 + a * 2.6 - t * .3), f = a * .62 + b * .38; lay(c, lerp(SECOND, MAIN, saturate(f * 1.9 - .45)), q.full * .70 * smoothstep(.40, .78, f + .10 * hit.x)); }
    [unroll] for (int k = 0; k < 3; k++)
    {
        float2 from = k == 0 ? float2(view.z + .02, .86) : k == 1 ? float2(view.z * .42, 1.03) : float2(view.z + .02, -.62), to = normalize(k == 0 ? float2(-1, -.42) : k == 1 ? float2(.10, -1) : float2(-1, .36));
        float2 v = float2(abs(q.p.x), q.p.y) - from; float s = q.p.x < 0 ? 17 : 0, x = dot(v, to), y = v.x * to.y - v.y * to.x; float push = saturate(.30 + .55 * band(k) + .75 * hit.x), long = lerp(.62, 1.45, q.full) * push;
        [branch] if (x > -.02 && x < long * 1.4 && abs(y) < .06 + x * .75)
        {
            float2 n = float2(x * 5 - t * 7, y * 7 / (.35 + x)) + s + k * 9; float f = .55 * noise(n) + .30 * noise(n * 2.1 + 5) + .15 * noise(n * 4.3 - t);
            float wide = .025 + .30 * x, d = saturate((1 - abs(y) / wide) * 1.5 + (f - .5) * 1.7) * smoothstep(long * 1.35, long * .3, x + (f - .5) * .35);
            lay(c, lerp(SPARK, PALE, saturate(d * 1.1 + .15 - .35 * y / wide)), d * .94); glow(c, SPARK, .35 * exp(-sq(y / (.02 + .05 * x))) * exp(-x * 5) * push);
        }
        lay(c, INK, in_(max(abs(y) - .026, max(-x - .06, x - .035)))); lay(c, PALE, in_(max(abs(y + .012) - .004, max(-x - .06, x - .03))));
    }
    return c;
}
// The laboratory: something glows in the glass, sways, and bubbles.
float4 flask(At q)
{
    float4 c = 0; float b = 1 - q.p.y, x = q.p.x, t = q.t; lay(c, lerp(PALE, MAIN, saturate(.25 + .42 * b)), q.full);
    [unroll] for (int k = 2; k >= 0; k--)
    {
        float top = (.085 + .080 * k) * lerp(1, 2.9, q.full) + (.014 + .055 * band(k)) * (sin(x * (1.6 + .5 * k) + t * (.5 + .12 * k) * (k % 2 ? 1 : -1) + k * 2) + .4 * sin(x * 4.1 - t * .8 + k)), d = b - top;
        lay(c, lerp(k == 0 ? SECOND : k == 1 ? MAIN : SPARK, PALE, .55 * exp(d * lerp(26, 11, q.full))), in_(d) * (.88 - .16 * k)); lay(c, PALE, in_(abs(d) - .003));
    }
    [unroll] for (int j = 0; j < 3; j++)
    {
        float z = 3.0 + 1.5 * j; float2 g = float2(x, q.p.y) * z; g.y += t * (.26 + .12 * j); g.x += hash(float2(floor(g.y), j + 60)) * 7; float4 r = hash4(floor(g) + j * 23.0);
        float2 v = frac(g) - .5 - (r.xy - .5) * float2(.4, .5); v.x += .06 * sin(t * 1.3 + r.z * 9); float R = lerp(.08, .24, r.z * r.z) * (1 + .22 * hit.x * band(j)), l = length(v), d = (l - R) / z;
        float on = step(.45, r.w) * lerp(smoothstep(.40, .10, q.d), 1, q.full) * saturate(1.7 - b * lerp(1.2, .85, q.full)), edge = smoothstep(.55, 1, l / R);
        lay(c, lerp(SPARK, PALE, edge), in_(d) * (.16 + .55 * edge) * on); lay(c, PALE, in_((length(v - float2(-.36, -.40) * R) - R * .17) / z) * on);
    }
    return c;
}
// Lamps of a tunnel that run past, and the wet floor that has them all again.
float4 lamps(At q)
{
    float4 c = 0; float2 p = q.p + .05 * q.full * float2(sin(q.t * .3), 0); float wet = step(.0, p.y) * step(.40, p.y / (abs(p.x) + .05)); float here = rim(q, .46);
    lay(c, lerp(GROUND, SECOND, saturate(length(p) * .8)), q.full); float2 a = float2(abs(p.x), p.y); [branch] if (wet > .5) { a.y = -a.y * 1.05; a.x += .03 * sin(24 / a.y + q.t * 3) * a.y; }
    [unroll] for (int k = 0; k < 3; k++)
    {
        float2 n = normalize(float2(1, k == 0 ? -1.05 : k == 1 ? -.42 : .06)); float off = abs(a.x * n.y - a.y * n.x), x = dot(a, n), z = 1.1 / max(x, .04) + q.t * .85 + k * .5, f = frac(z), i = floor(z);
        float on = smoothstep(0, .06, f) * smoothstep(.52, .44, f) * step(.05, x) * (.55 + .7 * level((uint)(abs(i) * 5) % 24)) * here * (wet > .5 ? .45 : 1), w = .010 + .034 * x; float3 col = k == 1 ? SPARK : MAIN;
        glow(c, col, on * .50 * exp(-off / (w * 2.4))); lay(c, PALE, on * smoothstep(w, w * .55, off));
    }
    glow(c, PALE, q.full * .35 * exp(-dot(p, p) * 9) * (.6 + .7 * low.x));
    return c;
}
// A car on the road from behind or from the front, a wide one; it stands on y = 1, and `e` is how large a dot is.
void car(inout float4 c, float2 u, float e, bool rear, float seen)
{
    [branch] if (abs(u.x) > .5 || u.y < .4 || u.y > 1.15) return;
    float3 paint = rear ? MAIN : SPARK; float x = abs(u.x), low_ = saturate(.5 - (length(max(float2(x - .25, abs(u.y - .84) - .055), 0)) - .055) / e), side = lerp(.155, .245, saturate((u.y - .57) / .19)), top = saturate(.5 - max(x - side, abs(u.y - .665) - .095) / e);
    lay(c, INK, seen * .62 * smoothstep(1.15, .7, length((u - float2(0, 1)) / float2(.42, .075)))); lay(c, INK, seen * saturate(.5 - max(abs(x - .225) - .058, abs(u.y - .945) - .055) / e));
    lay(c, lerp(paint, SECOND, .45), seen * top); lay(c, lerp(INK, PALE, .55 * smoothstep(.80, .58, u.y + .25 * u.x)), seen * saturate(.5 - max(x - side + .030, abs(u.y - .672) - .062) / e));
    // The sky lies on what faces up, the road darkens what is below.
    lay(c, lerp(lerp(PALE, paint, smoothstep(.73, .80, u.y)), SECOND, .8 * smoothstep(.82, .94, u.y)), seen * low_); lay(c, INK, seen * saturate(.5 - max(x - .15, abs(u.y - .895) - .020) / e));
    [branch] if (rear) { lay(c, INK, seen * saturate(.5 - max(x - .275, abs(u.y - .655) - .013) / e)); lay(c, INK, seen * saturate(.5 - max(abs(x - .20) - .010, abs(u.y - .70) - .045) / e)); lay(c, SPARK, seen * saturate(.5 - max(x - .22, abs(u.y - .835) - .008) / e)); }
}
// A road at dusk: lines rush by, lights come and go, and the sun stands large behind it.
float4 road(At q)
{
    float4 c = 0; float2 p = q.p; float h = lerp(.66, .16, q.full), t = q.t;
    [branch] if (p.y < h)
    {
        [branch] if (q.full < .01) return 0;
        float u = (h - p.y); float3 s = lerp(PALE, MAIN, smoothstep(.0, .75, u)); s = lerp(s, SECOND, smoothstep(.6, 1.3, u)); float d = length(p - float2(0, h - .30)) - .60 * (1 + .05 * low.x);
        float cut = smoothstep(.02, 0, frac(u * 9 - t * .15) - .10 - .42 * saturate(1 - u * 1.3)); s = lerp(s, lerp(SPARK, PALE, saturate(u * 1.1)), in_(d) * (1 - cut)); s += SPARK * .35 * exp(-max(d, 0) * 5) * (.5 + low.x);
        float2 hill = jag(p.x * 2.3 + 40, 3); s = lerp(s, lerp(SECOND, GROUND, .45), in_(u - .05 - .20 * hill.x * smoothstep(.15, 1.2, abs(p.x)))); lay(c, s, q.full); return c;
    }
    float s = (p.y - h) + .012, z = .20 / s, x = p.x / (s * 2.5), run = z * 2.0 + t * 2.6; lay(c, lerp(lerp(MAIN, SECOND, saturate(s * 4)), GROUND, saturate(s * 1.3)), lerp(smoothstep(0, .06, p.y - h) * .82, 1, q.full));
    // It is wet, so the light lies on it.
    c.rgb += lerp(SPARK, PALE, .4) * .40 * exp(-sq(p.x * 1.5)) * exp(-s * 2.2) * (.55 + .45 * noise(float2(x * 6, z * 9 + t * 6))) * c.a;
    float e = 1.5 * px() / (s * 2.5); lay(c, PALE, smoothstep(e, -e, abs(abs(x) - 1) - .022)); lay(c, PALE, smoothstep(e, -e, abs(abs(x) - .33) - .015) * step(frac(run), .45));
    lay(c, frac(run * .5) < .5 ? SPARK : PALE, smoothstep(e, -e, abs(abs(x) - 1.10) - .045));
    // One drives ahead all the time and sways with the road.
    [branch] if (q.full > .5)
    {
        float sz = .50 + .03 * sin(t * .31); float2 v = float2(p.x - .16 * sin(t * .23) - .006 * sin(t * 7) * low.x, p.y - h + .003 * sin(t * 23) * low.x); car(c, v / sz, 1.3 * px() / sz, true, 1);
        v = float2(abs(v.x) - sz * .20, v.y - sz * .80); glow(c, SPARK, (.9 * exp(-length(v) / (sz * .06)) + .30 * exp(-abs(v.x) / (sz * .05)) * exp(-max(v.y - sz * .2, 0) * 6) * step(sz * .2, v.y)) * (.45 + .5 * low.x + .7 * hit.x));
    }
    [unroll] for (int k = 0; k < 4; k++)
    {
        float side = k % 2 ? 1 : -1, life = frac(t * (side > 0 ? .11 : .23) * (1 + .13 * k) + k * .27); float at_ = side > 0 ? 1 - life : life; float sz = .03 + .9 * at_ * at_ * lerp(at_, 1, .55 * q.full); float2 v = float2(p.x - side * sz * 2.5 * (k < 2 ? .16 : .66), p.y - h - sz * .86);
        car(c, float2(v.x, p.y - h) / sz, 1.3 * px() / sz, side > 0, smoothstep(.02, .06, sz) * smoothstep(1, .97, life));
        float w = sz * .20; v.x = abs(v.x) - w; float3 col = side > 0 ? SPARK : PALE; glow(c, col, (.9 * exp(-length(v) / (sz * .07 + .004)) + .35 * exp(-abs(v.x) / (sz * .05 + .003)) * exp(-max(v.y, 0) * 7) * step(0, v.y)) * (.6 + .6 * band(k)));
    }
    return c;
}
// How fast the engine turns.
float4 dial(At q)
{
    float4 c = 0; float r, a, v = saturate(.16 + .44 * low.x + .16 * low.y + .34 * hit.x), t = q.t;
    [branch] if (q.full > .5) { lay(c, lerp(MAIN, PALE, saturate(.70 - .55 * length(q.p))), q.full); float S = streaks(q.p, 0, -t * (.35 + .5 * v), 60); lay(c, behind_(q, SECOND, MAIN, lerp(SPARK, PALE, .35), 0), .85); lay(c, PALE, saturate(S * .65)); lay(c, GROUND, .93 * in_(length(q.p) - .97));
        // On its face the song itself, and light that comes off the arc.
        float L = length(q.p); lay(c, lerp(SECOND, MAIN, .4), .75 * in_(L - .97) * smoothstep(.35, 1.0, L)); float2 w = q.p - float2(0, .06), g2 = float2((w.x + .42) / .84 * 24, 0); float V = level((uint)clamp(g2.x < 12 ? 23 - g2.x * 2 : g2.x * 2 - 24, 0, 23)); lay(c, lerp(SPARK, PALE, abs(w.y) * 4), step(abs(w.x), .42) * smoothstep(.40, .32, abs(frac(g2.x) - .5)) * in_(abs(w.y) - .008 - .24 * V)); r = .90 - length(q.p); a = abs(atan2(q.p.x, q.p.y)) / (TAU * .5); a = q.p.x < 0 ? .5 - .5 * a : .5 + .5 * a; a = frac(a + .5); a = (a < .5 ? a + .5 : a - .5); a = atan2(q.p.x, -q.p.y) / TAU + .5; }
    else { r = q.d; a = abs(atan2(q.p.x, q.p.y)) / (TAU * .5); a = .10 + .80 * a; }
    float x = saturate((a - .10) / .80), n = 60, i = floor(x * n), f = abs(frac(x * n) - .5), big = step(fmod(i, 5), .5), inside = step(.10, a) * step(a, .90), red = step(.80, i / n), lit = step(i / n, v);
    float long = lerp(.075, .15, q.full) * (.55 + .45 * big); float3 col = red > .5 ? SPARK : lerp(MAIN, PALE, i / n);
    float tick = inside * smoothstep(.34, .24, f) * in_(max(.018 - r, r - .018 - long)); lay(c, lerp(SECOND, col, lit), tick * lerp(.35, 1, lit)); glow(c, col, inside * lit * .34 * exp(-abs(r - .05) * 16) * smoothstep(.5, .1, f));
    // The needle, its glow, and the arc that says where it has been.
    float off = (x - v) * TAU * .4 * (q.full > .5 ? 2 * (.90 - r) : 1.6); glow(c, SPARK, inside * .9 * exp(-abs(off) * 26) * smoothstep(lerp(.22, .52, q.full), 0, r) * step(0, r)); lay(c, PALE, inside * in_(abs(off) - .006) * step(0, r) * step(r, lerp(.17, .50, q.full)));
    lay(c, lerp(MAIN, SPARK, x), inside * step(x, v) * in_(abs(r - lerp(.125, .215, q.full)) - .006)); [branch] if (q.full > .5) lay(c, PALE, in_(abs(length(q.p) - .97) - .008));
    return c;
}
// Pistons in their cylinders, polished, one for every part of the sound.
float4 pistons(At q)
{
    float4 c = 0; float side = q.p.y < 0 ? 1 : 0, b = 1 - abs(q.p.y), wide = lerp(.150, .205, q.full), x = q.p.x / wide + .5 * side, n = floor(x), u = (frac(x) - .5) * 2; uint k = (uint)abs(n * 3 + (n < 0 ? 1 : 0) + side * 5) % 24;
    lay(c, lerp(MAIN, SECOND, saturate(abs(q.p.y) * .9)), q.full); lay(c, PALE, q.full * .30 * exp(-sq(q.p.y * 2.2)));
    float most = lerp(.30, .80, q.full); [branch] if (b > most + .10) return c;
    float up = (.05 + .55 * level(k) + .16 * hit.x * step(.5, frac(n * .5) * 2)) * most * 1.1, e = px() / wide * 2, round_x = sqrt(saturate(1 - u * u * 1.35)); float here = lerp(.96, 1, q.full);
    // Metal is bright where it is turned to the light, and has the horizon in it.
    float3 n3 = normalize(float3(u * 1.1, .25, -round_x)), m = reflect(float3(0, 0, 1), n3); float3 steel = lerp(sky(float3(m.x, m.y * .7 + .35 * (.5 - abs(u)), m.z)), PALE * .8, .25);
    float head = .10 * lerp(1, 1.6, q.full); lay(c, steel * .55, here * smoothstep(e, -e, abs(u) - .20) * step(b, up)); lay(c, INK, here * smoothstep(e, -e, abs(u) - .86) * in_(abs(b - up - head * .5) - head * .5 - .006));
    lay(c, steel, here * smoothstep(e, -e, abs(u) - .80) * in_(abs(b - up - head * .5) - head * .5)); lay(c, INK, .8 * step(abs(u), .80) * in_(abs(abs(b - up - head * .55) - head * .16) - .004));
    // What burns above it.
    float d = b - up - head; glow(c, lerp(SPARK, PALE, exp(-max(d, 0) * 22)), step(0, d) * exp(-d * lerp(24, 9, q.full)) * smoothstep(.95, .3, abs(u)) * (.10 + 1.1 * sq(level(k)) + .4 * hit.x));
    lay(c, PALE, .55 * here * smoothstep(e * 1.5, 0, abs(abs(u) - .93) - .02) * step(b, most) * smoothstep(most, most * .5, b));
    return c;
}
// Flames from the exhaust, blue-hot, with the knots that stand in them.
float4 exhaust(At q)
{
    float4 c = 0; float t = q.t, side = abs(q.p.y) , s = q.p.x < 0 ? 5 : 0; lay(c, lerp(SECOND, MAIN, .10 + .55 * sq(q.p.x / view.z)), q.full);
    // The air shakes with the heat, and everything flies past.
    [branch] if (q.full > .01)
    {
        float2 p = q.p; p.y += .020 * sin(p.x * 13 - t * 9) * (.4 + low.x) + .012 * sin(p.x * 29 + t * 13); lay(c, behind_(q, GROUND, SECOND, MAIN, 0), q.full); [unroll] for (int j = 0; j < 2; j++) { float n = 26 + 18 * j, i = floor(p.y * n), h = hash(float2(i, j + 9)), way = frac(abs(p.x) * .42 - t * (.55 + .8 * h) + h * 9); glow(c, h > .55 ? SPARK : PALE, q.full * step(.35, hash(float2(i, j + 31))) * smoothstep(.42, .20, abs(frac(p.y * n) - .5)) * smoothstep(0, .05, way) * smoothstep(.5, .05, way) * (.18 + .75 * sq(level((uint)(h * 24))))); }
        float2 g = float2(abs(p.x) * 30, p.y); float V = level((uint)min(g.x, 23)); lay(c, lerp(PALE, SPARK, saturate(abs(p.y) * 3)), q.full * step(g.x, 24) * in_((abs(frac(g.x) - .5) - .32) / 30) * in_(abs(p.y) - .008 - .40 * V));
    }
    [unroll] for (int k = 0; k < 2; k++)
    {
        float y0 = k ? .34 : lerp(.84, .78, q.full); [branch] if (q.full < .5 && k) continue;
        float x = view.z - .02 - abs(q.p.x), y = side - y0, push = saturate(.25 + .50 * band(k * 2) + .65 * hit.x), long = lerp(.95, 1.60, q.full) * push + .08, u = x / long;
        float w = lerp(.065, .150, q.full) * (1 - .75 * saturate(u)) * (1 + .5 * (noise(float2(x * 9 - t * 13, s + k * 3 + (q.p.y < 0 ? 8 : 0))) - .5)), j = noise(float2(x * 16 - t * 22, y * 26 + s));
        float f = smoothstep(1.05, .75, abs(y) / w + (j - .5) * .7 * saturate(u * 2)) * smoothstep(1, .72, u + (j - .5) * .25) * step(0, x); float core = exp(-sq(y / (w * .42))) * smoothstep(.9, 0, u), knots = pow(.5 + .5 * cos(x * lerp(46, 27, q.full) / (1 + push)), 3) * exp(-u * 2.2) * core;
        glow(c, MAIN, .55 * exp(-abs(y) * 13) * smoothstep(1.25, 0, u) * step(0, x) * push); lay(c, lerp(MAIN, SPARK, saturate(u * 1.5 - .15)), f * .95); lay(c, PALE, saturate(core * .75 + knots) * f);
        float pipe = lerp(.085, .170, q.full); lay(c, INK, in_(max(abs(y) - pipe, x - .030))); lay(c, PALE, in_(max(abs(abs(y) - pipe + .013) - .006, x - .030)));
    }
    // Sparks that fly off.
    float2 g = float2(abs(q.p.x) * 7 + t * 5, q.p.y * 9 + s); float4 r = hash4(floor(g)); float2 v = (frac(g) - .5 - (r.xy - .5) * .6) / float2(7, 9); lay(c, SPARK, step(.80 - .25 * hit.x, r.z) * in_(max(abs(v.x) - .018 * r.w, abs(v.y) - .0025)) * rim(q, .42));
    return c;
}
// Lights that say when to shift: they run in from both ends as the engine turns faster.
float4 shift_(At q)
{
    float4 c = 0; float n = lerp(.078, .118, q.full), rows = lerp(2, 9, q.full); float2 g = float2(abs(q.p.x), q.full > .5 ? q.p.y + rows * .5 * n : 1 - .018 - abs(q.p.y)) / n, i = floor(g), v = (frac(g) - .5) * n; float u = saturate((i.x + .5) * n / view.z);
    lay(c, lerp(PALE, MAIN, saturate(.12 + .85 * length(q.p / float2(view.z, 1)))), q.full);
    // The road rushes by above and below, brighter the harder it pulls.
    [branch] if (q.full > .01) { float y = abs(q.p.y), z = .55 / max(y - .30, .02), x = q.p.x * z; lay(c, lerp(lerp(PALE, SPARK, .3), lerp(MAIN, SECOND, .5), saturate((y - .45) * 1.5)), q.full); float2 g2 = float2(x * 1.6, z * 1.4 + q.t * 1.9); float line_ = abs(frac(g2.x) - .5), dash = frac(g2.y); float h = hash(float2(floor(g2.x), floor(g2.y))); lay(c, h > .5 ? PALE : SPARK, q.full * smoothstep(.40, .47, line_) * step(dash, .62) * exp(-z * .22) * (.45 + .9 * low.x)); lay(c, h > .6 ? SPARK : SECOND, q.full * step(line_, .30) * step(.66, h) * step(abs(dash - .4), .22) * exp(-z * .20) * (.35 + .9 * sq(level((uint)(h * 71) % 24)))); }
    float board = step(0, g.y) * step(i.y, rows - 1); [branch] if (board < .5) { glow(c, SPARK, .30 * exp(-abs(abs(q.p.y) - rows * .5 * n) * 6) * (low.x + hit.x) * q.full); return c; }
    lay(c, INK, board * lerp(.80, 1, q.full)); float far = abs(i.y - (rows - 1) * .5) / (rows * .5), rev = .14 + .52 * low.x + .16 * low.y + .32 * hit.x;
    float lit = q.full > .5 ? step(far, level((uint)(u * 22)) * 1.05 + .06) : step(1 - u, rev), d = length(v) - n * .35; float3 col = q.full > .5 ? lerp(lerp(PALE, SPARK, saturate(far * 2)), MAIN, saturate(far * 2 - .9)) : lerp(SPARK, MAIN, saturate(u * 1.5 - .3)); col = lerp(col, PALE, hit.x * hit.x * (1 - u) * .8);
    lay(c, lerp(INK, col, lerp(.20, 1, lit)), in_(d)); glow(c, col, lit * .55 * exp(-max(d, 0) * 5 / n) * board); lay(c, PALE, lit * .75 * smoothstep(n * .22, 0, length(v + n * .09)));
    return c;
}
// The wheel of a turbine, hot where the air leaves it.
float4 turbo(At q)
{
    float4 c = 0; float R = lerp(.44, .90, q.full), t = q.t; float2 v = q.full > .5 ? q.p : float2(view.z - .015 - abs(q.p.x), .985 - abs(q.p.y)); float l = length(v) / R, a = atan2(v.y, v.x) / TAU, e = 1.5 * px() / R;
    lay(c, lerp(PALE, MAIN, saturate(length(q.p) * .62)), q.full);
    // It draws the air in.
    [branch] if (q.full > .01) { lay(c, behind_(q, SECOND, MAIN, lerp(SPARK, PALE, .4), 0), q.full * .9); float s = streaks(q.p, 1.35, t * (.40 + .3 * low.x), 42); lay(c, PALE, q.full * saturate(s * .80) * smoothstep(.85, 1.1, length(q.p))); lay(c, SPARK, q.full * .7 * saturate(streaks(q.p, 1.35, t * .27 + 4, 23)) * smoothstep(.85, 1.1, length(q.p))); }
    glow(c, SPARK, lerp(.55, .40, q.full) * exp(-abs(l - 1.02) * lerp(9, 5, q.full)) * (.25 + low.x + .5 * hit.x)); [branch] if (l > 1.16) return c;
    lay(c, lerp(PALE, MAIN, saturate(.5 + .5 * sin(a * TAU * 2 + 1.1))), smoothstep(e, -e, l - 1.10) * lerp(.95, 1, q.full)); lay(c, INK, smoothstep(e, -e, l - 1.02));
    float N = 11, w = a * N + pow(max(l, .001), 1.5) * 1.15 - t * 2.4, f = frac(w), edge = N * e / max(l * TAU, .3); float blade = smoothstep(0, edge * 4, f) * smoothstep(.80, .80 - edge * 4, f) * smoothstep(e, -e, l - .985) * step(.20, l);
    float3 steel = lerp(lerp(SECOND, MAIN, f * 1.2), PALE, smoothstep(.35, .78, f)); steel = lerp(steel, lerp(SPARK, PALE, .25 * f), smoothstep(1.02 - .30 * low.x - .30 * hit.x, 1.10 - .22 * low.x - .2 * hit.x, l + .10 * f)); lay(c, steel, blade);
    glow(c, SPARK, blade * pow(f, 6) * .7 * (.3 + hit.x)); float hub = l - .235; lay(c, INK, smoothstep(e, -e, hub - .02)); float3 cone = lerp(PALE, MAIN, saturate(l * 4.2 * (.6 + .4 * sin(a * TAU + .8)))); lay(c, cone, smoothstep(e, -e, hub));
    lay(c, SPARK, smoothstep(e, -e, hub) * smoothstep(.10, .06, abs(frac(a - t * 2.4 / N + l * 3.2) - .5) * l * 4) * step(.03, l)); return c;
}
// A race seen from above: a track, and lights that go around it.
float4 circuit(At q)
{
    float4 c = 0; float a = q.a, t = q.t, s, wide = lerp(.040, .070, q.full);
    [branch] if (q.full > .5) { float2 p = q.p / float2(view.z * .52, .56); a = atan2(p.y, p.x) / TAU + .5; float A = a * TAU; s = (length(p) - (1.18 + .24 * sin(A * 3 + .7) + .13 * sin(A * 5 + 2.1) + .05 * low.x)) * .52; lay(c, lerp(PALE, MAIN, saturate(.25 + .55 * length(q.p) + .18 * step(.5, frac((q.p.x + q.p.y) * 2.2 + t * .05)))), 1);
        // The land around it, as a map draws it, with a light at every seat.
        float n1 = noise(q.p * 1.5 + 4), h = (n1 + .30 * noise(q.p * 3.7 + 1)) * 9 - t * .22, u = abs(frac(h) - .5) / max(fwidth(h), 1e-4) * px() * .9; lay(c, behind_(q, SECOND, MAIN, lerp(SPARK, PALE, .4), 0), .72); lay(c, lerp(MAIN, SECOND, frac(floor(h) * .37)), .40); lay(c, PALE, .55 * in_(u - .0016) * (.5 + .5 * low.x)); float2 g = q.p * 17; float4 r4 = hash4(floor(g) + 7); lay(c, r4.y > .5 ? PALE : SPARK, step(.70, r4.x) * step(.10, abs(s) - wide) * in_((length(frac(g) - .5) - .26) / 17) * saturate(.15 + 1.4 * level((uint)(r4.z * 24)))); }
    else { float A = a * TAU; s = q.d - (.125 + .035 * sin(A * 6 + .7) + .018 * sin(A * 10 + 2.1)); }
    float e = 1.4 * px(), n = lerp(150, 120, q.full), kerb = abs(abs(s) - wide - .010) - .009; lay(c, INK, q.full * .25 * smoothstep(.05, 0, abs(s + .02) - wide)); lay(c, frac(a * n * .5) < .5 ? SPARK : PALE, smoothstep(e, -e, kerb)); lay(c, lerp(GROUND, SECOND, .30), smoothstep(e, -e, abs(s) - wide)); lay(c, PALE, .8 * smoothstep(e, -e, abs(s) - .0035) * step(frac(a * n * .5), .5));
    [unroll] for (int k = 0; k < 6; k++)
    {
        float at_ = frac(t * (.050 + .006 * k) + k * .19 + .012 * sin(t * .7 + k * 2)), back = frac(at_ - a), off = s - wide * .5 * sin(k * 2.4 + t * .5); float3 col = k % 3 == 0 ? SPARK : k % 3 == 1 ? PALE : MAIN; float len = .05 + .07 * band(k % 5) + .05 * hit.x;
        glow(c, col, exp(-back / len * 2.2) * step(back, .5) * exp(-sq(off / (wide * .34))) * 1.2); float ahead = min(back, 1 - back) * lerp(5.6, 3.4, q.full); float r = length(float2(ahead, off)); glow(c, col, (.55 + .6 * hit.x) * exp(-r / (wide * .55))); lay(c, PALE, smoothstep(wide * .26, wide * .16, r));
    }
    return c;
}
// Behind a wet windscreen: the lights of a city, out of focus, and drops that each hold all of them.
float3 street(float2 p, float t)
{
    float3 c = lerp(lerp(MAIN, SECOND, saturate(p.y * .5 + .5)), PALE, .55 * exp(-sq(p.y * 1.5 - .1)));
    [unroll] for (int k = 0; k < 3; k++) { float z = 1.5 + .8 * k; float2 g = p * z + float2(t * (.05 + .05 * k), k * 3.7); float4 r = hash4(floor(g) + k * 19.0); float2 v = frac(g) - .5 - (r.xy - .5) * .45; float R = .18 + .15 * r.z, l = length(v) / R; float3 col = r.w < .4 ? SPARK : r.w < .7 ? PALE : MAIN; c = lerp(c, col, smoothstep(1, .90, l) * (.32 + .30 * l) * step(.25, r.x) * (.55 + .8 * band(k + 1))); }
    return c;
}
float4 wipers(At q)
{
    float4 c = 0; float t = q.t, here = rim(q, .50), shown = lerp(.55, 1, q.full) * here; float2 p = q.p; float2 piv = float2(0, 1.35); float dry = 0; [branch] if (q.full < .01 && here < .004) return c;
    float swing = sin(t * .75) * 1.05; [branch] if (q.full > .5) { float2 w = p - piv; float an = atan2(w.x, -w.y), l = length(w), go = cos(t * .75) > 0 ? 1 : -1, behind = (swing - an) * go; dry = step(.35, l) * step(l, 2.25) * step(0, behind) * exp(-behind * 2.2) * step(abs(an), 1.05); }
    float2 bend_ = 0; float edge = 0;
    [unroll] for (int k = 0; k < 2; k++)
    {
        float z = k ? 9 : 4.6; float2 g = p * z; float col_ = floor(g.x); g.y -= t * (k ? .05 : .34) * (.4 + hash(float2(col_, k + 5))) ; float4 r = hash4(floor(g) + k * 41.0); float2 v = frac(g) - .5 - (r.xy - .5) * .5; v.y *= .82; float R = (.10 + .22 * r.z) * (1 + .14 * hit.x) * step(k ? .45 : .35, r.w) * (1 - .92 * dry), l = length(v) / max(R, .001);
        [branch] if (l < 1.15 && R > .02) { float s = smoothstep(1, .88, l); bend_ = lerp(bend_, -v / R * .75, s); edge = max(edge * (1 - s), s * smoothstep(.45, 1, l)); c.a = max(c.a, s); }
    }
    float drop = c.a; c = 0; float3 col = street(p * float2(.9, 1) + bend_, t); col = lerp(col, INK, edge * .42 * drop); col += PALE * drop * .55 * smoothstep(.35, 0, length(bend_ - float2(.55, .65))); lay(c, col, lerp(shown * .62 + drop * here * .38, 1, q.full));
    [branch] if (q.full > .5) { float2 w = turn(p - piv, -swing); lay(c, INK, in_(max(abs(w.x) - .012, max(w.y + .35, -2.25 - w.y)))); lay(c, PALE, .5 * in_(max(abs(w.x + .007) - .002, max(w.y + .35, -2.25 - w.y)))); }
    return c;
}
// Rubber on the road and the smoke that comes off it.
float4 drift(At q)
{
    float4 c = 0; float t = q.t; float2 p = q.p; float b = lerp(1 - abs(p.y), 1 - p.y, q.full);
    [branch] if (q.full > .5)
    {
        float grain = noise(p * 60 + float2(0, -t * 40)); lay(c, lerp(lerp(MAIN, PALE, saturate(.55 - .45 * p.y)), SECOND, .12 + .14 * grain), 1);
        // Kerbs along the road, and its line.
        float edge = view.z - abs(p.x), run = frac((p.y - t * .9) * 1.7); lay(c, run < .5 ? PALE : SPARK, in_(edge - .17)); lay(c, INK, .7 * in_(abs(edge - .18) - .008)); lay(c, PALE, .85 * in_(max(abs(p.x - .06) - .016, abs(frac((p.y - t * .9) * .9) - .5) / .9 - .22))); float sk = streaks(float2(p.x, p.y + 3), 0, t * .2, 90); lay(c, INK, .16 * saturate(sk));
        [unroll] for (int k = 0; k < 2; k++) { float mid = (k ? .46 : -.34) + .52 * sin(p.y * 1.5 - t * .55 + k * .3) + .16 * sin(p.y * 3.3 - t * .9), lean = .52 * 1.5 * cos(p.y * 1.5 - t * .55 + k * .3); float x = (p.x - mid) / sqrt(1 + lean * lean); float on = smoothstep(.095, .080, abs(x)); float tread = smoothstep(.22, .30, abs(frac((p.y - t * .9) * 9 + abs(x) * 7) - .5)); lay(c, INK, on * (.58 + .34 * tread)); lay(c, SPARK, .75 * smoothstep(.016, .004, abs(abs(x) - .094)) * (.35 + low.x)); }
    }
    else { float mid = .075 + .030 * sin(p.x * 3.1 + t * .8), x = b - mid; lay(c, INK, .88 * smoothstep(.034, .028, abs(x)) * (.72 + .28 * smoothstep(.2, .3, abs(frac(p.x * 11 - t * 2.4 + abs(x) * 12) - .5)))); lay(c, SPARK, smoothstep(.008, .002, abs(abs(x) - .033))); }
    float2 g = float2(p.x * 1.7 + .3 * sin(t * .3), p.y * 1.7 + t * .55); float w = noise(g + 1.4 * noise(g * 1.3 - t * .2)), f = .55 * w + .30 * noise(g * 2.7 + w * 2 + 9) + .15 * noise(g * 5.9 - t * .6), up = lerp(.32, 1.45, q.full) * (.45 + .55 * low.x + .40 * hit.x);
    float d = smoothstep(.36, .74, f + .50 * (1 - b / up) - .18) * smoothstep(up * 1.25, 0, b); lay(c, lerp(lerp(SECOND, MAIN, .6), PALE, saturate(f * 1.5 - .1 + .2 * (1 - b))), d * .93); glow(c, SPARK, d * .45 * exp(-b * lerp(9, 2.6, q.full)) * (.3 + hit.x)); return c;
}
// The wind tunnel: threads of smoke that feel their way over a car.
float4 aero(At q)
{
    float4 c = 0; float t = q.t, big = lerp(.40, 1.02, q.full), floor_ = lerp(.93, .46, q.full); float2 m = float2(q.p.x + lerp(0, 0, q.full), floor_ - q.p.y) / big; float e = 1.4 * px() / big, h = body(clamp(m.x, -.985, .985)) * smoothstep(1.75, .90, abs(m.x)), over = m.y - h;
    lay(c, lerp(lerp(PALE, MAIN, saturate(m.y * .55 + .05)), SECOND, saturate(m.y * .8 - .75)), q.full); [branch] if (m.y < 0) { lay(c, lerp(SECOND, GROUND, saturate(-m.y * 1.6)), lerp(.7, 1, q.full)); lay(c, PALE, .8 * smoothstep(.010, .002, -m.y)); m.y = -m.y; over = m.y - h; c.rgb += SPARK * .10 * exp(-m.y * 6) * (.4 + low.x) * c.a; [branch] if (q.full < .5) return c; }
    float seen = floor_ - q.p.y < 0 ? .38 : 1; float wake = smoothstep(-.55, -1.7, m.x), psi = m.y - h * exp(-max(over, 0) * 3.2) + wake * .055 * sin(m.x * 7 + t * 4 + m.y * 9) * exp(-m.y * 1.6) * (.4 + low.x + hit.x); float n = lerp(11, 15, q.full), i = floor(psi * n), f = abs(frac(psi * n) - .5); float reach = q.full > .5 ? 1 : smoothstep(.62, .30, m.y * big) ;
    float run = .35 + .65 * noise(float2(m.x * 1.7 + t * 2.6 + i * 5.3, i * 3.1)); float on = level((uint)clamp(i * 1.5 + 1, 0, 23)); float wide = lerp(.10, .30, saturate(on * 1.1)); float3 col = lerp(SPARK, PALE, saturate(i / n * 1.3)); float s = step(0, over) * step(0, psi) * reach;
    lay(c, col, s * smoothstep(wide + .10, wide - .04, f) * run * .92 * seen); glow(c, col, s * .30 * exp(-f * 5) * on * run);
    // At the lower edge of the desktop it is small, on the whole screen it fills it.
    float hw = .072, d = max(over, .030 - m.y) * .75; d = max(d, hw * 1.16 - min(length(m - float2(.60, hw)), length(m - float2(-.60, hw)))); d = max(d, abs(m.x) - .985); float up = saturate(m.y / max(h, .02)); lay(c, lerp(lerp(SECOND, MAIN, up), PALE, smoothstep(.45, .95, up)), saturate(.5 - d / e)); lay(c, SPARK, saturate(.5 - d / e) * smoothstep(.030, .018, abs(up - .52 - .1 * m.x)));
    float glass = max(max(abs(m.x - .13) - .145 + (m.y - .15) * .7, .148 - m.y), over + .014); lay(c, INK, .85 * saturate(.5 - glass / e)); [unroll] for (int j = -1; j < 2; j += 2) { float l = length(m - float2(.60 * j, hw)); lay(c, INK, saturate(.5 - (l - hw) / e)); lay(c, PALE, saturate(.5 - (abs(l - hw * .55) - .008) / e)); }
    return c;
}// ---- What smoke does ----
// The colours one after the other, round and round, with ink between them; every four steps it begins again.
float3 trip(float w, float line_)
{
    float m = frac(w * .25) * 4, i = floor(m), u = m - i, e = min(u, 1 - u); float3 col = i < .5 ? MAIN : i < 1.5 ? SPARK : i < 2.5 ? PALE : SECOND, next = i < .5 ? SPARK : i < 1.5 ? PALE : i < 2.5 ? SECOND : MAIN;
    return lerp(lerp(col, next, smoothstep(.55, 1, u) * .55), INK, smoothstep(line_, line_ * .4, e)) + PALE * .10 * hit.x;
}
// Nothing stands still: it sways like something under water, and more with the bass.
float2 melt(float2 p, float t, float much) { much *= .7 + .7 * low.x; return p + much * (sin(p.yx * float2(2.7, 3.1) + t * float2(.9, -.7)) + .45 * sin(p.yx * float2(6.1, 5.3) + t * float2(-1.3, 1.1) + 2)); }
// On the desktop it hangs over the rim.
void fringe(inout float4 c, At q, float deep)
{
    float A = q.a * TAU, edge = deep * (.55 + .30 * sin(A * 9 + q.t * .6) + .22 * sin(A * 16 - q.t * .45)) + deep * .8 * lerp(level((uint)(q.a * 48) % 24), level((uint)(q.a * 48 + 1) % 24), smoothstep(0, 1, frac(q.a * 48))) - q.d; [branch] if (edge < -.02) return;
    lay(c, trip(sin(A * 4 + q.t * .3) * 1.6 + q.d * 13 - q.t * .55 + .8 * sin(A * 11 - q.d * 16), .07), in_(-edge)); lay(c, INK, in_(abs(edge) - .006));
}
// A leaf of seven thin fingers with teeth, on a stalk; how far away it is, and how far from the middle of a finger.
float2 leaf(float2 p)
{
    p.x = abs(p.x); float d = 9, vein = 9;
    [unroll] for (int k = 0; k < 4; k++)
    {
        float a = k == 0 ? 0 : k == 1 ? .56 : k == 2 ? 1.14 : 1.86, L = k == 0 ? 1 : k == 1 ? .87 : k == 2 ? .62 : .33; float2 to = float2(sin(a), -cos(a)); float x = dot(p, to), y = abs(p.x * to.y - p.y * to.x), u = saturate(x / L);
        float w = L * .098 * pow(max(sin(3.1416 * pow(u, .80)), 0), .9) + .004, saw = frac(u * 9 - y * 6 / L), teeth = .036 * L * min(saw * 1.35, (1 - saw) * 3.86) * smoothstep(.10, .25, u) * smoothstep(1, .85, u); d = min(d, max(y - w + teeth, max(-x, x - L)) * .8); vein = min(vein, y + step(L, x) * 9 + step(x, 0) * 9);
    }
    return float2(min(d, seg(p, 0, float2(.02, .42)) - .013), vein);
}
void leaf_(inout float4 c, float2 p, float R, float3 col, float much)
{
    [branch] if (dot(p, p) > R * R * 1.35) return; float2 l = leaf(p / R) * R; lay(c, INK, in_(l.x - .016 * lerp(1, R, .5)) * much); lay(c, lerp(col, PALE, .35 * saturate(-p.y / R)), in_(l.x) * much); lay(c, lerp(col, INK, .55), in_(max(l.y - .008 * R, l.x + .010 * R)) * much);
}
float4 leaves(At q)
{
    float4 c = 0; float t = q.t; [branch] if (q.full < .5)
    {
        float here = rim(q, .44); fringe(c, q, .055); [branch] if (here < .004) return c;
        [unroll] for (int k = 0; k < 3; k++)
        {
            float z = 1.25 + .75 * k; float2 g = q.p * z; g.x += k * 3.3; float col_ = floor(g.x); g.y -= t * (.16 + .10 * hash(float2(col_, k + 3))); float4 r = hash4(float2(col_, floor(g.y)) + k * 27.0); float2 v = frac(g) - .5 - (r.xy - .5) * float2(.22, .18);
            v = turn(v, 1.1 * sin(t * (.5 + .4 * r.w) + r.z * 9) + r.w * 6); leaf_(c, v / z, (.24 + .10 * r.z) * (1 + .20 * hit.x * r.y) / z, r.z < .35 ? SPARK : r.z < .7 ? MAIN : PALE, step(.42, r.w) * here);
        }
        return c;
    }
    // One falls into a tunnel of them, and all of it turns.
    float2 p = melt(q.p, t, .05); float l = length(p) + .001, a = atan2(p.x, -p.y), deep = log(l); lay(c, trip(deep * 3.2 - t * 1.1 + 1.1 * sin(a * 7 + deep * 3 + t * .5), .05), 1);
    const float K = 1.55, N = 9; float u = deep * K - t * .26, n = floor(u), mid = exp((n + .5 + t * .26) / K), way = fmod(abs(n), 2) < 1 ? 1 : -1, x = (frac((a + n * .4 + t * .16 * way) * N / TAU) - .5) * TAU / N; leaf_(c, float2(x * l, mid * 1.06 - l), mid * .37 * (1 + .12 * hit.x), way > 0 ? MAIN : SPARK, 1);
    // The large one in the middle, and what the eye still sees of it.
    float R = .66 * (1 + .06 * low.x + .10 * hit.x); [unroll] for (int k = 3; k > 0; k--) { float2 v = turn(p - float2(0, .16), .22 * k * sin(t * .8 - k * .35)); [branch] if (length(v) > R * (1.08 + .17 * k)) continue; float d = leaf(v / (R * (1 + .16 * k))).x * R; lay(c, INK, in_(d - .012)); lay(c, k == 3 ? SECOND : k == 2 ? SPARK : PALE, in_(d)); }
    float2 v = turn(p - float2(0, .16), .16 * sin(t * .8)); float2 g = leaf(v / R) * R; lay(c, INK, in_(g.x - .012)); lay(c, lerp(MAIN, trip(length(v) * 6 - t * 1.6, .001), .45), in_(g.x)); lay(c, INK, in_(max(g.y - .005, g.x + .008))); return c;
}
// It burns, and what rises from it is not only smoke.
float4 joint(At q)
{
    float4 c = 0; float t = q.t, big = lerp(.62, 1.05, q.full); float2 p = q.full > .5 ? melt(q.p, t, .022) : q.p; [branch] if (q.full > .5) { float2 g = p * 1.1 + float2(0, t * .10); float w = noise(g + 2), f2 = noise(g * 1.6 + w * 3); lay(c, lerp(lerp(GROUND, SECOND, saturate(.80 - .45 * p.y)), trip(f2 * 7 + w * 3 - t * .45, .05), .42), 1); lay(c, GROUND, .45 * smoothstep(-.1, 1, p.y)); }
    float2 v = q.full > .5 ? turn(p - float2(-.10, .52), .30) : float2(view.z - .62 - abs(p.x), p.y - .925); v /= big; float e = 1.4 * px() / big, x = v.x, from = q.full > .5 ? -.85 : -.92, end = q.full > .5 ? .75 : .32, half_ = lerp(.050, .102, saturate((x - from) / (end - from))) * lerp(.55, 1, q.full);
    float2 tip = q.full > .5 ? turn(float2(end * big, 0), -.30) + float2(-.10, .52) : float2(view.z - .62 - end * big, .925), s = q.full > .5 ? p - tip : float2(abs(p.x) - tip.x, p.y - tip.y); float heat = .45 + .35 * low.x + .7 * hit.x, up = lerp(.75, 3, q.full), h = -s.y;
    // Thin at first, then it spreads over everything and forgets that it was smoke.
    [branch] if (h > 0 && h < up)
    {
        float sway = .16 * h * sin(h * 3.6 - t * 1.2) - q.full * .34 * h, wide = lerp(.17, .46, q.full) * (.10 + h * (.75 + .55 * h)) * (1 + .25 * low.x), o = (s.x - sway) / wide; [branch] if (abs(o) < 1.7)
        {
            float f = noise(float2(o * 1.6 + 5, h * 3.1 - t * .8)), g = noise(float2(o * 3.2 - 3, h * 6 - t * 1.4) + f * 2.2), rag = 1 + .75 * (g - .5), in_it = smoothstep(rag, rag - .10 - .25 * saturate(1 - h * 2), abs(o)) * smoothstep(0, .04, h) * smoothstep(up, up * .35, h);
            float3 grey = lerp(lerp(SPARK, PALE, .55), PALE, g), wild = trip(f * 5.5 + g * 2.2 + h * 2.4 - t * 1.0 + o * o * .8, .06); lay(c, INK, smoothstep(rag + .06, rag + .02, abs(o)) * smoothstep(.25, .6, h) * smoothstep(up, up * .35, h) * .85); lay(c, lerp(grey, wild, smoothstep(.10, lerp(.40, .55, q.full), h)), in_it * lerp(.85, 1, q.full));
        }
    }
    float d = max(abs(v.y) - half_, max(from - x, x - end)); [branch] if (d < .4)
    {
        float round_y = saturate(1 - abs(v.y) / half_), filter_ = step(x, from + .30), burns = end - .15 + .014 * sin(v.y * 46 + 1) + .006 * sin(v.y * 110 - t * 3), ash = smoothstep(burns - .006, burns + .006, x); lay(c, INK, saturate(.5 - (d - .014) / e));
        float3 paper = lerp(lerp(SECOND, PALE, .62), PALE, smoothstep(0, .55, round_y - v.y / half_ * .25)); paper = lerp(paper, SECOND, .28 * smoothstep(.05, 0, abs(frac(x * 5 + v.y * 2.4) - .5) - .02)); paper = lerp(paper, lerp(MAIN, PALE, .25 * round_y), filter_ * lerp(1, .35, step(.5, frac(x * 16 - v.y * 5))));
        float3 dust = lerp(lerp(INK, PALE, .22), lerp(INK, PALE, .78), saturate(noise(v * float2(30, 44)) * .45 + .75 * round_y - .1)); dust = lerp(dust, lerp(SPARK, PALE, heat * .6), saturate(exp(-(x - burns) * 30) * (.8 + heat))); lay(c, lerp(paper, dust, ash), saturate(.5 - d / e));
    }
    glow(c, SPARK, heat * (.75 * exp(-length(v - float2(end - .13, 0)) * 11) + .26 * exp(-length(v - float2(end - .1, 0)) * 3.4))); return c;
}
// Mushrooms that breathe. The cap of a large one is not quite there, and it looks back.
void shroom(inout float4 c, float2 v, float R, float r, float seen, float large)
{
    v /= R; [branch] if (abs(v.x) > .62 || v.y < -.05 || v.y > 1.15) return; float e = 1.4 * px() / R, t = time.x; v.x -= .12 * sin(t * .8 + r * 17) * v.y * v.y; float stem = max(abs(v.x) - .075 - .06 * sq(1 - saturate(v.y / .6)), max(-v.y, v.y - .64)), cap = max((length((v - float2(0, .58)) / float2(.46, .46)) - 1) * .46, .58 - v.y), under = (length((v - float2(0, .585)) / float2(.46, .085)) - 1) * .085;
    lay(c, INK, seen * saturate(.5 - (min(stem, min(cap, under)) - .018) / e)); lay(c, lerp(lerp(PALE, SECOND, .30), PALE, saturate(.5 + v.x * 6)), seen * saturate(.5 - stem / e)); lay(c, lerp(SECOND, INK, .35 + .35 * step(.5, frac(v.x * 13))), seen * saturate(.5 - under / e));
    float3 col = r < .4 ? SPARK : r < .75 ? MAIN : lerp(MAIN, SPARK, .5); float up = saturate((v.y - .58) / .46); float3 skin = lerp(col, SECOND, .45 * (1 - up)); float2 m = v - float2(0, .80); skin = lerp(skin, trip(length(m * float2(1, 1.4)) * 13 - t * 1.4 + 1.1 * sin(atan2(m.y, m.x) * 5 + t * .7), .10), large); skin = lerp(skin, PALE, .40 * smoothstep(.5, .1, length(v - float2(-.15, .86))) * (1 - large));
    float swell = 1 + .25 * hit.x; float dots = min(length((v - float2(.02, .84)) * float2(1, 1.2)) - .085 * swell + large, min(length((v - float2(-.25, .70)) * float2(1.15, 1)) - .060 * swell, min(length((v - float2(.26, .72)) * float2(1.2, 1)) - .070 * swell, length((v - float2(-.10, .97)) * float2(1, 1.7)) - .040 * swell))); lay(c, lerp(skin, lerp(PALE, INK, saturate(1 - abs(dots) / .014) * large), saturate(.5 - (dots - .010 * large) / e)), seen * saturate(.5 - cap / e));
    [branch] if (large > .5)
    {
        float open = .075 * saturate(3 * abs(sin(t * .37 + 1)) - .15) * (1 + .3 * hit.x), lid = abs(m.y) - open * (1 - sq(m.x / .17)); lid = max(lid, abs(m.x) - .17); float2 look_at = m - float2(.045 * sin(t * .6), .012 * sin(t * .9)); float o = length(look_at);
        lay(c, INK, saturate(.5 - (lid - .014) / e)); lay(c, PALE, saturate(.5 - lid / e)); lay(c, lerp(trip(o * 40 - t * 2, .12), INK, saturate(.5 - (o - .024 - .012 * low.x) / e)), saturate(.5 - max(lid, o - .066) / e)); lay(c, PALE, saturate(.5 - max(lid, length(look_at - float2(-.018, .020)) - .010) / e));
    }
}
float4 shrooms(At q)
{
    float4 c = 0; float t = q.t; float2 p = q.full > .5 ? melt(q.p, t, .026) : q.p; float b = 1 - p.y; [branch] if (q.full < .5) fringe(c, q, .030 * step(.4, b)); else { float2 m = p - float2(0, -.02); float l = length(m); lay(c, trip(l * 3.4 - t * .95 + (.35 + .3 * low.x) * sin(atan2(m.x, -m.y) * 8 + l * 4 - t * .6) + .5 * sin(m.x * 3 + t * .5), .05), 1); lay(c, SECOND, .35 * saturate(l - .5)); }
    [branch] if (q.full > .5 || b < .62)
    {
        [unroll] for (int k = 0; k < 3; k++)
        {
            [branch] if (k == 2 && q.full > .5) shroom(c, float2(p.x, b - .12), 1.42 * (1 + .04 * low.x + .05 * hit.x), .2, 1, 1);
            float wide = lerp(.30, .46, q.full) * (.80 + .10 * k), x = p.x / wide + k * .37 + .5, n = floor(x), seen = lerp(.75 + .125 * k, 1, q.full); float4 r = hash4(float2(n, k + 71)); float R = wide * (.70 + .24 * r.x) * (.86 + .14 * level((uint)(r.y * 14)) + .06 * hit.x), foot = lerp(-.02, .26 - .13 * k, q.full); shroom(c, float2((frac(x) - .5 - (r.z - .5) * .06) * wide, b - foot), R, r.w, seen, 0);
            [branch] if (q.full > .5) { float ground = foot + .035 + .02 * sin(p.x * (3 + k) + k * 2); lay(c, INK, in_(b - ground - .008)); lay(c, lerp(SECOND, GROUND, .30 + .30 * k), in_(b - ground)); }
        }
    }
    float2 g = q.p * 7 + float2(.4 * sin(t * .5 + q.p.y * 4), t * .55); float4 r = hash4(floor(g)); float2 v = frac(g) - .5 - (r.xy - .5) * .6; float s = length(v) / 7, on = step(.62, r.z) * lerp(smoothstep(.45, .05, q.d), 1, q.full) * (.4 + .6 * sin(t * 2 + r.w * 20)); glow(c, SPARK, .6 * saturate(on) * exp(-s * 70)); lay(c, PALE, saturate(on) * in_(s - .006 - .005 * hit.x)); return c;
}
// Everything flows into everything: folded like in a kaleidoscope one falls into, and it drips.
float4 acid(At q)
{
    float4 c = 0; float t = q.t, l = length(q.p) + .002, a = atan2(q.p.y, q.p.x), edge = 1;
    [branch] if (q.full < .5)
    {
        float top = q.p.y < 0 && 1 + q.p.y < view.z - abs(q.p.x) ? 1 : 0, along = top > .5 ? q.p.x : q.p.x * .3 + q.p.y; float drip = .085 + .035 * sin(along * 5 + t * .4) + top * (.05 + .16 * pow(noise(float2(along * 5.5, floor(t * .02))), 2) * (1 + .5 * sin(t * .5 + along * 9))) + .05 * level((uint)(abs(along) * 11) % 24); edge = drip - q.d; [branch] if (edge < -.02) return c;
    }
    const float N = 8; float deep = log(l), f = abs(frac(a / TAU * N + t * .015 + .10 * sin(deep * 2 - t * .4)) - .5) * TAU / N; float2 p = lerp(float2(q.p.x * 3.2, q.p.y * 3.2 + q.d * 4), lerp(1.4 + 1.5 * l, 1, .25) * float2(cos(f), sin(f)) * 1.5 + float2(deep * 1.1 - t * .32, 0), q.full); p *= 1 + .07 * hit.x; float2 v = p;
    [unroll] for (int k = 0; k < 4; k++) v += (.62 - .10 * k) * sin(v.yx * (1.35 + .60 * k) + t * float2(.31, -.27) * (1 + .2 * k) + float2(k, k * 1.7)) * (.75 + .35 * low.x);
    float w = (v.x + v.y) * lerp(1.24, 1.9, q.full) + .7 * sin(p.x * 3 - t * .7) - t * .4; lay(c, trip(w, .085), q.full > .5 ? 1 : in_(-edge));
    // An eye where all of it ends.
    [branch] if (q.full > .5 && l < .30) { float R = .17 * (1 + .10 * low.x + .18 * hit.x), lash = l - R - .022 * sin(a * 16 + t * 2); lay(c, INK, in_(lash - .012)); lay(c, PALE, in_(lash)); float2 m = q.p - .035 * float2(sin(t * .7), cos(t * .53)); float o = length(m); lay(c, trip(o * 34 - t * 2.4 + .8 * sin(atan2(m.y, m.x) * 12), .10), in_(o - R * .72)); lay(c, INK, in_(o - R * (.26 + .14 * low.x))); lay(c, PALE, in_(length(m + R * float2(.20, .24)) - R * .10)); }
    lay(c, INK, q.full > .5 ? 0 : in_(abs(edge) - .008)); [branch] if (q.full < .5) lay(c, PALE, .55 * in_(abs(edge - .030) - .0045)); return c;
}
// Rings that somebody blows, one through the other, and they are not made of smoke any more.
float4 puff(At q)
{
    float4 c = 0; float t = q.t; float2 p = q.p; [branch] if (q.full < .5) fringe(c, q, .050); else { float2 g = p * 1.15 + float2(t * .05, t * .10); float w = noise(g * 1.2 + t * .08), f = noise(g * 2.1 + w * 3.2); lay(c, lerp(lerp(GROUND, SECOND, saturate(f * 1.5)), MAIN, .85 * smoothstep(.45, .85, f + .25 * low.x * w)), 1); lay(c, lerp(SPARK, PALE, .5), .55 * smoothstep(.055, 0, abs(frac(f * 4 - t * .12) - .5))); }
    float x = t * .30, part = frac(x), first = floor(x);
    [unroll] for (int k = 0; k < 5; k++)
    {
        float life = (part + k) / 5, id = first - k, R = q.full > .5 ? .03 + 1.75 * pow(life, 1.5) : .07 + .20 * life; float2 mid = q.full > .5 ? float2(.42 * sin(id * 2.4 + 1), .20 * cos(id * 1.9)) * (1 - life * .7) : float2((fmod(abs(id) * 2, 5) - 2) * .66 + .06 * sin(t * .5 + id), 1.06 - .42 * life), v = p - mid; v.y *= q.full > .5 ? 1.05 : 1.8;
        float a = atan2(v.y, v.x), l = length(v), wide = lerp(.030 + .028 * life, .030 + .20 * life, q.full) * (1 + .35 * hit.x * (1 - life)), d = (l - R * (1 + .06 * sin(a * 3 + t * .9 + id) + .035 * sin(a * 7 - t * 1.3 + id * 2))) / wide, seen = smoothstep(0, .10, life) * smoothstep(1, .72, life), e = px() / wide * 1.4;
        [branch] if (abs(d) < 2.5)
        {
            float roll = asin(clamp(d, -1, 1)), n = cos(roll), light_ = saturate(.45 + .55 * n * (.7 - .5 * sin(a) * sin(roll)) + .25 * n); lay(c, PALE, seen * .30 * exp(-sq(max(abs(d) - 1, 0) * 2.2))); lay(c, INK, seen * saturate(.5 - (abs(d) - 1 - .018 / wide * .6) / e));
            lay(c, lerp(INK, trip(a / TAU * 12 + roll * 1.5 - t * 1.5 + id, .06), .35 + .65 * light_) + PALE * .35 * pow(saturate(n * .9 - .35 * sin(roll)), 12), seen * saturate(.5 - (abs(d) - 1) / e));
        }
    }
    return c;
}
// ---- Fast ----
// All colours where they are wanted, and otherwise all of the cover.
float3 hue(float x)
{
    float m = frac(x) * 5, k = smoothstep(.25, .75, frac(m)); float3 bright = lerp(SECOND, PALE, .22), soft = lerp(SPARK, PALE, .60), deep = lerp(MAIN, SECOND, .65);
    float3 a = m < 1 ? MAIN : m < 2 ? SPARK : m < 3 ? soft : m < 4 ? bright : deep, b = m < 1 ? SPARK : m < 2 ? soft : m < 3 ? bright : m < 4 ? deep : MAIN; return lerp(lerp(a, b, k), saturate(.56 + .52 * cos(TAU * (x + float3(0, .667, .333)))), WILD);
}
// A small racer on fat wheels from behind, with somebody in it; it stands on y = 1.
void kart(inout float4 c, float2 u, float e, float3 paint, float seen)
{
    [branch] if (abs(u.x) > .62 || u.y < .05 || u.y > 1.12) return; float x = abs(u.x); lay(c, INK, seen * .5 * smoothstep(1.1, .6, length((u - float2(0, 1)) / float2(.55, .07))));
    float wheel = length(max(abs(float2(x - .39, u.y - .82)) - float2(.055, .11), 0)) - .055, hub = length(max(abs(float2(x - .36, u.y - .66)) - float2(.02, .04), 0)) - .03, hull = length(max(abs(float2(x, u.y - .76)) - float2(.21 - .10 * saturate(.80 - u.y), .10), 0)) - .06, seat = length(max(abs(float2(x, u.y - .60)) - float2(.10, .09), 0)) - .05, wing = length(max(abs(float2(x, u.y - .57)) - float2(.31, .012), 0)) - .018, head = length((u - float2(0, .34)) * float2(1, .95)) - .155, pipe = length(float2(x - .12, u.y - .84)) - .042;
    float all = min(min(min(wheel, hull), min(seat, wing)), min(head, hub)); lay(c, INK, seen * saturate(.5 - (all - .022) / e)); lay(c, lerp(PALE, paint, .25), seen * saturate(.5 - (length((u - float2(0, .34)) * float2(1, .95)) - .155) / e)); lay(c, paint, seen * saturate(.5 - max(head, abs(x) - .045) / e)); lay(c, INK, seen * saturate(.5 - max(abs(u.y - .40) - .012, head + .004) / e)); lay(c, lerp(INK, SECOND, .35), seen * saturate(.5 - seat / e));
    lay(c, lerp(INK, PALE, .16 + .10 * step(.5, frac(u.y * 14 + time.x * 6))), seen * saturate(.5 - wheel / e)); lay(c, lerp(PALE, paint, smoothstep(.60, .76, u.y)), seen * saturate(.5 - hull / e)); lay(c, lerp(paint, INK, .35), seen * saturate(.5 - max(hull, .84 - u.y) / e)); lay(c, paint, seen * saturate(.5 - wing / e)); lay(c, PALE, seen * saturate(.5 - pipe / e)); lay(c, INK, seen * saturate(.5 - (pipe + .016) / e));
}
float star(float2 p, float R) { float a = atan2(p.x, -p.y), k = abs(frac(a / TAU * 5 + .5) - .5) * 2; return length(p) - R * lerp(1, .45, k); }
float swerve(float z, float t) { return .62 * (sin(z * .34 + t * .42) - sin(t * .42)) * min(z * .30, 1.5); }
// A track of light through the night, high above everything.
float4 rainbow(At q)
{
    float4 c = 0; float t = q.t; [branch] if (q.full < .5)
    {
        float A = q.a * TAU, wide = .060 + .014 * low.x, s = q.d - (.120 + .028 * sin(A * 6 + .7) + .016 * sin(A * 10 + 2.1 + t * .3)), e = 1.4 * px(), u = saturate(s / wide * .5 + .5), on = smoothstep(e, -e, abs(s) - wide), run = q.a * 144; [branch] if (abs(s) > .30) return c;
        float m = u * 4; float3 col = m < 1 ? lerp(SECOND, MAIN, m) : m < 2 ? lerp(MAIN, SPARK, m - 1) : m < 3 ? lerp(SPARK, PALE, m - 2) : lerp(PALE, MAIN, m - 3); float2 g = abs(frac(float2(run, u * 6)) - .5); lay(c, col * (.78 + .30 * hash(float2(floor(run) % 144, floor(u * 6))) + .35 * hit.x), on * .95); lay(c, INK, on * .45 * step(.44, max(g.x, g.y))); lay(c, PALE, smoothstep(e, -e, abs(abs(s) - wide - .006) - .006)); glow(c, SPARK, .22 * (1 + hit.x) * exp(-max(abs(s) - wide, 0) * 26));
        [unroll] for (int k = 0; k < 5; k++) { float back = frac(frac(t * (.060 + .007 * k) + k * .23) - q.a), off = s - wide * .5 * sin(k * 2.4 + t * .5), r = length(float2(min(back, 1 - back) * 5.6, off)); glow(c, k % 2 ? PALE : SPARK, exp(-back / (.05 + .06 * band(k)) * 2.2) * step(back, .5) * exp(-sq(off / (wide * .3))) + .5 * exp(-r / (wide * .5))); lay(c, PALE, in_(star(turn(float2(min(back, 1 - back) * 5.6 * (back < .5 ? 1 : -1), off), t * 2 + k), wide * .40))); }
        return c;
    }
    float2 p = q.p; float h = -.10; float2 g = p * 1.3 + float2(t * .015, 3); float w = noise(g * 1.3), f = noise(g * 2.4 + w * 2.5); lay(c, lerp(lerp(GROUND * .55, SECOND, .75 * smoothstep(.30, .95, f)), MAIN, .60 * smoothstep(.55, 1, f * .7 + w * .5)), 1);
    [unroll] for (int i = 0; i < 2; i++) { float z = 9 + 8 * i; float2 a = (p + float2(0, t * .01)) * z, v = frac(a) - .5; float4 r = hash4(floor(a) + i * 31.0); v -= (r.xy - .5) * .7; float b = step(.70, r.z) * (.35 + .65 * sin(t * (1 + r.w * 2) + r.w * 30)) * (1 + .8 * high.x); glow(c, PALE, saturate(b) * (.9 * exp(-length(v) * 14) + .35 * exp(-(abs(v.x) + abs(v.y)) * 6) * exp(-min(abs(v.x), abs(v.y)) * 50))); }
    // A planet with a belt, and far away the track goes on, twisted.
    float2 m = p - float2(-1.12, -.52); float R = .30, l = length(m); float2 b = turn(m, .35); float belt = length(b * float2(1, 3.6)); float3 rock = lerp(lerp(MAIN, SPARK, smoothstep(-.1, .1, sin(b.y * 34 + 2 * noise(b * 6 + t * .05)))), PALE, .25); rock *= .35 + .75 * saturate(dot(normalize(float3(m, sqrt(max(R * R - l * l, 0)) + .001)), normalize(float3(.7, -.5, .5)))); float on_belt = smoothstep(.030, .024, abs(belt - .47) - .045); lay(c, PALE, on_belt * step(b.y, 0) * .75); lay(c, rock, in_(l - R)); glow(c, MAIN, .35 * exp(-max(l - R, 0) * 12) * step(R, l)); lay(c, PALE, on_belt * step(0, b.y) * .75);
    float far_ = -.50 + .17 * sin(p.x * 1.9 + .8) - .07 * sin(p.x * 4.1 + t * .12), thick = (.018 + .050 * abs(cos(p.x * 1.35 + t * .22))) * (1 + .25 * low.x), o = (p.y - far_) / thick; float3 there_ = hue(o * .40 + p.x * .25 - t * .20); glow(c, there_, .28 * exp(-max(abs(o) - 1, 0) * thick * 26)); lay(c, there_ * (.75 + .25 * step(.12, frac(p.x * 11 - t * 1.2))), .92 * smoothstep(px() * 1.4, 0, (abs(o) - 1) * thick)); lay(c, PALE, in_(abs(abs(o) - 1) * thick - .003));
    [branch] if (p.y > h)
    {
        float s = p.y - h + .012, z = .24 / s, k = s * 1.75, x = p.x / k - swerve(z, t), run = z * 2.2 + t * 3.4, e = 1.5 * px() / k, seen = smoothstep(.006, .06, p.y - h); [branch] if (abs(x) < 1.6)
        {
            float on = smoothstep(e, -e, abs(x) - 1), u = x * .5 + .5; float2 cell = float2(u * 8, run); float2 v = abs(frac(cell) - .5); float r = hash(float2(floor(cell.x), floor(run) % 97)), sharp = saturate(1 - z * .11); float3 col = hue(u * .84 + .03 * sin(run * .6) - t * .05);
            col *= .72 + .28 * r * sharp + .55 * level((uint)(cell.x) * 3) * step(.55, r) * sharp + .30 * hit.x; col = lerp(col, PALE, .30 * exp(-sq((x - .25 * sin(run * .15)) * 3.2)) + .12); lay(c, col, on * seen * .94); lay(c, lerp(SECOND, INK, .3), on * seen * sharp * .55 * max(smoothstep(.45, .49, v.x), smoothstep(.45, .49, v.y)));
            float edge = abs(abs(x) - 1.05); glow(c, hue(run * .05), seen * .45 * (1 + hit.x) * exp(-max(edge - .04, 0) * 7)); lay(c, lerp(PALE, hue(run * .125), step(.5, frac(run * .5))), seen * smoothstep(e, -e, edge - .05));
        }
        [unroll] for (int n = 0; n < 5; n++)
        {
            // The last one is the one that all of this follows.
            bool mine = n == 4; float life = frac(t * (.045 + .008 * n) + n * .27), at_ = mine ? .64 + .02 * sin(t * .5) : .05 + .52 * life * life, z0 = .24 / (at_ + .012), lane = mine ? .30 * sin(t * .55) : .62 * sin(n * 2.1 + t * (.4 + .07 * n)), sz = at_ * (mine ? .74 : .80), here = mine ? 1 : smoothstep(0, .12, life) * smoothstep(1, .90, life); float2 v = float2(p.x - (lane + swerve(z0, t)) * at_ * 1.75, p.y - h - at_); float3 paint = mine ? SPARK : hue(n * .23 + .1), trail = hue(n * .2 + t * .35 + v.y * 1.5);
            [branch] if (abs(v.x) < sz) { float side = abs(v.x) - sz * .39; glow(c, trail, here * step(0, v.y) * .95 * exp(-v.y / (sz * .55)) * exp(-sq(side / (sz * .10)))); kart(c, turn(v, .10 * cos(t * .55 + n * 2)) / sz + float2(0, 1), 1.3 * px() / sz, paint, here); glow(c, trail, here * (.5 * low.x + 1.1 * hit.x) * exp(-length(float2(side, v.y + sz * .03)) / (sz * .11))); }
        }
    }
    return c;
}// The sun over water that has it once more, in pieces.
float3 dusk(float2 p, float h)
{
    float u = max(h - p.y, 0); float3 c = lerp(lerp(PALE, MAIN, smoothstep(0, .85, u)), SECOND, .8 * smoothstep(.8, 1.6, u)); float2 v = p - float2(0, h - .26); float d = length(v) - .56 * (1 + .05 * low.x);
    c = lerp(c, lerp(SPARK, PALE, saturate(.65 - v.y * .9)), saturate(.5 - d * 90)); return c + SPARK * .30 * exp(-max(d, 0) * 4) * (.5 + .9 * low.x);
}
float4 lake(At q)
{
    float4 c = 0; float2 p = q.p; float h = lerp(.70, .30, q.full), t = q.t;
    [branch] if (p.y < h) { [branch] if (q.full > .01) lay(c, dusk(p, h), q.full); return c; }
    float s = p.y - h, z = .26 / (s + .035); float w = noise(float2(p.x * z * 1.7, z * 5 + t * 1.3)) - .5, w2 = noise(float2(p.x * z * 4.1 + 7, z * 12 - t * 1.9));
    float2 m = float2(p.x + w * (.06 + .5 * s), h - s * 1.25 - (w + .3) * .30 * (.35 + low.x) * saturate(s * 5)); float3 col = lerp(dusk(m, h), SECOND, .14 + .30 * saturate(s)); col += PALE * pow(abs(w2), 7) * (.5 + 1.3 * band(3));
    lay(c, col, lerp(smoothstep(0, .16, s) * .9, 1, q.full)); return c;
}
// Soap bubbles, in all colours there are.
float4 soap(At q)
{
    float4 c = 0; lay(c, lerp(PALE, MAIN, saturate(.12 + .30 * length(q.p + float2(.5, .7)))), q.full); float side = q.p.x < 0 ? -1 : 1;
    [unroll] for (int j = 0; j < 2; j++)
    {
        // Each has a room of its own that rises with it.
        float room = lerp(.40, j ? .52 : .78, q.full), col_ = floor(q.p.x / room + .5 * j), up = q.p.y / room + q.t * (.10 + .06 * hash(float2(col_, j + 80))) + hash(float2(col_, j + 90)) * 9; float4 r = hash4(float2(col_ + j * 50, floor(up))); float k = r.w * 40;
        [branch] if (r.y < .34 || (q.full < .5 && (j || abs(col_ + .5) * room < view.z - room))) continue;
        float R = lerp(.20, .40, r.z) * room * (1 + .14 * band((uint)k % 5)); float2 at_ = (.5 - R / room) * (r.xy * float2(1, 3) - float2(.5, 2)) * float2(1.4, .9); at_ = clamp(at_, R / room - .48, .48 - R / room);
        float2 v = (float2(frac(q.p.x / room + .5 * j), frac(up)) - .5 - at_) * room / R; v *= 1 + .03 * sin(atan2(v.y, v.x) * 2 + q.t * 1.1 + k) * (1 + 3 * hit.x); float d2 = dot(v, v); [branch] if (d2 > 1.05) continue;
        float l = sqrt(d2), edge = pow(l, 3), film = noise(v * 1.4 + float2(0, q.t * .22) + k * 5) * .9 + v.y * .35 + edge * .7; float3 col = lerp(lerp(MAIN, SPARK, .5 + .5 * sin(film * 9)), PALE, .5 + .5 * sin(film * 9 + 2.1)); float in__ = in_((l - 1) * R);
        lay(c, col, in__ * (.13 + .72 * edge)); lay(c, PALE, in__ * (.9 * smoothstep(.13, .05, length((v - float2(-.45, -.50)) * float2(1, 1.5))) + .5 * smoothstep(.10, .02, length(v - float2(.50, .55))))); lay(c, PALE, in_(abs(l - .985) * R - .002) * .8);
    }
    return c;
}
// Balls of polished glass. Each shows the whole world upside down, and mirrors it at its edge.
float4 orbs(At q)
{
    float4 c = 0; lay(c, lerp(lerp(PALE, MAIN, saturate(.5 + .55 * q.p.y)), SECOND, saturate(q.p.y - .45)), q.full);
    // The largest hangs in the middle, on rings of light, and the others go around it.
    [branch] if (q.full > .5)
    {
        lay(c, behind_(q, SECOND, MAIN, PALE, 0), .7); float R = .40 + .05 * low.x + .05 * hit.x; float2 v = q.p / R; float d2 = dot(v, v), l = sqrt(d2), A = atan2(v.y, v.x) / TAU + .5; [unroll] for (int m = 0; m < 4; m++) { float R2 = 1.28 + .34 * m, on = band(m), n = 48 + 16 * m, f = abs(frac(A * n + q.t * (.4 + .1 * m) * (m & 1 ? 1 : -1)) - .5); lay(c, m & 1 ? PALE : SPARK, (.25 + .85 * on) * in_((abs(l - R2) - .030 - .09 * on) * R) * smoothstep(.36, .28, f)); }
        glow(c, SPARK, .55 * exp(-max(l - 1, 0) * 3.4) * step(1, l) * (.4 + low.x)); [branch] if (d2 < 1.02) { float z = sqrt(saturate(1 - d2)); float3 n = float3(v.x, -v.y, -z); n = normalize(n + .10 * low.x * sin(v.yxx * 9 + q.t * 3)); float3 m = reflect(float3(0, 0, 1), n); float e2 = pow(1 - z, 2.2), bands = sin((v.y + .25 * sin(v.x * 2.4 + q.t * .6)) * 9 - q.t * 1.1); lay(c, lerp(lerp(sky(m), lerp(MAIN, SPARK, .5 + .5 * bands), .38), PALE, .75 * e2) + PALE * .9 * smoothstep(.20, .05, length((v - float2(-.38, -.46)) * float2(1, 1.4))), in_((l - 1) * R)); }
    }
    float2 e = float2(view.z - .10, .92) * lerp(1, .90, q.full); float first = floor(frac((atan2(q.p.y / e.y, q.p.x / e.x) - q.t * .045) / TAU) * 10);
    [loop] for (int j = -1; j < 2; j++)
    {
        float k = first + j; k += k < 0 ? 10 : k > 9 ? -10 : 0; float4 r = hash4(float2(k, 71)); float a = (k + .25 + r.x * .5) / 10 * TAU + q.t * .045, big = lerp(.10, .22, r.z) * lerp(.85, 1.25, q.full) * (1 + .20 * band((uint)k % 5) + .08 * hit.x);
        float2 at_ = float2(cos(a), sin(a)) * e + .05 * sin(q.t * (.4 + .3 * r.y) + r.w * float2(9, 7)), v = (q.p - at_) / big; float d2 = dot(v, v);
        glow(c, SPARK, .22 * exp(-max(d2 - 1, 0) * 2.2) * step(1, d2) * (.35 + band((uint)k % 5)) * lerp(1, .4, q.full)); [branch] if (d2 > 1.06) continue;
        float z = sqrt(saturate(1 - d2)); float3 n = float3(v.x, -v.y, -z), m = reflect(float3(0, 0, 1), n); float edge = pow(1 - z, 2.5); float3 thru = sky(normalize(float3(-v.x * 1.3, v.y * 1.3, z + .25)));
        lay(c, lerp(thru * .92, sky(m), .18 + .82 * edge) + PALE * .9 * smoothstep(.20, .06, length((v - float2(-.38, -.46)) * float2(1, 1.4))), in_((sqrt(d2) - 1) * big));
    }
    return c;
}
// Metal that flows.
float melt(float2 p, float t) { return sin(p.x * 1.7 + t * .30 + 1.2 * sin(p.y * 1.3 - t * .20)) + .60 * sin(p.y * 2.9 + t * .25 + 1.4 * sin(p.x * 1.1 + t * .15)) + (.16 + .22 * low.x) * sin(p.x * 4.3 + p.y * 3.1 - t * .55); }
float4 chrome(At q)
{
    float here = rim(q, .17); [branch] if (here < .004) return 0; float t = q.t * 1.3; float2 p = q.p * 1.25; float h = melt(p, t); const float e = .012;
    float2 g = float2(melt(p + float2(e, 0), t) - h, melt(p + float2(0, e), t) - h) / e; float3 n = normalize(float3(-g.x * .42, g.y * .42, -1)), m = reflect(float3(0, 0, 1), n);
    float3 col = sky(normalize(float3(m.x, m.y + .12 * h, m.z))); col = lerp(col, SPARK, .22 * saturate(.5 + .5 * sin(h * 3 + t))); return float4(saturate(col), 1) * here * .97;
}
// Tubes of light, one for every part of the sound, on a floor that is still wet.
float3 tubes(float2 p, float h, float full)
{
    float w = view.z * 2 / 24, x = (p.x + view.z) / w, i = floor(x), u = abs(frac(x) - .5), y = h - p.y; uint k = (uint)abs(i - 11.5) * 2; float tall = .03 + level(k) * lerp(.24, .98, full);
    float d = length(float2(max(u - .13, 0) * w, max(max(y - tall, -y), 0))); return lerp(MAIN, SPARK, saturate(y / lerp(.26, .9, full))) * 1.1 * exp(-d * lerp(80, 40, full)) + PALE * saturate(.5 - (d - .002) / px()) * .95;
}
float4 neon(At q)
{
    float4 c = 0; float h = lerp(.80, .44, q.full), s = q.p.y - h; lay(c, lerp(MAIN, SECOND, saturate(.30 + abs(s) * 1.1)) * .72, q.full); float3 l;
    [branch] if (s < 0) l = tubes(q.p, h, q.full); else { float w = noise(float2(q.p.x * 7, s * 34 + q.t * 1.7)) - .5; l = tubes(float2(q.p.x + w * (.02 + .16 * s), h - s * 1.1), h, q.full) * (.62 - .5 * saturate(s * 1.6)) * (.75 + .5 * noise(float2(q.p.x * 22, s * 60))); }
    [branch] if (q.full < .5) l *= smoothstep(h - .32, h - .16, q.p.y); c.rgb += l; c.a = saturate(c.a + max(l.r, max(l.g, l.b)) * .8); return c;
}
// Cut glass, turned slowly in the light.
float4 crystal(At q)
{
    float here = rim(q, .19); [branch] if (here < .004) return 0; float r = length(q.p), a = abs(frac(atan2(q.p.y, q.p.x) / TAU * 8 + q.t * .05) - .5) / 8 * TAU; float2 v = r * float2(cos(a), sin(a)) * .82 - float2(.42 + .06 * sin(q.t * .2), 0), n = 0; float e = 9, z = 1;
    [unroll] for (int k = 0; k < 5; k++) { float2 cut = abs(v); e = min(e, min(cut.x, cut.y) * z); n += sign(v) * float2(.55, .42) / (1 + .7 * k); v = turn(cut - float2(.30, .21), .95 + .10 * sin(q.t * .13 + k * 1.7)) * 1.28; z /= 1.28; }
    float3 m = normalize(float3(n * (.85 + .25 * low.x), -.8)); float3 col = sky(turn(m.xy, q.t * .10).xyy * float3(1, 1, 0) + float3(0, 0, m.z)); float spark_ = pow(saturate(sin(dot(n, float2(37, 23)) + q.t * 1.4)), 14);
    col = lerp(col, lerp(SPARK, PALE, .5 + .5 * sin(n.x * 9 + n.y * 5)), .30) + PALE * spark_ * (.35 + hit.x); col = tame(lerp(col, PALE, .75 * smoothstep(.010, .002, e))); return float4(col, 1) * here * .97;
}
// A ball of mirrors, and its spots that wander over everything.
float4 disco(At q)
{
    float4 c = 0; float t = q.t * .5; lay(c, lerp(MAIN, SECOND, saturate(.15 + .5 * length(q.p))), q.full); float here = rim(q, .50);
    [unroll] for (int k = 0; k < 2; k++)
    {
        float s = k ? -1 : 1; float2 g = float2(atan2(q.p.x, q.p.y * s + 2.2) * 9 + t * s, length(q.p + float2(0, 2.2 * s)) * 4.4); float4 r = hash4(floor(g) + k * 41); float2 v = frac(g) - .5 - (r.xy - .5) * .35; float d = length(turn(v, .5) * float2(1, 1.5));
        float on = step(.38, r.z) * (.35 + .85 * band((uint)(r.w * 5)) + .3 * hit.x) * here; lay(c, lerp(SPARK, PALE, .3 + .7 * r.w), on * .85 * smoothstep(.26, .19, d)); glow(c, SPARK, on * .16 * exp(-d * 5));
    }
    float R = .64 * (1 + .03 * hit.x), l = length(q.p) / R; [branch] if (q.full > .5 && l < 1.35)
    {
        glow(c, PALE, .30 * exp(-abs(l - 1) * 9) * step(1, l)); float z = sqrt(saturate(1 - l * l)); float la = asin(clamp(-q.p.y / R, -1, 1)), lo = atan2(q.p.x / R, z) + t * .5; float2 g = float2(lo * 9 * max(cos(floor(la * 8 + .5) / 8), .15), la * 8 + .5), f = abs(frac(g) - .5); float2 i = floor(g);
        float3 n = normalize(float3(q.p.x / R, -q.p.y / R, -z) + (hash4(i).xyz - .5) * .30), m = reflect(float3(0, 0, 1), n); float3 col = sky(m) * (.62 + .5 * hash(i + 7)) + PALE * step(.90 - .12 * hit.x, hash(i + floor(t * 6) * .37)); lay(c, lerp(col, GROUND, smoothstep(.40, .47, max(f.x, f.y))), in_((l - 1) * R));
    }
    return c;
}
// Every beat sends one up.
float4 fireworks(At q)
{
    float4 c = 0; float here = rim(q, .56), wet = 1;
    // Over a town by the water, and more of them the livelier it gets.
    [branch] if (q.full > .5)
    {
        float shore = .56; float2 p = q.p; [flatten] if (p.y > shore) { p.y = 2 * shore - p.y; p.x += .018 * sin(q.p.y * 70 + q.t * 3) * saturate((q.p.y - shore) * 6); wet = .5; } lay(c, lerp(lerp(GROUND, SECOND, .55), lerp(MAIN, SPARK, .25), smoothstep(-.7, shore, p.y)), 1); lay(c, PALE, .55 * exp(-(shore - p.y) * 5));
        [loop] for (int j = 0; j < 7; j++)
        {
            float speed = .42 + .05 * j, clock = q.t * speed + j * .37 + 5, age = frac(clock) * 2.4, seed = floor(clock); float4 r = hash4(float2(seed, j + 211)); float on = .35 + 1.0 * band((uint)j % 5) + .5 * hit.x; float2 at_ = float2((r.x * 2 - 1) * view.z * .82, lerp(-.78, .12, r.y)); float open = 1 - exp(-age * 3.0), R = lerp(.26, .62, r.z) * open, n = r.w > .5 ? 34 : 22; float2 v = p - at_; float l0 = length(v); glow(c, PALE, wet * on * 1.1 * exp(-l0 * 8) * exp(-age * 6)); [branch] if (l0 > R * 1.2 + .25) continue;
            v.y -= .09 * age * age; float l = length(v), a = atan2(v.y, v.x) / TAU * n + r.w * 9, i = floor(a), u = (frac(a) - .5) / n * TAU * l, h = hash(float2(i, seed + j)); float far = R * (r.w > .5 ? .80 + .20 * h : .50 + .50 * h), die = saturate(1.7 - age * .85), w = .0035; float trail = w / (abs(u) + w) * smoothstep(far * .15, far, l) * step(l, far), head = exp(-length(float2(u, l - far)) * 70); float3 col = h < .5 ? SPARK : h < .8 ? PALE : lerp(MAIN, PALE, .3); glow(c, col, wet * on * die * (1.0 * trail + 1.9 * head * (.6 + .4 * sin(time.y * 34 + i * 7)))); glow(c, SPARK, wet * .22 * on * die * exp(-l * 5));
        }
        float x = q.p.x * 9, i = floor(x); float4 r = hash4(float2(i, 401)); float up = shore - .05 - .17 * r.x * r.x - .02 * step(.7, r.y); float2 g = float2(x * 6, p.y * 46); lay(c, lerp(INK, SECOND, .25), in_(up - p.y)); lay(c, PALE, .85 * step(up + .015, p.y) * step(.62, hash(floor(g))) * step(max(abs(frac(g.x) - .5), abs(frac(g.y) - .5)), .30) * wet); lay(c, SECOND, .35 * step(shore, q.p.y));
    }
    [unroll] for (int k = 0; k < 4; k++)
    {
        float age = ring[k].z; [branch] if (age > 2.2) continue; float4 r = hash4(float2(floor(ring[k].w * 4096), k + 11)); float2 at_ = float2((k % 2 ? -1 : 1) * view.z * lerp(.50, .92, r.z), lerp(-.80, lerp(.80, .35, q.full), r.y)), v = q.p - at_;
        float open = 1 - exp(-age * 3.4), R = lerp(.36, .72, q.full) * (.6 + .5 * ring[k].w) * open, l = length(v), n = 26; [branch] if (l > R * 1.25 + .05) continue; v.y -= .10 * age * age; l = length(v); float a = atan2(v.y, v.x) / TAU * n + r.w, i = floor(a), u = (frac(a) - .5) / n * TAU * l; float h = hash(float2(i, k + 3)), far = R * (.62 + .38 * h);
        float die = saturate(1.7 - age * 1.1), trail = exp(-abs(u) * 210) * smoothstep(far * .30, far, l) * step(l, far), head = exp(-length(float2(u, l - far)) * 90); float3 col = h < .45 ? SPARK : h < .8 ? PALE : MAIN;
        glow(c, col, here * die * (.8 * trail + 1.5 * head * (.6 + .4 * sin(time.y * 40 + i * 7)))); glow(c, PALE, here * .9 * exp(-l * 9) * exp(-age * 7));
    }
    return c;
}
// Lasers through mist, and the floor that throws them back.
float4 lasers(At q)
{
    float4 c = 0; float floor_ = lerp(2, .62, q.full); float2 p = q.p; float back = 1; [branch] if (p.y > floor_) { back = .45; p.y = 2 * floor_ - p.y; p.x += .02 * sin(q.p.y * 70 + q.t * 4); }
    lay(c, lerp(SECOND, MAIN, .25 + .35 * low.x), q.full); lay(c, PALE, q.full * .22 * exp(-sq((q.p.y - floor_) * 6))); float here = rim(q, .52), fog = .55 + .75 * noise(p * 2.3 + float2(q.t * .25, 0)), beat = fmod(hit.w, 16); p.x = abs(p.x);
    [unroll] for (int s = 0; s < 2; s++)
    {
        float2 v = p - (s ? float2(view.z * .98, -1.02) : float2(view.z * 1.02, lerp(1.02, .60, q.full))); float a = atan2(v.y * (s ? 1 : -1), -v.x), l = length(v), open = .16 + .10 * hash(float2(beat, s)) + .05 * sin(q.t * .6), x = a / open - .4 * sin(q.t * .35 + s * 2), i = clamp(floor(x + .5), 0, 6), off = (x - i) * open * l;
        float on = (.35 + .8 * band((uint)i % 5) + .5 * hit.x) * step(.25, hash(float2(i + s * 9, beat))) * fog * back * here; float3 col = fmod(i, 2) < 1 ? SPARK : lerp(MAIN, PALE, .35);
        glow(c, col, on * .50 * exp(-abs(off) * 34)); lay(c, PALE, on * exp(-sq(off * 170)));
    }
    return c;
}
// ---- What is made of itself, and what lets go ----
// Each part of these looks like the whole, however near one comes.
// Where all colours are allowed they take them: the same light and the same shade, only another colour. Elsewhere nothing changes.
float3 any_(float3 c, float x) { [branch] if (WILD < .004) return c; float top = max(max(c.r, max(c.g, c.b)), 1e-4), full = 1 - min(c.r, min(c.g, c.b)) / top; return lerp(c, top * lerp(1, hue(x + time.y * .015), saturate(full * 1.1 + .18)), WILD); }
// A flake of ice: every arm carries arms, and they in turn. It has the size 1; `s` makes it one of a kind.
float flake(float2 p, float s)
{
    float l = length(p), a = abs(frac(atan2(p.y, p.x) / TAU * 6 + .5) - .5) / 6 * TAU, d; p = l * float2(cos(a), sin(a)); d = seg(p, 0, float2(.98, 0)) - .016;
    [unroll] for (int k = 0; k < 4; k++)
    {
        float x = .22 + .19 * k + .05 * hash(float2(k, s)), L = (.44 - .085 * k) * (.55 + .6 * hash(float2(k + 7, s))); float2 b = p - float2(x, 0), v = float2(b.x * .5 + b.y * .866, abs(b.y * .5 - b.x * .866));
        d = min(d, seg(v, 0, float2(L, 0)) - .012); d = min(d, seg(v - float2(L * .52, 0), 0, L * float2(.21, .36)) - .009); d = min(d, seg(v - float2(L * .78, 0), 0, L * float2(.12, .21)) - .007);
    }
    return d;
}
float4 snow(At q)
{
    float4 c = 0; float t = q.t, here = rim(q, .46);
    [branch] if (q.full > .5)
    {
        lay(c, lerp(lerp(SECOND, MAIN, saturate(.55 + .5 * q.p.y)), GROUND, .45 * saturate(-q.p.y)), 1); float R = .84 * (1 + .05 * low.x); float2 v = turn(q.p, t * .07) / R; float d = flake(v, floor(time.y / 40)) * R;
        glow(c, SPARK, .42 * exp(-max(d, 0) * 16) * (.45 + .8 * low.x)); lay(c, lerp(PALE, SPARK, .35 * length(v)), in_(d) * (.55 + .45 * level((uint)(length(v) * 22))));
    }
    [branch] if (here < .004) return c;
    [unroll] for (int k = 0; k < 3; k++)
    {
        float z = 1.5 + 1.1 * k; float2 g = q.p * z; g.x += k * 5.3 + .25 * sin(t * .3 + k * 2 + g.y); float col_ = floor(g.x); g.y -= t * (.13 + .09 * hash(float2(col_, k + 3))); float4 r = hash4(float2(col_, floor(g.y)) + k * 23.0); [branch] if (r.w < .36) continue;
        float R = (.20 + .15 * r.z) * (1 + .22 * band((uint)(r.x * 5))) / z; float2 v = turn((frac(g) - .5 - (r.xy - .5) * float2(.3, .3)) / z, t * (.25 * r.y - .12) + r.z * 9); [branch] if (dot(v, v) > R * R * 1.5) continue;
        float d = flake(v / R, floor(r.y * 90)) * R; glow(c, SPARK, here * .26 * exp(-max(d, 0) * 46) * sq(saturate(1 - dot(v, v) / (R * R * 1.4))) * (.4 + low.y)); lay(c, r.z < .5 ? PALE : lerp(PALE, MAIN, .45), in_(d) * here);
    }
    c.rgb = any_(c.rgb, length(q.p) * .32 - .06 * q.p.y); return c;
}
// The plane of numbers that never escape, for one that wanders along the edge of all of them.
float4 julia(At q)
{
    float here = rim(q, .40); [branch] if (here < .004) return 0; float t = q.t * .10, a = t + .5 * sin(t * .7), k = 1.055 + .030 * low.x + .012 * own.z; float2 c0 = k * float2(.5 * cos(a) - .25 * cos(2 * a), .5 * sin(a) - .25 * sin(2 * a)), z = turn(q.p, .3 * sin(t * .9)) * lerp(.86, .98 + .16 * sin(t * 1.3), q.full); float n = 0, near = 9, line_ = 9;
    [loop] for (int i = 0; i < 44; i++) { z = float2(z.x * z.x - z.y * z.y, 2 * z.x * z.y) + c0; float m = dot(z, z); near = min(near, m); line_ = min(line_, abs(z.x * z.y)); if (m > 60) break; n += 1; }
    float m = dot(z, z), u = m > 60 ? n + 1 - log2(log2(m) * .5) : 0, x_; float3 col;
    [branch] if (m > 60) { float w = log2(max(u, 0) + .6) * 1.6 - q.t * .12; col = lerp(lerp(SECOND, MAIN, .5 + .5 * sin(w * 2.6)), lerp(SPARK, PALE, .5 + .5 * sin(w * 1.7 + 1)), smoothstep(3, 24, u)); col *= .55 + .60 * smoothstep(0, 16, u) + .28 * lerp(level((uint)(u * 2) % 24), level((uint)(u * 2 + 1) % 24), smoothstep(0, 1, frac(u * 2))); col = lerp(col, lerp(col * .55, PALE, .35), .5 * smoothstep(-.2, .2, sin(atan2(z.y, z.x))) * smoothstep(2, 9, u)); col += lerp(SPARK, PALE, .5) * .55 * smoothstep(14, 40, u) * (.4 + hit.x); x_ = w * .22; }
    else { float w = -log2(near + 1e-6); col = lerp(lerp(SECOND, MAIN, .5 + .5 * sin(w * 1.1 - q.t * .5)), lerp(SPARK, PALE, .5 + .5 * sin(w * .7 + q.t * .3)), smoothstep(3.5, 11, w + 2.5 * low.x)) * (.70 + .30 * band((uint)w % 5)); col = lerp(col, PALE, .30 * exp(-sqrt(line_) * 60)); x_ = w * .13; }
    return float4(any_(tame(col), x_), 1) * here * .97;
}
// A tree whose every branch is a tree, in the evening, with a light in each of its tips.
float4 tree(At q)
{
    float4 c = 0; float t = q.t, ground_ = lerp(1.02, .80, q.full), e = px(); float2 p = q.p; [branch] if (q.full > .5) { lay(c, dusk(p, ground_), 1); lay(c, lerp(GROUND, SECOND, .35), in_(ground_ + .025 * sin(p.x * 2.1 + 1) - p.y)); } else { p.x = abs(p.x) - (view.z - .30); [branch] if (abs(p.x) > .75 || p.y < .05) return c; }
    float S = lerp(.64, 1.20, q.full), s = 1, d = 9, tip = 9; float2 v = float2(p.x, ground_ - p.y) / S; float wide = .030; int far = 9;
    [unroll] for (int k = 0; k < far; k++)
    {
        float L = .36 - .010 * k; d = min(d, (seg(v, 0, float2(0, L)) - wide * (1 - .30 * saturate(v.y / L))) / s); v.y -= L; v = turn(v, .16 * sin(k * 2.4 + 1) + (.040 + .028 * k) * sin(t * (.55 + .05 * k) + k * 1.3) * (.5 + low.x)); if (k == far - 1) tip = length(v) / s;
        v.x = abs(v.x); v = turn(v, (.42 + .11 * sin(t * .17 + k) + .05 * low.y)) * 1.34; s *= 1.34; wide *= .98;
    }
    d *= S; tip *= S; lay(c, lerp(GROUND, INK, .5), in_(d)); float on = level((uint)(abs(atan2(p.x, ground_ - p.y)) * 9 + hash(floor(v * .5)) * 6) % 24); lay(c, lerp(SPARK, PALE, .25 + .6 * on), in_(tip - .011 * S * (.7 + .9 * on))); glow(c, SPARK, .55 * exp(-max(tip, 0) * 34) * (.25 + on)); c.rgb = any_(c.rgb, .30 * length(p - float2(0, ground_)) + .08 * p.x); return c;
}
// Space folded onto itself like paper, and light that runs along the folds.
float4 mandala(At q)
{
    float here = rim(q, .38); [branch] if (here < .004) return 0; float4 c = 0; float t = q.t * .30, l = length(q.p), N = 12, a = abs(frac(atan2(q.p.y, q.p.x) / TAU * N + t * .10) - .5) / N * TAU; float2 v = l * float2(cos(a), sin(a)); lay(c, lerp(lerp(MAIN, SECOND, .55 + .3 * sin(l * 5 - t * 2)), GROUND, .40 * saturate(l * .6)), .95); float z = 1, e = 9; const float S = lerp(.95, .86, q.full); float2 p = v * S;
    [unroll] for (int k = 0; k < 6; k++)
    {
        p = abs(p) - float2(.46 + .07 * sin(t * .9 + k), .20 + .05 * cos(t * .7 + k * 2)); p = turn(p, .62 + .22 * sin(t * .37 + k * .8)) * 1.30; z *= 1.30; float r = length(p), ring__ = abs(r - .34 - .10 * band((uint)k % 5)) / z / S, line_ = min(abs(p.x), abs(p.y)) / z / S + step(1.3, r) * .02; uint n = (uint)(l * 14 + k * 3) % 24;
        float3 col = k % 3 == 0 ? SPARK : k % 3 == 1 ? PALE : lerp(MAIN, PALE, .3); float on = .28 + 1.1 * level(n) + .35 * hit.x; glow(c, col, on * .17 * exp(-ring__ * 62)); lay(c, col, on * in_(ring__ - .0028)); glow(c, MAIN, .10 * exp(-line_ * 70) * on); lay(c, lerp(MAIN, col, .5), .7 * in_(line_ - .0012));
    }
    float run = exp(-sq((frac(l * .55 - time.y * .22 - hit.x * .04) - .5) * 9)); c.rgb *= .80 + .80 * run * (.45 + .8 * low.x); c.rgb = any_(tame(c.rgb), l * .62 - t * .12); return c * here;
}
// Triangles in triangles, and one falls into them for ever.
float4 gasket(At q)
{
    float here = rim(q, .42); [branch] if (here < .004) return 0; float t = q.t; float2 p = turn(q.p, t * .10); float l = length(p) + 1e-4, a = atan2(p.y, p.x) / TAU * 6, sector = floor(a); a = abs(frac(a) - .0) / 6 * TAU; p = l * float2(cos(a), sin(a));
    // In these two the sector is a corner, and the triangle has the sides 1.
    float2 u = float2(p.x - p.y * .57735, p.y * 1.1547); float s = u.x + u.y, down = t * .42, lg = log2(s) + down, n = ceil(lg); u *= exp2(down - n) ; float unit = exp2(n - down); float d = 9, size = 1; int deep = 0; bool in__ = false;
    [loop] for (int k = 0; k < 6; k++) { size *= .5; if (u.x >= size) u.x -= size; else if (u.y >= size) u.y -= size; else if (u.x + u.y >= size) { d = min(min(size - u.x, size - u.y), u.x + u.y - size); in__ = true; deep = k; break; } }
    float4 r = hash4(float2(n, deep * 7 + sector)); float3 col = r.x < .30 ? SPARK : r.x < .60 ? PALE : r.x < .85 ? MAIN : lerp(MAIN, PALE, .5); float on = level((uint)(r.y * 24)), real = d * unit * .866; float4 c = 0; lay(c, lerp(SECOND, GROUND, .35), 1);
    [branch] if (in__) { float edge = saturate(.5 + (real - .004) / px()), wave = exp(-sq((frac(lg * .5 - time.y * .55) - .5) * 5)); lay(c, col * (.36 + .62 * on + .45 * wave * (.4 + hit.x)), edge); glow(c, col, .65 * exp(-real * 46) * edge * (.3 + low.x)); lay(c, PALE, .8 * exp(-sq((real - .008) / max(px(), .0035))) * (.35 + .65 * on)); }
    glow(c, lerp(SPARK, PALE, .5), .85 * exp(-l * (6.5 - 2 * hit.x)) * q.full); c.rgb = any_(tame(c.rgb), r.z * .55 + lg * .16); return c * here;
}
// A star lets go of everything it has.
float4 burst(At q)
{
    float t = q.t, l = length(q.p) + .002, ang = q.a * TAU; float4 c = 0; float deep = q.full > .5 ? log(l) : -q.d * 2.6, reach = lerp(smoothstep(.60, .10, q.d), 1, q.full); [branch] if (reach < .004) return 0; if (q.full > .5) ang = atan2(q.p.y, q.p.x);
    lay(c, lerp(MAIN, SECOND, saturate(.10 + l * .75)) * .85, q.full); float3 light = 0;
    [unroll] for (int k = 0; k < 3; k++)
    {
        float N = 22 + 17 * k, x = (ang / TAU + .5) * N, i = floor(x), f = frac(x) - .5; float4 r = hash4(float2(i, k * 13 + 1)); float go_ = frac(deep * (.42 + .1 * k) - t * (.42 + .34 * r.x) + r.y * 7), on = band((uint)(r.z * 5)), wide = lerp(.10, .34, r.w) * (.6 + .7 * on);
        float s = smoothstep(wide, wide * .15, abs(f + .10 * sin(deep * 5 + r.y * 9))) * pow(go_, 3.2) * smoothstep(1, .90, go_) * step(.22, r.w); light += (r.x < .4 ? SPARK : r.x < .75 ? PALE : MAIN) * s * (.45 + 1.15 * on);
    }
    // Every beat is a front that runs outwards, or inwards from the rim.
    [unroll] for (int j = 0; j < 4; j++) { float age = ring[j].z; [branch] if (age > 1.5) continue; float R = q.full > .5 ? age * 1.75 : age * .55, w = (q.full > .5 ? l : q.d) - R, rough = .05 * sin(ang * 9 + j * 3) + .03 * sin(ang * 23 - t * 3); w += rough * lerp(.3, 1, q.full); float die = sq(saturate(1 - age / 1.5)) * ring[j].w; light += (SPARK * 1.3 * exp(-abs(w) * 15) + PALE * .9 * exp(-sq(w * 34))) * die; }
    float core = exp(-l * (4.6 - 1.5 * hit.x - 1.2 * low.x)) * q.full; light += lerp(SPARK, PALE, saturate(core * 1.4)) * core * 2.0; light *= reach; c.rgb += light; c.a = saturate(c.a + max(light.r, max(light.g, light.b)) * .85); c.rgb = any_(tame(c.rgb), deep * .22 + .10 * sin(ang * 3) - t * .05); return c;
}
// Clouds, and what strikes out of them with the beat. A bolt is as ragged in the small as it is in the large.
float ragged(float y, float s) { float x = 0, a = .20, f = 1.7; [unroll] for (int k = 0; k < 5; k++) { x += a * (noise(float2(y * f + s * 7.1, s * 3.3 + k * 11)) * 2 - 1); a *= .52; f *= 2.15; } return x; }
float4 storm(At q)
{
    float4 c = 0; float t = q.t, ground_ = lerp(1.4, .74, q.full); float2 p = q.p; float up = saturate((1 - p.y) * .5), mist = noise(p * float2(1.3, 2.1) + float2(t * .16, 0)); mist = .62 * noise(p * float2(1.5, 2.6) + mist * 1.6 + float2(t * .11, t * .02)) + .38 * noise(p * float2(3.7, 5.2) + mist * 2 - float2(t * .15, 0)); float cloud = smoothstep(.30, .72, mist + lerp(.75 * up * up - .42, .62 * up - .22, q.full));
    float here = lerp(saturate(rim(q, .46)), 1, q.full); [branch] if (here < .004) return 0; lay(c, lerp(lerp(SECOND, MAIN, .30 + .55 * saturate(p.y + .5)), PALE, .50 * smoothstep(-.3, .8, p.y)), q.full); float3 light = 0; float flash = 0;
    [unroll] for (int j = 0; j < 4; j++)
    {
        float age = ring[j].z; [branch] if (age > .95) continue; float s = floor(ring[j].w * 4096) + j * 17, die = saturate(1 - age / .95); die = die * (.80 + .20 * sin(time.y * 71 + j)) * saturate(ring[j].w * 1.3 + .25); float4 r = hash4(float2(s, j + 5)); float side = (j % 2 ? 1 : -1), x0 = side * view.z * lerp(.62 + .30 * r.x, .10 + .72 * r.x, q.full);
        float2 v = float2(p.x - x0, p.y + 1); float till = lerp(1.5 + .5 * r.y, ground_ + 1, q.full), y = min(v.y, till), x = ragged(y, s) * smoothstep(0, .35, y + .05), d = abs(v.x - x) + max(v.y - till, 0) * 3; float path = d * .72; float3 b = PALE * exp(-sq(path / lerp(.0060, .0095, q.full))) * 1.9 + SPARK * (.70 * exp(-path * 30) + .30 * exp(-path * 7));
        [unroll] for (int m = 0; m < 3; m++) { float y0 = till * (.20 + .24 * m + .12 * hash(float2(s, m + 20))), w = v.y - y0, long_ = .30 + .25 * hash(float2(s, m + 30)); [branch] if (w < 0 || w > long_) continue; float way = hash(float2(s, m + 40)) < .5 ? -1 : 1, x2 = ragged(y0, s) + way * w * (.65 + .4 * r.z) + .7 * (ragged(w * 1.9 + 5 + m, s + 9) - ragged(5 + m, s + 9)), d2 = abs(v.x - x2) * .7; float thin = 1 - w / long_; b += (PALE * exp(-sq(d2 / .0042)) + SPARK * .34 * exp(-d2 * 48)) * thin; }
        light += b * die; flash += die * exp(-abs(p.x - x0) * 1.3) * (.35 + .65 * up);
    }
    float thick = noise(p * float2(1.5, 2.6) + mist * 1.6 + float2(t * .11 - .10, t * .02 - .16)); float3 lit = lerp(lerp(INK, GROUND, .75), lerp(SECOND, MAIN, .45 * low.x), saturate(.10 + 2.4 * (mist - thick * .62))) + lerp(MAIN, PALE, .55) * flash * 1.5 * mist * mist; lay(c, lit, cloud * lerp(.92, .96, q.full) * here); c.rgb += lerp(SPARK, PALE, .4) * flash * .13 * here * lerp(.5, 1, q.full); light *= here * (1 - .40 * cloud * up); c.rgb += light; c.a = saturate(c.a + max(light.r, max(light.g, light.b)));
    [branch] if (q.full > .5 && p.y > ground_ - .10) { float h = ground_ + .03 * sin(p.x * 3 + 1) + .05 * ragged(p.x * .8 + 9, 3); lay(c, lerp(INK, SECOND, .22 + .5 * flash * .3), in_(h - p.y)); }
    float fall = frac((p.y + p.x * .22) * .8 - t * 2.2 + hash(float2(floor((p.x - p.y * .22) * 46), 3)) * 5); c.rgb += PALE * .16 * pow(fall, 14) * here * step(.55, hash(float2(floor((p.x - p.y * .22) * 46), 8))) * (.4 + band(4)); c.rgb = any_(tame(c.rgb), .62 + .16 * p.x + .12 * p.y); return c;
}
// Glass that has just been broken, and every beat breaks it again.
float4 shards(At q)
{
    float here = rim(q, .44); [branch] if (here < .004) return 0; float t = q.t, l = length(q.p) + .003, deep = log(l), a = atan2(q.p.y, q.p.x); const float N = 13; float2 g = float2(a / TAU * N + .55 * deep, deep * 1.25 - t * .30), i = floor(g), f = frac(g), v = 0, id = 0; float d1 = 9, d2 = 9;
    [unroll] for (int k = 0; k < 9; k++) { float2 o = float2(k % 3 - 1, k / 3 - 1), n = i + o, w = float2(fmod(n.x + N * 2, N), n.y), h = hash4(w + 3).xy, r = o + .5 + (h - .5) * .82 - f; float d = dot(r, r); if (d < d1) { d2 = d1; d1 = d; v = r; id = w; } else d2 = min(d2, d); }
    float2 way = 0; float edge = 9; [unroll] for (int j = 0; j < 9; j++) { float2 o = float2(j % 3 - 1, j / 3 - 1), n = i + o, w = float2(fmod(n.x + N * 2, N), n.y), h = hash4(w + 3).xy, r = o + .5 + (h - .5) * .82 - f, k = r - v; float s = dot(k, k); if (s > .001) edge = min(edge, dot(.5 * (v + r), k / sqrt(s))); }
    float4 r = hash4(id + 21); float on = level((uint)(r.x * 24)), gap = .004 + .070 * own.z + .018 * low.x + .022 * r.y * r.y, real = (edge - gap) * l * .52; float3 n = normalize(float3((r.yz - .5) * 1.7 + .25 * float2(sin(t * (.6 + r.w) + r.x * 9), cos(t * (.5 + r.x) + r.y * 9)) - v * .35, -.85)), m = reflect(float3(q.p * .35, 1), n);
    float4 c = 0; float3 hot = lerp(SPARK, PALE, .35); lay(c, lerp(SPARK, PALE, saturate(.25 + .6 * low.x + .4 * hit.x - .25 * l)), 1); float3 col = lerp(sky(normalize(float3(m.x, -m.y, m.z))), r.w < .35 ? SPARK : r.w < .72 ? MAIN : r.w < .88 ? SECOND : PALE, .52) * (.50 + .50 * r.y) + PALE * on * on * .55;
    lay(c, col, in_(-real)); lay(c, PALE, .85 * exp(-sq((real - .006) / max(px() * 1.2, .004))) * step(0, real)); glow(c, hot, 1.3 * exp(-l * (5.5 - 2.2 * hit.x)) * q.full); c.rgb = any_(tame(c.rgb), r.x + .10 * deep); return c * here * .98;
}
// ---- Deep ----
// Rooms one looks into, for the whole screen alone: a ray for every dot, and what it meets. Where the ground is a mirror, the
// room is simply folded at it, so what is mirrored costs nothing.
// ---- Machines that never were, and what is made of circles and lines ----
// Fills the screen, or on the desktop its rim.
float4 whole(At q, float3 col, float x) { return float4(any_(tame(col), x), 1) * lerp(smoothstep(.60, .12, q.d), 1, q.full); }
// Deep, slowly moving light behind things, from one colour into another.
float3 deep_(At q, float lift_)
{
    float n = noise(q.p * 1.1 + float2(q.t * .05, -q.t * .04)), r = length(q.p) / view.z;
    return lerp(lerp(SECOND, MAIN, saturate(.35 + .75 * (n - .5) - .35 * q.p.y)), GROUND, saturate(.02 + .55 * r)) * (.74 + .30 * low.x + lift_);
}
// Points of light that drift past, near and far.
float dust(float2 p, float t)
{
    float s = 0;
    [unroll] for (int k = 0; k < 2; k++) { float2 g = p * (4.5 + 4 * k) + float2(t * .10 * (k + 1), -t * .07) + k * 7.7; float4 r = hash4(floor(g) + k * 31); float d = length(frac(g) - .5 - (r.xy - .5) * .7); s += step(.62, r.z) * exp(-d * d * lerp(160, 420, r.w)) * (.35 + .65 * sq(sin(time.y * (.5 + r.w) + r.x * 20))); }
    return s;
}
// How far it is to the figure that two swings draw together, and where on it that is. Every x is met 2 `m` times and every y
// 2 `n` times, so nothing has to be walked along.
float2 figure(float2 p, float2 size, int m, int n, float a, float b)
{
    float2 best = float2(9, 0), v = p / size, g = asin(clamp(v, -.9999, .9999));
    [loop] for (int i = 0; i < 2 * m; i++) { float u = ((i & 1 ? 3.14159265 - g.x : g.x) + (i / 2) * TAU - a) / m, s, c; sincos(u * n + b, s, c); float slope = c * n * size.y / (cos(u * m + a) * m * size.x + 1e-4), e = p.y - s * size.y, d = max(length(float2(p.x - clamp(p.x, -size.x, size.x), e / sqrt(1 + slope * slope))), (abs(e) - .16) * .6); if (d < best.x) best = float2(d, u); }
    [loop] for (int j = 0; j < 2 * n; j++) { float u = ((j & 1 ? 3.14159265 - g.y : g.y) + (j / 2) * TAU - b) / n, s, c; sincos(u * m + a, s, c); float slope = c * m * size.x / (cos(u * n + b) * n * size.y + 1e-4), e = p.x - s * size.x, d = max(length(float2(p.y - clamp(p.y, -size.y, size.y), e / sqrt(1 + slope * slope))), (abs(e) - .16) * .6); if (d < best.x) best = float2(d, u); }
    return best;
}
// An oscilloscope draws what it hears, and its screen glows on for a while.
float4 scope(At q)
{
    float2 p = lerp(float2(q.p.x, (q.p.y - .60) * 2.4), q.p, q.full); p *= 1 + .045 * dot(p, p) * q.full; float t = q.t * .42; p.y += .05 * (noise(float2(p.x * 9 + q.t * 3, 3)) - .5) * (band(3) + hit.x);
    float2 one = figure(p, float2(lerp(1.6, 1.30, q.full), .74) * (.92 + .10 * low.x + .07 * hit.x), 3, 2, t, t * .61), two = figure(p, float2(1.58, .88) * (.94 + .08 * band(2)), 2, 5, -t * .8, t * .37); float m = one.x, m2 = two.x, u_ = one.y;
    float head = exp(-frac(time.y * .55 - u_ / TAU) * 2.6), w = .0085 + .006 * hit.x; float3 col = lerp(GROUND, lerp(SECOND, MAIN, .25), .55 + .35 * noise(p * 1.4 + t * .2)) * (.80 + .35 * low.x) * (1 - .18 * dot(p, p) * q.full);
    float2 g = abs(frac(p * 5) - .5), fine = abs(frac(p * 25) - .5); float lines = smoothstep(.5 - 7 * px(), .5, max(g.x, g.y)), ticks = smoothstep(.40, .5, fine.x) * step(abs(p.y), .018) + smoothstep(.40, .5, fine.y) * step(abs(p.x), .018); col += MAIN * (lines * .30 + ticks * .55);
    col += lerp(MAIN, SECOND, .3) * (pow(w / (m2 + w), 1.15) * .85 + .20 * exp(-m2 * 9)); col = lerp(col, PALE, saturate(pow(w / (m + w), 1.8) * (.45 + 1.1 * head))); col += SPARK * (pow(w / (m + w), .95) * (.35 + .9 * head) + .28 * exp(-m * 7) * (.5 + low.x));
    col *= .90 + .10 * sin(q.p.y * view.y * .5 * 1.05); return whole(q, col, .22 * p.x + .30 * length(p) - .10 * p.y);
}
// Rings through rings through rings: where they cross, new ones appear.
float4 moire(At q)
{
    float t = q.t * .16; float2 a = .46 * float2(sin(t * 1.7), cos(t * 1.3)), b = .52 * float2(cos(t * 1.1 + 2), sin(t * 1.9)), c = .30 * float2(sin(t * .7 + 4), cos(t * .9)); float la = length(q.p - a), lb = length(q.p - b), lc = length(q.p - c); const float N = 44; float w = N * px() * 1.1;
    float x = sin(la * N - q.t * 1.6), y = sin(lb * N + q.t * 1.3), z = sin(lc * N * .5 - q.t * .9), v = x * y; float k = smoothstep(-w, w, v), n = smoothstep(-w, w, z);
    float shape = .5 + .5 * cos((la - lb) * N), deep = .5 + .5 * cos((la - lc) * 9 + q.t * .4); float3 col = lerp(lerp(GROUND, SECOND, .35 + .65 * deep), lerp(MAIN, SPARK, shape * (.35 + .65 * band(2))), k); col = lerp(col, lerp(col, PALE, .55), n * k * (.4 + .6 * deep));
    float wave = exp(-sq((frac(la * .55 - q.t * .30) - .5) * 7)); col += PALE * k * wave * (.25 + .7 * hit.x + .4 * low.x); col *= .62 + .55 * deep; return whole(q, col, shape * .4 + la * .3);
}
// Pipes that meet however they are laid, with light running through them.
float3 pipes(float2 p, float size, float seed, float t, float3 dark, float3 bright, out float on)
{
    float2 g = p * size, c = floor(g), f = frac(g) - .5; float4 r = hash4(c + seed); if (r.x < .5) f.x = -f.x; float2 k = f.x + f.y > 0 ? .5 : -.5; f -= k; float l = length(f), d = (l - .5) / .165, aa = px() * size / .165; on = smoothstep(1 + aa, 1 - aa, abs(d));
    float h = sqrt(saturate(1 - d * d)); float2 n = f / max(l, .001) * d; if (r.x < .5) n.x = -n.x; float a = atan2(f.y, f.x) / TAU * 4, odd = abs(fmod(abs(c.x + c.y), 2)) * 2 - 1; float lit = saturate(dot(float3(n, h), float3(-.42, -.62, .66))), run = frac(a * .5 * odd + t + r.y * 2);
    float3 col = lerp(dark, bright, .22 + .85 * lit) + PALE * pow(lit, 14) * .8; return col + SPARK * (pow(1 - run, 7) * 1.7 * h * (.4 + .9 * level((uint)(r.z * 24))) + .5 * h * h * sq(level((uint)(r.w * 24))));
}
float4 pipework(At q)
{
    float2 p = q.p + float2(q.t * .045, q.t * .03); float a, b, shade; float3 col = deep_(q, 0) * .8; float3 far = pipes(turn(q.p, .3) * 1.0 - q.t * .02, 5.6, 3, q.t * .20, GROUND, lerp(SECOND, MAIN, .35), b); col = lerp(col, far * .75, b);
    float3 s_ = pipes(p + float2(.035, .055), 2.35, 11, 0, 0, 0, shade); col *= 1 - .55 * shade; float3 near = pipes(p, 2.35, 11, q.t * .26, SECOND, MAIN, a); col = lerp(col, near, a); return whole(q, col, length(q.p) * .3 + a * .2);
}
// A sheet folded into a thousand facets; every breath of the music runs through it.
float4 facets(At q)
{
    float2 p = q.p * 3.1 + float2(q.t * .05, q.t * .02), s = float2(p.x - p.y * .57735, p.y * 1.1547), c = floor(s), f = s - c; float up = step(1, f.x + f.y); float2 v[3]; v[0] = c + up; v[1] = c + float2(1, 0); v[2] = c + float2(0, 1); float3 h; float t = q.t * .22;
    [unroll] for (int k = 0; k < 3; k++) { float4 r = hash4(v[k]); h[k] = sin(t * (1 + r.x) + r.y * 20) * .55 + 1.0 * level((uint)(r.z * 24)) * (.5 + .5 * r.w); }
    float2 e = up > .5 ? -float2(h[2] - h[0], h[1] - h[0]) : float2(h[1] - h[0], h[2] - h[0]); if (up > .5) e = float2(h[0] - h[2], h[0] - h[1]); float3 n = normalize(float3(-e.x, -(e.y * 1.1547 - e.x * .57735), 1.25)); float a = up > .5 ? 1 - f.y : f.x, b = up > .5 ? 1 - f.x : f.y, m = min(min(a, b), 1 - a - b); float4 id = hash4(c * 2 + up + .5);
    float lit = saturate(dot(n, normalize(float3(-.5, -.75, .62)))), shine_ = pow(saturate(dot(n, normalize(float3(.35 * sin(q.t * .3), -.35, 1)))), 26); float3 col = lerp(lerp(GROUND, SECOND, .75), lerp(MAIN, SPARK, id.x * id.x * .8), saturate(lit * 1.25)) * (.55 + .75 * lit); col = lerp(col, PALE, saturate(shine_ * (.55 + .5 * hit.x) + sq(saturate(lit - .72)) * 3));
    float w = px() * 3.1 * 1.4; col = lerp(PALE, col, .55 + .45 * smoothstep(0, w * 1.6, m)); col += SPARK * exp(-m * 16) * sq(level((uint)(id.y * 24))) * (.55 + .8 * hit.x); col *= .80 + .42 * b; return whole(q, col, id.z * .35 + lit * .2);
}
// Waves from seven sides at once make a pattern that is everywhere alike and nowhere the same.
float4 quasi(At q)
{
    float2 p = turn(q.p, q.t * .025) * (15 - 1.2 * low.x), g = 0; float v = 0; [unroll] for (int k = 0; k < 7; k++) { float s, c, a = k * .4487990; sincos(a, s, c); float w = dot(p, float2(c, s)) + q.t * (.42 + .05 * k) * (k & 1 ? 1 : -1), s1, c1; sincos(w, s1, c1); v += c1; g -= s1 * float2(c, s); }
    v /= 7; g /= 7; float3 n = normalize(float3(-g * 1.5, .62)); float lit = saturate(dot(n, normalize(float3(-.5, -.65, .7)))), u = v * 1.9 + .5; float3 col = lerp(GROUND, SECOND, smoothstep(-.15, .35, u)); col = lerp(col, MAIN, smoothstep(.34, .62, u)); col = lerp(col, SPARK, smoothstep(.72, 1.02, u)); col = lerp(col, PALE, smoothstep(1.12, 1.55, u)); col *= .45 + .95 * lit;
    col += PALE * pow(lit, 18) * .55; float line_ = abs(frac(u * 3 - q.t * .25) - .5), wd = length(g) * 15 * 1.9 * 3 * px(); col += lerp(SPARK, PALE, .5) * smoothstep(wd + .05, .0, line_) * (.18 + .75 * band(3)); col += SPARK * smoothstep(1.0, 1.7, u) * hit.x * 1.2; return whole(q, col, u * .28 + length(q.p) * .15);
}
// Something is out there. The beam finds it on the beat.
float4 radar(At q)
{
    float2 mid = float2(0, lerp(1.02, .04, q.full)), v = q.p - mid; float r = length(v) / lerp(1.35, .92, q.full), a = atan2(v.x, -v.y) / TAU, sweep = frac(time.y * .16), behind = frac(sweep - a), w = px() / lerp(1.35, .92, q.full); float3 col = deep_(q, 0) * .72; float in_disc = smoothstep(1 + w, 1 - w, r); col = lerp(col, lerp(GROUND, SECOND, .55 - .25 * r), .82 * in_disc);
    float rings = 0; [unroll] for (int k = 1; k <= 4; k++) rings += smoothstep(w * 2.2, w * .7, abs(r - k * .25)) * (k == 4 ? 1.6 : .75); float n = abs(frac(a * 72) - .5) / 72 * TAU * r, big = abs(frac(a * 12) - .5) / 12 * TAU * r; float tick = smoothstep(.5 / 72 * TAU * r - w * 2, .5 / 72 * TAU * r, n) * step(.945, r) + smoothstep(.5 / 12 * TAU * r - w * 1.6, .5 / 12 * TAU * r, big) * (step(.90, r) + .35); rings += tick * step(r, 1);
    col += lerp(MAIN, PALE, .25) * rings * (.62 + .5 * low.y); float beam = exp(-behind * 7) * in_disc; col += MAIN * beam * (.85 + .4 * low.x) + PALE * smoothstep(.006, 0, behind) * in_disc * 1.1;
    // What it finds: the sound, part by part, going round, and things that come and go.
    float l = level((uint)(abs(a) * 47.9)), edge = .30 + .42 * l; col += SPARK * smoothstep(.030, .0, abs(r - edge)) * (.25 + 1.3 * exp(-behind * 3.2)) * in_disc + SPARK * .16 * step(r, edge) * exp(-behind * 3) * in_disc;
    [unroll] for (int j = 0; j < 7; j++) { float4 h = hash4(float2(j, floor(time.y * .16 - .02 * j) + 3)); float2 at_ = turn(float2(0, -(.25 + .62 * h.x)), h.y * TAU) * lerp(1.35, .92, q.full); float far = length(v - at_), age = frac(sweep - h.y); col += lerp(SPARK, PALE, h.z) * (smoothstep(.030, .018, far) + .55 * exp(-far * 22) + smoothstep(.007, .003, abs(far - .05 - .16 * age)) * (1 - age)) * exp(-age * 2.2) * 1.35; }
    col += SPARK * dust(q.p, q.t) * .5 * (1 - in_disc) + lerp(MAIN, SPARK, .4) * exp(-max(r - 1, 0) * 9) * (1 - in_disc) * (.35 + .5 * hit.x); return whole(q, col, r * .35 + a);
}
// Foil that breaks the light: turn it, and all of it changes.
float4 foil(At q)
{
    float t = q.t * .12; float2 p = q.p, w = float2(noise(p * 1.1 + t), noise(p * 1.1 + 5.3 - t)) - .5; p += w * .75; float2 g = turn(p, .62) * 8.5, id = floor(g), f = frac(g) - .5; float4 r = hash4(id); float star = min(abs(f.x) + abs(f.y), .75 * (max(abs(f.x), abs(f.y)) + .5 * min(abs(f.x), abs(f.y)))), cut = smoothstep(.36, .33, star), fold = f.x * f.y > 0 ? 1 : -1;
    float x = dot(p, float2(.55, .32)) + .42 * w.x + t * 1.4 + cut * (.16 * fold + .10 * r.x) + .10 * low.x; float s = .5 + .5 * sin(x * TAU * 1.25), s2 = .5 + .5 * sin(x * TAU * 2.1 + 1.3); float3 col = lerp(lerp(MAIN, SECOND, s), lerp(SPARK, PALE, s2), .5 + .5 * sin(x * TAU * .8 + 2)); col = lerp(col, PALE, .55 * pow(s2, 5)); col *= .80 + .30 * cut * fold * .5 + .22 * s;
    float glint = pow(.5 + .5 * sin(x * 21 + r.y * TAU + q.t * .8), 24); col += PALE * glint * (cut * .75 + .12) * (.5 + .9 * band(4)); float sweep = exp(-sq((frac(dot(q.p, float2(.30, .18)) - q.t * .07) - .5) * 9)); col += lerp(PALE, SPARK, .3) * sweep * (.30 + .45 * hit.x); return whole(q, col, x * .5 + cut * .08);
}
// Fans of gold over fans of gold, as on the houses of another age.
float4 deco(At q)
{
    float2 p = q.p * 1.35 + float2(0, -q.t * .040), v = 0; float w = px() * 1.35; float2 id = 0;
    // The lowest that reaches here lies on top.
    [loop] for (int k = 0; k < 6; k++) { float n = floor((p.y + .5) * 4) - k, off = .5 * abs(fmod(abs(n), 2)), x = floor(p.x - off + .5) + off; v = p - float2(x, n * .25); if (dot(v, v) < .25) { id = float2(x * 2, n); break; } }
    float4 r = hash4(id + 3); float l = length(v) * 2, a = atan2(v.x, -v.y) / TAU, on = level((uint)(r.x * 24)), ring_ = l * 4, i = floor(ring_), f = frac(ring_), rays = abs(frac(a * 26) - .5), aa = w * 8;
    float3 body = lerp(lerp(GROUND, SECOND, .8), MAIN, saturate(.10 + .26 * i + .40 * on)); if (i < 1) body = lerp(MAIN, SPARK, .4 + .6 * on); bool fan = i > .5 && i < 2.5; if (fan) body = lerp(body, lerp(SPARK, MAIN, .4), .55 * smoothstep(.20, .30, rays));
    body *= .62 + .50 * saturate(1.05 - l) + .16 * f; float gold = max(smoothstep(.5 - .055 - aa, .5 - .055, abs(f - .5)), fan ? smoothstep(.045 + w * 8 / max(l, .15), .02, rays) * .8 : 0), gleam = .5 + .5 * sin(a * 8 + q.t * .7 + id.x * .9 + id.y * .7 + l * 3);
    float3 col = lerp(body, lerp(lerp(MAIN, PALE, .60), PALE, gleam), saturate(gold)); float wave = exp(-sq((l - frac(q.t * .24 + r.y) * 1.3) * 7)); col += lerp(SPARK, PALE, .3) * (wave * (.15 + .70 * on) + exp(-l * 6) * (.20 + .9 * hit.x * r.z)); col *= lerp(.55, 1.05, smoothstep(1.0, .86, l)); return whole(q, col, l * .25 + r.z * .3);
}
// A cube of four dimensions turns, and only its shadow can be seen.
float4 hyper(At q)
{
    float2 p = lerp(float2(q.p.x, (q.p.y - .72) * 1.5), q.p, q.full); float t = q.t * .30, s1, c1, s2, c2, s3, c3; sincos(t, s1, c1); sincos(t * .73 + 1, s2, c2); sincos(t * .41 + .5, s3, c3); float2 v[16]; float near[16]; float size = .92 + .07 * hit.x + .06 * low.x;
    [unroll] for (int i = 0; i < 16; i++) { float4 x = float4(i & 1 ? 1 : -1, i & 2 ? 1 : -1, i & 4 ? 1 : -1, i & 8 ? 1 : -1); x.xw = float2(c1 * x.x - s1 * x.w, s1 * x.x + c1 * x.w); x.yz = float2(c2 * x.y - s2 * x.z, s2 * x.y + c2 * x.z); x.zw = float2(c3 * x.z - s3 * x.w, s3 * x.z + c3 * x.w); x.xz = float2(.8 * x.x - .6 * x.z, .6 * x.x + .8 * x.z); float k = 2.5 / (3.3 - x.w); float3 y = x.xyz * k; float z = 3.6 / (4.6 - y.z); v[i] = y.xy * z * size * .62; near[i] = k * z; }
    float line_ = 0, haze = 0, node = 0, hue_ = 0;
    [unroll] for (int axis = 0; axis < 4; axis++) [unroll] for (int a = 0; a < 16; a++) if ((a >> axis & 1) == 0) { int b = a | 1 << axis; float2 A = v[a], d = v[b] - A, u = p - A; float k = saturate(dot(u, d) / dot(d, d)), l = length(u - d * k), n = lerp(near[a], near[b], k), on = bar[(axis * 8 + a) / 4 % 6][(axis * 8 + a) % 4], w = .0058 * n * (.75 + .7 * on), s = w / (l + w); s *= sqrt(s) * (.55 + .45 * n); line_ += s; hue_ += s * axis; haze += n * (.3 + on) / (1 + sq(l * 13)); }
    [unroll] for (int j = 0; j < 16; j++) { float l = length(p - v[j]) / near[j]; node += smoothstep(.030, .019, l) + .010 / (l + .03); } hue_ *= .30;
    float r = length(q.p); float3 col = deep_(q, .10); float2 g = float2(atan2(q.p.y, q.p.x) / TAU * 24, log(r + .05) * 3.8 - q.t * .22); col += MAIN * .16 * smoothstep(.44, .5, max(abs(frac(g.x) - .5), abs(frac(g.y) - .5))) * saturate(r) * (.5 + low.y); col += SPARK * dust(q.p, q.t) * .6;
    col += lerp(MAIN, SPARK, .4) * haze * .050 * (.6 + .9 * low.x + .5 * hit.x); col = lerp(col, lerp(lerp(SPARK, MAIN, saturate(hue_ / max(line_, .01))), PALE, saturate(line_ * .7 - .1)), saturate(line_ * 1.5)); col = lerp(col, PALE, saturate(node)); return whole(q, col, hue_ / max(line_, .01) + r * .2);
}
// Range after range of mountains, and each is a moment of the song.
float4 ridges(At q)
{
    float2 p = q.p; float3 col = lerp(PALE, MAIN, saturate(.50 + .75 * p.y)); col = lerp(col, SECOND, saturate(-.35 - p.y) * .8); float sun = length(p - float2(0, -.34)); col = lerp(col, PALE, smoothstep(.40 + px(), .40 - px(), sun) * q.full * .9); col += SPARK * exp(-max(sun - .40, 0) * 4.5) * (.30 + .55 * low.x) * q.full; float line_ = 0, k_ = 1;
    [loop] for (int i = 0; i < 17; i++)
    {
        float n = i / 16.0, base = lerp(.99, lerp(.72, -.10, q.full), n), x = p.x * lerp(1.0, 1.7, n), wide = exp(-sq(p.x / lerp(1.5, .95, n)) * 1.3), g = x * 5.2 + i * 7.31 + q.t * .10 * (i & 1 ? 1 : -1), l = level((uint)(abs(p.x) / view.z * 17 + i) % 24); float h = (noise(float2(g, i * 3.7)) * .62 + noise(float2(g * 2.7, i * 5.1 + q.t * .25)) * .38); h = h * h * (.30 + .95 * l) * (.20 + .80 * wide) * lerp(.24, .44, q.full) * (1 + .18 * hit.x); float y = p.y - (base - h), w = px() * 1.5;
        [branch] if (y > -w) { float3 body = lerp(lerp(GROUND, SECOND, .35 + .4 * n), lerp(MAIN, PALE, .25 * n), n * .85); body = lerp(body, lerp(MAIN, SPARK, .5), exp(-max(y, 0) * 15) * .75); col = lerp(col, body, saturate(y / w + .5)); line_ = smoothstep(w * 2.4, w * .5, abs(y)); col = lerp(col, PALE, line_ * (.75 + .25 * h)); col += SPARK * exp(-abs(y) * 60) * (.25 + .9 * l); k_ = n; break; }
        line_ = max(line_, exp(-abs(y) * 55) * .4);
    }
    col += SPARK * line_ * .25; return whole(q, col, k_ * .5 + p.y * .1);
}
// Cubes from a time when all games had them. They breathe, each with its part.
float4 cubes(At q)
{
    float2 p = q.p * 3.0 + float2(q.t * .08, q.t * .05); const float2 s_ = float2(1.7320508, 3); float2 a = p - s_ * floor(p / s_) - s_ * .5, b = p - s_ * .5 - s_ * floor((p - s_ * .5) / s_) - s_ * .5, g = dot(a, a) < dot(b, b) ? a : b, id = p - g; float4 r = hash4(floor(id * 4 + .5)); float l = level((uint)(r.x * 24)), aa = px() * 3; float3 col = 0; float k = 1; float2 v = g;
    // Cubes in cubes, every second one hollow.
    [loop] for (int i = 0; i < 3; i++)
    {
        float2 e = abs(v); float hex = max(e.x * 1.1547, e.x * .57735 + e.y); [branch] if (hex > 1 + aa * k) break; float in_ = smoothstep(1 + aa * k, 1 - aa * k, hex), way = i & 1 ? -1 : 1; float2 w = v * way; float top = step(w.y, -abs(w.x) * .57735), left = step(w.x, 0) * (1 - top); float d = min(abs(w.y + abs(w.x) * .57735), top > .5 ? 9 : abs(w.x)); float2 uv = top > .5 ? float2(w.x * .57735 + w.y, -w.x * .57735 + w.y) + 1 : float2(abs(w.x) * 1.1547, w.y - abs(w.x) * .57735);
        float3 face = top > .5 ? lerp(MAIN, PALE, .55 + .35 * l) : left > .5 ? lerp(SECOND, MAIN, .55 + .3 * r.y) : lerp(GROUND, SECOND, .72); if (r.z > .72) face = lerp(face, SPARK, top > .5 ? .55 : .35); face *= .80 + .30 * saturate(top > .5 ? 1 + w.y * .3 : 1 - w.y * .45); face += SPARK * sq(l) * (.30 + .5 * hit.x) * (i == 2 ? 1.6 : .5); face = lerp(PALE, face, .35 + .65 * smoothstep(0, .028 + aa * k, min(d, 1 - hex))); col = lerp(col, face, in_); float next = .30 + .42 * saturate(l + .25 * sin(q.t * .6 + r.w * 9)); v /= next; k /= next;
    }
    col *= .72 + .38 * noise(q.p * 1.3 - q.t * .08) + .12 * hit.x; return whole(q, col, r.y * .45 + length(q.p) * .12);
}
// Two reels, a strip of tape, and needles that jump.
float reel(float2 v, float R, float wound, float turn_, inout float4 c)
{
    float l = length(v), a = atan2(v.y, v.x) / TAU + turn_, w = px(); lay(c, lerp(GROUND, INK, .55), in_(l - wound)); lay(c, SECOND, in_(abs(l - wound) - .006)); lay(c, lerp(SECOND, MAIN, .5 + .5 * sin(a * TAU * 2)), .22 * in_(l - wound) * (.5 + .5 * sin(l * 260)));
    float hub_ = R * .46; lay(c, PALE, in_(l - hub_)); lay(c, lerp(MAIN, SPARK, .35 * hit.x), in_(abs(l - hub_ * .82) - .010)); float tooth = abs(frac(a * 6) - .5) / 6 * TAU * l; lay(c, GROUND, in_(l - hub_ * .56)); lay(c, PALE, in_(max(tooth - .013, max(l - hub_ * .60, hub_ * .34 - l)))); return l;
}
float4 cassette(At q)
{
    float4 c = 0; float t = q.t * .20, done_ = .5 + .38 * sin(time.y * .02), kick = 1 + .020 * hit.x; float3 back = deep_(q, .05); float2 far = abs(frac(turn(q.p, .5) * 2.2 + q.t * .05) - .5); back = lerp(back, lerp(MAIN, SPARK, .4), .22 * smoothstep(.10, .06, abs(max(far.x, far.y) - .3)) * (.5 + low.x)); lay(c, back + SPARK * dust(q.p, q.t) * .5, q.full);
    [branch] if (q.full > .5)
    {
        float2 p = (q.p - float2(0, .02)) / kick; float2 e = abs(p) - float2(1.12, .70) + .08; float box = length(max(e, 0)) + min(max(e.x, e.y), 0) - .08; glow(c, SPARK, .55 * exp(-max(box, 0) * 7) * (.35 + .8 * low.x)); lay(c, INK, in_(box - .014)); lay(c, lerp(lerp(SECOND, MAIN, .18), GROUND, saturate(.45 + p.y * .7)), in_(box));
        // The label, striped as they were.
        e = abs(p - float2(0, -.10)) - float2(1.00, .47) + .05; float label = length(max(e, 0)) + min(max(e.x, e.y), 0) - .05; float s = (p.y + .10 + .47) / .94; float3 stripe = s < .24 ? PALE : lerp(PALE, lerp(lerp(SPARK, MAIN, saturate((s - .4) * 2.2)), SECOND, saturate((s - .72) * 3)), step(.12, frac((s - .24) * 6.6))); lay(c, stripe, in_(label));
        // What is written on it is what is heard.
        float x = p.x + .86, n = floor(x / .036); float tall = .012 + .060 * level((uint)abs(n) % 24); lay(c, lerp(MAIN, INK, .3), in_(max(max(abs(frac(x / .036) - .5) * .036 - .011, abs(p.y + .455) - tall), abs(p.x) - .86)));
        e = abs(p - float2(0, -.02)) - float2(.66, .25) + .10; float win = length(max(e, 0)) + min(max(e.x, e.y), 0) - .10; lay(c, INK, in_(win - .014)); lay(c, lerp(GROUND, SECOND, .35), in_(win)); [branch] if (win < 0) { float2 u = p - float2(0, -.02); reel(u - float2(-.40, 0), .20, sqrt(lerp(.012, .056, done_)), t, c); reel(u - float2(.40, 0), .20, sqrt(lerp(.056, .012, done_)), t * 1.1, c); lay(c, PALE, .16 * smoothstep(.02, .0, abs(u.x * .5 + u.y - .02) - .05)); }
        float foot = max(abs(p.y - .56 - .02) - .115, abs(p.x) - .62 + (.58 - p.y) * -.35); lay(c, lerp(GROUND, SECOND, .5), in_(foot)); lay(c, INK, in_(length(float2(abs(p.x) - .42, p.y - .60)) - .035)); lay(c, INK, in_(length(float2(abs(p.x) - 1.04, abs(p.y) - .62)) - .022));
        // A row of lamps below it.
        float m = (p.x + .9) / .075, lit = level((uint)clamp(m, 0, 23)); float lamp = max(abs(frac(m) - .5) * .075 - .026, abs(p.y - .84) - .020); lay(c, lerp(lerp(SECOND, GROUND, .5), m > 18 ? PALE : SPARK, saturate(lit * 1.3)), in_(lamp) * step(abs(p.x), .9)); return float4(any_(tame(c.rgb), p.x * .2 + p.y * .3), c.a);
    }
    float2 r_ = float2(view.z - .30, .70), v = float2(abs(q.p.x) - r_.x, q.p.y - r_.y); float tape = q.p.y - .962 - .010 * sin(q.p.x * 9 + q.t * 3) * low.x, over_ = abs(q.p.x) < r_.x ? 1 : 0; float lv = level((uint)(abs(q.p.x) / view.z * 23));
    lay(c, lerp(MAIN, SPARK, lv), in_(max(max(abs(frac(q.p.x * 14) - .5) / 14 - .024, tape), .945 - .16 * lv - q.p.y)) * over_ * .9); lay(c, PALE, in_(abs(tape) - .005) * over_); reel(v, .24, .235 + .020 * hit.x, t * sign(q.p.x), c); glow(c, SPARK, .35 * exp(-max(length(v) - .24, 0) * 9) * low.x); return c;
}
// A glass ball full of lightning. The fingers of the bass are on it.
float4 plasma(At q)
{
    float2 mid = float2(0, lerp(1.05, 0, q.full)), v = q.p - mid; float R = lerp(.62, .84, q.full) * (1 + .03 * hit.x), r = length(v) / R, t = q.t; float3 col = deep_(q, 0) * .80 + SPARK * dust(q.p, t) * .5; float3 light = 0; float halo = exp(-max(r - 1, 0) * 3.4);
    [branch] if (r < 1.02)
    {
        float2 n = v / max(length(v), 1e-4); float a = atan2(n.y, n.x); col = lerp(lerp(MAIN, SECOND, .5), GROUND, saturate(1.15 - r * r * .75)); float cloud = noise(n * 2.2 + r * 2 - t * .25) * noise(v * 5 + t * .3); col += MAIN * cloud * .75 * (.5 + low.x);
        [loop] for (int k = 0; k < 9; k++)
        {
            float4 h = hash4(float2(k, 7)); float at_ = k * .698 + 1.1 * sin(t * (.21 + .16 * h.x) + h.y * 9) + .6 * sin(t * .37 + k * 2.1), on = .35 + .95 * band((uint)k % 5) + .55 * hit.x; float bend_ = (noise(float2(r * 4.2 - t * 1.7, k * 9.1)) - .5) * 1.0 * r + (noise(float2(r * 13 - t * 4.5, k * 5.7)) - .5) * .34 * r + (noise(float2(r * 34 - t * 8, k * 3.3)) - .5) * .10;
            float d = a - at_ - bend_; d = abs(frac(d / TAU + .5) - .5) * TAU * max(r, .10) * R; float w = .0055 * (1.4 - .6 * r) * on, s = pow(w / (d + w), 1.25) * smoothstep(1.0, .93, r); light += (lerp(SPARK, PALE, saturate(s * 1.5)) * s * 1.6 + lerp(MAIN, SPARK, h.z) * exp(-d * 15) * .30 * on) * smoothstep(.05, .14, r); light += PALE * exp(-d * 24) * exp(-abs(r - .97) * 34) * 1.1 * on;
        }
        float core = exp(-sq(r / .13) * .8); light += lerp(SPARK, PALE, core) * (core * 1.6 + .5 * exp(-r * 6)) * (.7 + .5 * low.x); col += light; float rim_ = pow(saturate(r), 7); col = lerp(col, lerp(MAIN, PALE, .6), rim_ * .55 * smoothstep(1.02, .99, r)); float2 g = v / R - float2(-.42, -.52); col += PALE * exp(-dot(g, g) * 16) * .45 + PALE * smoothstep(.93, .96, r) * smoothstep(1, .97, r) * step(.2, -n.y * .7 - n.x * .5) * .45;
    }
    else { col += lerp(MAIN, SPARK, .5) * halo * (.35 + .75 * low.x + .55 * hit.x); float ring_ = frac(r * 1.6 - t * .4); col += SPARK * pow(ring_, 9) * halo * .8 * (.3 + hit.x); }
    return whole(q, col, r * .35 + atan2(v.y, v.x) / TAU * 2);
}
// Faster than its own light: everything turns into lines.
float4 warp(At q)
{
    float2 v = q.p + .10 * float2(sin(q.t * .31), cos(q.t * .27)) * q.full; float r = length(v) + .001, a = atan2(v.y, v.x) / TAU, deep = q.full > .5 ? log(r) : -q.d * 2.2 + .3, t = q.t; float2 n = v / r; float3 col = lerp(lerp(GROUND, SECOND, .55), MAIN, saturate(.75 * noise(n * 1.8 + float2(deep * 1.1 - t * .5, 3))));
    float fog = noise(n * 3.1 + float2(-t * .9 + deep * 2, 7)) * noise(n * 5.7 + float2(t * .4 - deep * 1.4, 1)); col = lerp(col, lerp(SPARK, MAIN, .35), saturate(fog * 1.9) * (.45 + .5 * low.x)) * lerp(.50, 1.15, saturate(r)); float3 light = 0; float twist = .035 * sin(t * .23) * deep;
    [unroll] for (int k = 0; k < 4; k++)
    {
        float N = 34 + 23 * k, x = (a + twist * (k & 1 ? 1 : -1) + .5) * N, i = floor(x); float4 h = hash4(float2(fmod(i + N, N), k * 17 + 2)); float go_ = frac(deep * (.26 + .07 * k) - t * (.50 + .45 * h.x) + h.y * 9), long = .35 + .45 * hit.x + .3 * low.x, on = band((uint)(h.z * 5)); float across = abs(frac(x) - .5 - (h.w - .5) * .5) * r / N * TAU, thin = (.0016 + .0065 * go_) * (.6 + .8 * on) * lerp(.4, 1, saturate(r)) + px() * .35;
        float s = smoothstep(thin * 1.8, thin * .3, across) * smoothstep(1 - long, 1, go_) * smoothstep(1, .97, go_) * step(.28, h.z); float3 tint_ = h.x < .3 ? PALE : h.x < .68 ? SPARK : lerp(MAIN, PALE, .4); light += tint_ * s * (.75 + 1.2 * on) + tint_ * exp(-across * 60) * pow(go_, 5) * .16 * on;
    }
    [unroll] for (int j = 0; j < 4; j++) { float age = ring[j].z; [branch] if (age > 1.2) continue; float w = (q.full > .5 ? r : 1 - q.d * 1.6) - age * 2.1 * (q.full > .5 ? 1 : .5); light += lerp(SPARK, PALE, .4) * exp(-abs(w) * 11) * sq(saturate(1 - age / 1.2)) * ring[j].w * 1.15; }
    float core = exp(-r * (5.2 - 1.6 * hit.x - low.x)) * q.full; light += lerp(SPARK, PALE, saturate(core * 1.6)) * core * 1.9; return whole(q, col + light, deep * .24 + a * 2 - t * .04);
}
// A giant with rings, as on the covers of paperbacks about the year 2000.
float4 planet(At q)
{
    float2 mid = lerp(float2(view.z - .50, .72), float2(.42, -.02), q.full), v = q.p - mid; float R = lerp(.36, .60, q.full) * (1 + .014 * hit.x), r = length(v) / R, w = px() / R, t = q.t; float3 col = lerp(lerp(MAIN, SECOND, saturate(.75 + .55 * -q.p.y)), GROUND, saturate(.15 - q.p.y * .55)); float neb = noise(q.p * 1.2 + t * .03) * noise(q.p * 2.7 - t * .04 + 5); col += lerp(MAIN, SPARK, .4) * neb * (.55 + .6 * low.x);
    [unroll] for (int k = 0; k < 2; k++) { float2 g = q.p * (9 + 8 * k) + t * .02 * (k + 1); float4 h = hash4(floor(g) + k * 9); float d = length(frac(g) - .5 - (h.xy - .5) * .7); col += PALE * step(.70, h.z) * exp(-d * d * 260) * (.35 + .9 * sq(sin(time.y * (.4 + h.w) + h.x * 30)) + hit.x * h.y); }
    // Great circles in the sky, spreading with the beat.
    float circles = frac(r * 1.15 - t * .16); col += SPARK * pow(circles, 14) * exp(-max(r - 1, 0) * .75) * (.18 + .55 * low.x);
    float lean = -.36; float2 u = turn(v, lean) / R; float ry = u.y / .27, rr = length(float2(u.x, ry)); float band_ = smoothstep(1.32, 1.36, rr) * smoothstep(2.25, 2.21, rr), l = level((uint)saturate((rr - 1.34) / .9 * 1.0 * .96) * 0 + (uint)(saturate((rr - 1.34) / .9) * 23)); float groove = .55 + .45 * sin(rr * 46) * sin(rr * 17 + 2); float3 ring_ = lerp(lerp(SECOND, MAIN, groove), PALE, .25 + .55 * l) + SPARK * l * .45; float gap = smoothstep(.02, .035, abs(rr - 1.86)); float opaque = band_ * gap * (.55 + .4 * groove); float shade_ = 1 - .78 * smoothstep(1.12, .72, abs(u.x * .52 + ry * .854)) * smoothstep(.0, .6, u.x * .854 - ry * .52); // The planet's shadow lies on them, away from the light.
    if (u.y < 0) col = lerp(col, ring_ * shade_ * .85, opaque);
    [branch] if (r < 1 + w)
    {
        float z = sqrt(saturate(1 - r * r)); float3 n = float3(v / R, z); float2 e = turn(v / R, lean); float lat = asin(clamp(e.y, -1, 1)), lon = atan2(e.x, z + .0001); float flow_ = noise(float2(lon * 1.7 + t * .22, lat * 7)) - .5, flow2 = noise(float2(lon * 4 + t * .4, lat * 19 + flow_ * 3)) - .5, s = sin(lat * 13 + flow_ * 2.4 + flow2 * .9); float3 gas = lerp(lerp(MAIN, SPARK, .35 + .35 * flow2), lerp(PALE, MAIN, .25), smoothstep(-.35, .55, s)); gas = lerp(gas, SECOND, smoothstep(.55, .95, -s) * .8); float2 eye = float2(lon - .35, (lat - .38) * 2.1); gas = lerp(gas, SPARK, smoothstep(.30, .22, length(eye)) * .85); gas = lerp(gas, PALE, smoothstep(.035, .0, abs(length(eye) - .27)) * .6);
        float lit = saturate(dot(n, normalize(float3(-.72, -.48, .50)))); gas *= .10 + 1.12 * pow(lit, .8); gas += SPARK * pow(1 - z, 3) * (.25 + .8 * lit + .4 * low.x); float2 sh = turn(v / R, lean); gas *= 1 - .45 * smoothstep(.07, .02, abs(sh.y + .30 * z * .27 / .27 - .18)) * step(.1, z); col = lerp(col, gas, smoothstep(1 + w, 1 - w, r));
    }
    col += lerp(SPARK, PALE, .3) * exp(-max(r - 1, 0) * 8) * step(1, r) * (.28 + .45 * low.x) * saturate(.6 - v.x * .6); if (u.y >= 0) col = lerp(col, ring_ * shade_, opaque);
    // Its moon.
    float2 m = v - R * float2(cos(t * .13 + 2.4) * 2.05, sin(t * .13 + 2.4) * .95); float ml = length(m) / (R * .15); col = lerp(col, lerp(GROUND, PALE, saturate(dot(m / (R * .15), float2(-.7, -.5)) * .7 + .45)), smoothstep(1 + w * 6, 1 - w * 6, ml)); return whole(q, col, r * .22 + v.y * .2);
}
// Two strands around each other, and what holds them together.
float4 helix(At q)
{
    float mid = lerp(.76, 0, q.full), A = lerp(.15, .52, q.full), t = q.t * .62; float2 p = q.p; p.y -= mid + .05 * sin(p.x * 1.3 + t * .4); p = lerp(p, turn(p, -.16), q.full); float3 col = deep_(q, .08); float3 light = 0; float2 far = q.p * .8 + float2(-t * .05, 0); float back = 0; [unroll] for (int b = 0; b < 2; b++) { float y = sin(far.x * 5 + t * .3 + b * 3.14159) * .55, l = abs(far.y - y); back += exp(-l * 16); } col += lerp(MAIN, SPARK, .3) * back * .20 * (.4 + low.x) + SPARK * dust(q.p, q.t) * .6;
    float k_ = lerp(4.4, 3.1, q.full), ph = p.x * k_ + t, s1, c1; sincos(ph, s1, c1); float a = A * (1 + .10 * low.x), slope = sqrt(1 + sq(a * k_ * c1));
    // Whatever is behind comes first.
    [unroll] for (int over_ = 0; over_ < 2; over_++)
    {
        float sgn = (c1 > 0) == (over_ == 1) ? 1 : -1, y = sgn * s1 * a, z = sgn * c1, thick = lerp(.030, .076, q.full) * (1 + .32 * z) * (1 + .3 * hit.x), d = abs(p.y - y) / slope / thick, w = px() / thick; float3 tint_ = sgn > 0 ? lerp(MAIN, SPARK, .25) : lerp(SPARK, SECOND, .25); float h = sqrt(saturate(1 - d * d)), lit = saturate(.30 + .60 * h + .35 * (p.y < y ? 1 - h : -(1 - h))); float3 body = tint_ * (.35 + .85 * lit) * (.62 + .38 * (z * .5 + .5)); body += PALE * pow(saturate(h * (p.y < y ? 1 : .2) + .12), 9) * .75; float run = frac(p.x * .35 * sgn - q.t * .30); body += PALE * exp(-sq((run - .5) * 9)) * (.3 + .7 * hit.x) * h;
        col += tint_ * exp(-d * thick * 8) * .42 * (.35 + .9 * low.x); col = lerp(col, body, smoothstep(1 + w, 1 - w, d));
        [branch] if (over_ == 0)
        {
            float N = lerp(5.5, 4.2, q.full), x = p.x * N + t * N / k_ * 0, i = floor(x), at_ = (i + .5) / N, sa, ca; sincos(at_ * k_ + t, sa, ca); float2 v = p - float2(at_, 0); float len = abs(sa) * a, on = level((uint)(hash(float2(i, 3)) * 24)), wide = lerp(.0085, .020, q.full) * (.7 + .6 * on); float rung = max(abs(v.x) - wide, abs(v.y) - len); float3 bar_ = lerp(v.y * sign(sa) > 0 ? lerp(MAIN, PALE, .45) : lerp(SPARK, PALE, .35), PALE, .3 * on) * (.55 + .7 * on); col += lerp(SPARK, PALE, .3) * exp(-max(rung, 0) * 26) * sq(on) * .75; col = lerp(col, bar_, in_(rung) * .95); float ball = length(float2(v.x, abs(v.y) - len)) - wide * 2.0; col = lerp(col, PALE, in_(ball));
        }
    }
    return whole(q, col, p.x * .22 + p.y * .3);
}
// What it looks like very close: everything has walls, and everything lives.
float4 cells(At q)
{
    float2 p = q.p * 2.5 + float2(q.t * .06, 0); p += .16 * sin(p.yx * 1.9 + q.t * .35); float2 n = floor(p), f = frac(p), v0 = 0, id = 0; float m = 9; [loop] for (int j = 0; j < 9; j++) { float2 g = float2(j % 3, j / 3) - 1; float4 h = hash4(n + g); float2 v = g + .5 + .38 * sin(q.t * (.25 + .3 * h.z) + h.xy * TAU) - f; float d = dot(v, v); if (d < m) { m = d; v0 = v; id = g; } }
    float e = 9; [loop] for (int k = 0; k < 9; k++) { float2 g = id + float2(k % 3, k / 3) - 1; float4 h = hash4(n + g); float2 v = g + .5 + .38 * sin(q.t * (.25 + .3 * h.z) + h.xy * TAU) - f, w = v - v0; float l = dot(w, w); if (l > 1e-4) { float d = dot(.5 * (v + v0), w / sqrt(l)); e = -log(exp(-e * 22) + exp(-d * 22)) / 22; } }
    float4 r = hash4(n + id); float on = level((uint)(r.x * 24)), c_ = sqrt(m), swell = smoothstep(.02, .30, e); float3 tint_ = r.y < .30 ? SPARK : r.y < .72 ? MAIN : lerp(MAIN, PALE, .5); float3 col = lerp(lerp(GROUND, SECOND, .65), tint_, .28 + .62 * swell * (.45 + .75 * on)); float2 nrm = -v0 / max(c_, .01) * (1 - swell); float lit = saturate(dot(normalize(float3(nrm, .75)), normalize(float3(-.55, -.65, .65)))); col *= .52 + .72 * lit; col += PALE * pow(lit, 16) * .75;
    float wall = 1 - smoothstep(.018, .070, e); col = lerp(col, lerp(SECOND, GROUND, .3), wall * .85); col += lerp(SPARK, PALE, .4) * exp(-sq((e - .085) * 34)) * (.28 + .75 * on); float core = .10 + .07 * on + .03 * hit.x; col = lerp(col, lerp(PALE, SPARK, .35), smoothstep(core + .03, core - .02, c_) * .92); col += SPARK * exp(-max(c_ - core, 0) * 8) * (.20 + .8 * on); col = lerp(col, SECOND, smoothstep(core * .45, core * .35, length(v0 + core * .2)) * .8); return whole(q, col, r.z * .5 + e * .3);
}
#define FLAT_OUT [branch] if (q.full < .01) return 0;
float3 look_(float2 p, float lean, float yaw) { float3 d = normalize(float3(p.x, -p.y, 1.55)); d.xy = turn(d.xy, lean); d.xz = turn(d.xz, yaw); return d; }
float3 evening(float3 d) { float u = saturate(d.y * 1.5 + .02); float3 c = lerp(lerp(PALE, MAIN, smoothstep(0, .55, u)), SECOND, .75 * smoothstep(.45, 1.1, u)); float s = dot(d, normalize(float3(0, .17, 1))); return c + SPARK * .55 * pow(saturate(s), 14) * (.6 + .8 * low.x) + PALE * smoothstep(.976, .981, s); }
// Low over the water, between mountains.
float land(float2 p) { float k = smoothstep(.5, 3.4, abs(p.x)); [branch] if (k <= 0) return -.2; return ((noise(p * .55) * 1.95 + noise(p * 1.45 + 7) * .70) * k - .16) * 1.25; }
float4 flight(At q)
{
    FLAT_OUT float t = q.t * 1.5; float3 o = float3(.5 * sin(t * .13), .62, t), d = look_(q.p, .10 * sin(t * .17), .08 * sin(t * .11)); float3 col = evening(float3(d.x, abs(d.y), d.z)); float z = .4, h = 0, hit_ = 0; float3 p = o;
    // Below the surface the ray goes on upwards.
    [loop] for (int i = 0; i < 34; i++) { p = o + d * z; p.y = abs(p.y); if (p.y > 3.2 && z > 2) break; h = p.y - land(p.xz); if (h < .005 * z) { hit_ = 1; break; } z += clamp(h * .62, .02 + .014 * z, 2.2); if (z > 24) break; }
    [branch] if (hit_ > .5)
    {
        float e = .03 + .004 * z, g = land(p.xz); float3 n = normalize(float3(g - land(p.xz + float2(e, 0)), e, g - land(p.xz + float2(0, e)))); float sun = saturate(dot(n, normalize(float3(-.35, .5, .75))));
        float3 rock = lerp(lerp(GROUND, SECOND, .6), MAIN, saturate(sun * 1.1)); rock = lerp(rock, PALE, smoothstep(.55, .95, n.y) * smoothstep(.5, 1.5, p.y));
        // Lines of equal height light up as the music goes through them.
        float line_ = abs(frac(p.y * 5) - .5), thin = .05 + .012 * z; rock += SPARK * smoothstep(thin * 1.6, thin * .4, line_) * level((uint)(p.y * 9) % 24) * .9 * saturate(1.5 - z * .10); col = lerp(rock, col, 1 - exp(-z * z * .0042));
    }
    [branch] if (o.y + d.y * z < 0 && d.y < 0) { float w = o.y / -d.y; float2 at_ = (o + d * w).xz; float r = noise(at_ * float2(5, 2.2) + t * .8) - .5 + .5 * (noise(at_ * 13 - t) - .5); col = lerp(col * .80, SECOND, .16) + PALE * pow(saturate(.5 + r), 5) * .55 * exp(-w * .10) * (.5 + low.y); }
    return float4(tame(col), 1) * q.full;
}
// A hall without end. Light runs through it with the beat, and the floor is polished.
float4 hall(At q)
{
    FLAT_OUT float t = q.t * 1.1; float3 o = float3(0, 1.05 + .06 * sin(t * .4), t * 1.3), d = look_(q.p, .05 * sin(t * .21), .22 * sin(t * .13)), p; float z = .05, m = 0, shine_ = 0; const float top = 2.7;
    [loop] for (int i = 0; i < 44; i++)
    {
        p = o + d * z; float2 c = float2(abs(p.x) - 1.5, frac(p.z * .5) * 2 - 1); c.x = p.x == 0 ? 9 : min(abs(c.x), abs(c.x - 2.2)); float y = abs(p.y); float col_ = length(c) - .26 - .07 * smoothstep(top - .5, top, y) - .05 * smoothstep(.25, 0, y); float wall = 4.75 - abs(p.x);
        m = min(min(col_, wall), top - y); shine_ += .020 * exp(-max(col_, 0) * 6) * exp(-sq((frac((p.z - t * 4.2) / 9) - .5) * 9)) * (.5 + 1.2 * hit.x + low.x); if (m < .0025 * z || z > 34) break; z += m * .85;
    }
    float wave = exp(-sq((frac((p.z - t * 4.2) / 9) - .5) * 9)), y = abs(p.y), roof = step(top - .03, y), wall = step(4.70, abs(p.x)); float2 c = float2(p.x, (frac(p.z * .5) * 2 - 1)); float3 n = roof > .5 ? float3(0, -1, 0) : wall > .5 ? float3(-sign(p.x), 0, 0) : normalize(float3(((abs(p.x) < 2.6 ? abs(p.x) - 1.5 : abs(p.x) - 3.7)) * sign(p.x) + .0001, 0, c.y));
    float lit = .35 + .65 * saturate(dot(n, normalize(float3(-.4 * sign(p.x), .1, -.8)))); float3 col = lerp(lerp(SECOND, MAIN, saturate(lit * 1.3 - .2)), PALE, .85 * saturate(lit * 1.9 - .95)); col = lerp(col, sky(reflect(d, n)), .20); col += lerp(SPARK, PALE, .3) * wave * (.55 + .7 * low.x + .5 * hit.x);
    float ring_y = abs(frac(y * 1.25) - .5); col += SPARK * (1 - roof) * smoothstep(.05, .02, ring_y) * level((uint)(abs(floor(p.z * .5)) * 5 + y * 3) % 24) * 1.1;
    float3 far = lerp(PALE, MAIN, .35 + .2 * sin(t * .3)); col = lerp(far, col, exp(-z * .075)); col += SPARK * shine_;
    [branch] if (p.y < 0) { float w = o.y / -d.y; float2 at_ = (o + d * w).xz; float2 tile = abs(frac(at_) - .5); float f = .30 + .55 * pow(1 - abs(d.y), 4); col = lerp(lerp(SECOND, MAIN, .35) * .7, col, f + .18) + PALE * .20 * smoothstep(.485, .497, max(tile.x, tile.y)) * exp(-w * .25); }
    return float4(tame(col), 1) * q.full;
}
// Mercury that floats, meets and parts.
float4 mercury(At q)
{
    FLAT_OUT float t = q.t * .8; float3 o = float3(0, 0, -4.2), d = look_(q.p * .98, 0, 0); float3 back = lerp(lerp(PALE, MAIN, saturate(.42 + .42 * q.p.y)), SECOND, saturate(.6 * q.p.y - .25)); back = lerp(back, PALE, .35 * exp(-dot(q.p, q.p) * .8));
    float3 at_[6]; float R[6]; [unroll] for (int k = 0; k < 6; k++) { float a = k * 1.0472 + t * .22 + .5 * sin(t * .31 + k * 2); at_[k] = float3(cos(a) * (2.05 + .30 * sin(t * .5 + k)), sin(a) * (1.18 + .16 * sin(t * .43 + k * 1.7)), .55 * sin(t * .37 + k * 2.4)); R[k] = .40 + .10 * sin(k * 5.1) + .26 * band((uint)k % 5) + .08 * hit.x; }
    float z = 2.6, m = 1; float3 p = 0; bool on = false;
    [loop] for (int i = 0; i < 30; i++) { p = o + d * z; float s = 0; [unroll] for (int k = 0; k < 6; k++) s += exp(-5.5 * (length(p - at_[k]) - R[k])); m = -log(s + 1e-9) / 5.5; if (m < .004) { on = true; break; } z += m * .92; if (z > 6.2) break; }
    float3 col = back + SPARK * .20 * exp(-max(m, 0) * 5) * (.5 + low.x);
    [branch] if (on)
    {
        float3 n = 0; [unroll] for (int k = 0; k < 6; k++) { float3 v = p - at_[k]; float l = length(v); n += v / l * exp(-5.5 * (l - R[k])); } n = normalize(n + .05 * sin(p.yzx * 7 + t * 2) * (.3 + low.x)); float3 w = reflect(d, n); float edge = pow(1 - saturate(-dot(n, d)), 3);
        // Mercury shows its neighbours too.
        float near = 0; [unroll] for (int k = 0; k < 6; k++) { float3 v = at_[k] - p; float b = dot(v, w); near = max(near, step(.35, b) * smoothstep(R[k] * 1.25, R[k] * .2, length(v - w * b))); }
        col = lerp(sky(w), lerp(SECOND, SPARK, .45 + .4 * w.y), near * .55); col = lerp(col, PALE, edge * .55);
    }
    return float4(tame(col), 1) * q.full;
}
// Through the city, whose houses are as high as their part of the sound, after the rain.
float4 city(At q)
{
    FLAT_OUT float t = q.t * 1.25; float3 o = float3(.5 + .16 * sin(t * .3), .55 + .12 * sin(t * .23), t * 1.6), d = look_(q.p, .07 * sin(t * .19), .10 * sin(t * .15)); float wet = 0, far = 0; float3 col = 0; bool on = false; float3 n = 0, p = 0; float2 id = 0; float tall = 0;
    [loop] for (int part_ = 0; part_ < 2; part_++)
    {
        float2 cell = floor(o.xz), s = d.xz >= 0 ? 1 : -1, inv = 1 / (abs(d.xz) + 1e-5), next = (d.xz >= 0 ? cell + 1 - o.xz : o.xz - cell) * inv; float ground_ = d.y < 0 ? o.y / -d.y : 1e5, z = 0;
        [loop] for (int i = 0; i < (part_ ? 14 : 30); i++)
        {
            [branch] if (abs(cell.x) > .5)
            {
                float4 r = hash4(cell + 40); uint k = (uint)(r.w * 24); tall = (.35 + 1.5 * r.x * r.x + .10 * min(abs(cell.x), 5)) * (.62 + .75 * level(k)); float3 half_ = float3(.30 + .12 * r.y, tall * .5, .30 + .12 * r.z), c = float3(cell.x + .5, tall * .5, cell.y + .5);
                float3 id_ = 1 / (d + 1e-5), a = (c - o) * id_, b = half_ * abs(id_), lo = a - b, hi = a + b; float in_z = max(lo.x, max(lo.y, lo.z)), out_z = min(hi.x, min(hi.y, hi.z));
                if (in_z < out_z && out_z > 0 && in_z < ground_) { on = true; z = max(in_z, 0); p = o + d * z; n = lo.x > lo.y && lo.x > lo.z ? float3(-sign(d.x), 0, 0) : lo.y > lo.z ? float3(0, -sign(d.y), 0) : float3(0, 0, -sign(d.z)); id = cell; break; }
            }
            if (min(next.x, next.y) > ground_) break;
            if (next.x < next.y) { cell.x += s.x; next.x += inv.x; } else { cell.y += s.y; next.y += inv.y; }
        }
        far += on ? z : 0; if (on || d.y >= 0 || part_) break;
        // The street has it all again.
        o += d * ground_; far += ground_; float w = noise(o.xz * float2(9, 5)) - .5; d = normalize(float3(d.x + w * .05, -d.y, d.z)); o.y = .001; wet = 1;
        col = PALE * smoothstep(.03, .02, abs(abs(o.x - .5) - .42)) * .8 + PALE * smoothstep(.02, .012, abs(o.x - .5)) * step(frac(o.z * 1.5), .5) * .8;
    }
    float3 street = col; col = evening(float3(d.x, abs(d.y), d.z));
    [branch] if (on)
    {
        float2 u = abs(n.x) > .5 ? p.zy : p.xy; float2 g = u * float2(9, 11), f = frac(g); float4 r = hash4(floor(g) + id * 13); float win = abs(n.y) > .5 ? 0 : step(.16, f.x) * step(f.x, .80) * step(.22, f.y) * step(f.y, .80) * step(p.y, tall - .06); uint k = (uint)(hash4(id + 40).w * 24);
        float3 wall = lerp(GROUND, SECOND, .55 + .45 * abs(n.z)); wall = lerp(wall, MAIN, .30 * saturate(p.y / tall) + (abs(n.y) > .5 ? .4 : 0)); wall = lerp(wall, evening(reflect(d, n) * float3(1, 1, 1)), .22);
        float lamp = step(1 - .30 - .65 * level(k) * saturate(1.3 - p.y / tall * .7), r.x); wall = lerp(wall, r.y < .3 ? SPARK : PALE, win * lamp * .95); wall += SPARK * smoothstep(.030, .010, tall - p.y) * (.35 + 1.1 * level(k)); col = lerp(wall, evening(float3(d.x, .06, d.z)), 1 - exp(-far * .085));
    }
    [branch] if (wet > .5) col = lerp(SECOND * .55, col, .62) + street * exp(-far * .05);
    return float4(tame(col), 1) * q.full;
}
// A hole through space, tiled with glass.
float2 bend(float z) { return float2(sin(z * .21) * 1.1 + sin(z * .083) * 1.6, cos(z * .17) * .9 + sin(z * .061) * 1.1); }
float4 wormhole(At q)
{
    FLAT_OUT float t = q.t * 2.6; float2 b = bend(t), ahead_ = bend(t + 1.2) - b; float3 o = float3(b, t), d = normalize(float3(q.p.x + ahead_.x * 1.1, -q.p.y + ahead_.y * 1.1, 1.25)); d.xy = turn(d.xy, .25 * sin(t * .06)); float z = .1; float3 p = o; float glow_ = 0;
    [loop] for (int i = 0; i < 40; i++) { p = o + d * z; float R = 1.25 + .10 * sin(p.z * 1.3) + .13 * low.x * sin(p.z * .9 - t * 1.4), m = R - length(p.xy - bend(p.z)); if (m < .003 * z || z > 26) break; glow_ += .012 * exp(-m * 5); z += m * .72; }
    float2 v = p.xy - bend(p.z); float a = atan2(v.y, v.x) / TAU + p.z * .018; float2 g = float2(a * 14, p.z * 1.5); g.x += .5 * fmod(abs(floor(g.y)), 2); float2 f = abs(frac(g) - .5), id = float2(fmod(floor(g.x) + 28, 14), floor(g.y)); float4 r = hash4(id); uint k = (uint)(r.x * 24); float e = .010 * z + .008;
    float3 n = normalize(float3(-v, 0) + (r.yzw - .5) * .55); float3 col = lerp(sky(reflect(d, n)), lerp(MAIN, SPARK, r.y), .38); float on = level(k); col += lerp(SPARK, PALE, r.z) * on * on * 1.25 * smoothstep(.5, .1, max(f.x, f.y)) * step(.35, r.w); float gap = smoothstep(.5 - .055 - e, .5 - .035, max(f.x, f.y * 1.0));
    col = lerp(col, lerp(MAIN, PALE, .35) * (.42 + 1.3 * exp(-sq((frac((p.z - t * 1.6) / 11) - .5) * 10)) * (.5 + hit.x + low.x)), gap); col = lerp(lerp(PALE, SPARK, .25), col, exp(-z * .085)) + SPARK * glow_ * .5;
    return float4(tame(col), 1) * q.full;
}
// A building that is hollow in every wall, down to the smallest. Rooms too small to be seen from so far away close softly, or they
// would flicker.
float hollow(float3 p, float far) { float d = -9, s = 1; [unroll] for (int k = 0; k < 4; k++) { float3 a = abs(frac(p * s * .5) * 2 - 1); a = 1 - a; s *= 3; float3 r = abs(1 - 3 * a); float3 m = max(r, r.yzx); d = max(d, (min(m.x, min(m.y, m.z)) - 1) / s - max(far * .0060 - .22 / s, 0)); } return d; }
float4 temple(At q)
{
    FLAT_OUT float t = q.t * .42; float3 o = float3(1, 1, t * 1.3), d = look_(q.p, t * .22, .30 * sin(t * .41)); d.yz = turn(d.yz, .24 * sin(t * .31)); float z = .02, m = 0, used = 0; float3 p = o;
    [loop] for (int i = 0; i < 52; i++) { p = o + d * z; m = hollow(p, z); if (m < .0011 * z + .0002 || z > 9) break; z += m; used += 1; }
    const float2 e = float2(.0014 + .0012 * z, 0); float3 n = normalize(float3(hollow(p + e.xyy, z), hollow(p + e.yxy, z), hollow(p + e.yyx, z)) - m + 1e-6); float open = 1 - used / 52; float light = saturate(dot(n, normalize(float3(.5, .75, -.6)))) * .7 + .3;
    float3 col = lerp(SECOND, lerp(MAIN, PALE, .30 + .45 * n.y), light) * (.30 + .80 * open); col = lerp(col, sky(reflect(d, n)), .24);
    // Its smallest rooms are lit, wave after wave.
    float3 g = abs(frac(p * 13.5) - .5); float cell = lerp(.35, smoothstep(.36 - .03 - .05 * z, .36 + .03 + .05 * z, max(g.x, min(g.y, g.z))), saturate(1.7 - z * .55)), wave = exp(-sq((frac((z - q.t * 1.5) / 3.2) - .5) * 5)); col += lerp(SPARK, PALE, .25) * (cell * (.35 + .9 * low.y) * wave + .55 * wave * hit.x + .020 * used * low.x * .6);
    col = lerp(lerp(PALE, SPARK, .35), col, exp(-z * .31)); return float4(tame(col), 1) * q.full;
}
// A thing that is folded out of itself eight times over, and never finds its last shape. The second part says where it is hot.
float2 folded(float3 p, float a, float b)
{
    float s = 1, near = 9; p = abs(p); [unroll] for (int k = 0; k < 8; k++) { if (p.x + p.y < 0) p.xy = -p.yx; if (p.x + p.z < 0) p.xz = -p.zx; if (p.y + p.z < 0) p.yz = -p.zy; p.xy = turn(p.xy, a); p.yz = turn(p.yz, b); p = p * 1.86 - .86; s *= 1.86; near = min(near, dot(p, p)); }
    return float2((length(p) - 1.25) / s, near);
}
float4 relic(At q)
{
    FLAT_OUT float t = q.t * .5, a = .30 * sin(t * .37) + .05 * own.z, b = .34 * sin(t * .29 + 1) - .04 * low.x; float3 o = float3(0, 0, -2.75), d = normalize(float3(q.p.x, -q.p.y, 1.55)); float yaw = t * .42, tilt = .45 * sin(t * .23); o.yz = turn(o.yz, tilt); d.yz = turn(d.yz, tilt); o.xz = turn(o.xz, yaw); d.xz = turn(d.xz, yaw);
    float3 back = lerp(lerp(MAIN, SECOND, saturate(.35 + .55 * length(q.p))), GROUND, .30 * saturate(length(q.p) - .5)), col = back; float side = dot(o, d), in_ball = side * side - dot(o, o) + 3.6, halo = 0;
    [branch] if (in_ball > 0)
    {
        float z = max(-side - sqrt(in_ball), .02), end = -side + sqrt(in_ball), used = 0; float2 m = 1; float3 p = o; bool on = false; [loop] for (int i = 0; i < 46; i++) { p = o + d * z; m = folded(p, a, b); if (m.x < .0016 * z) { on = true; break; } halo += .020 * exp(-m.x * 14); z += m.x * .92; used += 1; if (z > end) break; }
        [branch] if (on)
        {
            const float2 e = float2(.0022 * z, 0); float3 n = normalize(float3(folded(p + e.xyy, a, b).x, folded(p + e.yxy, a, b).x, folded(p + e.yyx, a, b).x) - m.x + 1e-7); float open = 1 - used / 46, r = length(p), lit = saturate(dot(n, normalize(float3(.4, .8, -.45)))) * .7 + .3;
            float w = sqrt(m.y); col = lerp(lerp(SECOND, MAIN, saturate(w * 1.5)), lerp(SPARK, PALE, saturate(w * 1.2 - .3)), smoothstep(.35, 1.05, w)) * lit * (.25 + .95 * open); col = lerp(col, sky(reflect(d, n)), .22); float wave = exp(-sq((frac(r * .75 - q.t * .45) - .5) * 6)); col += lerp(SPARK, PALE, .4) * wave * (.18 + .75 * low.x + .55 * hit.x) * (.35 + .65 * open); col = any_(tame(col), r * .42 + w * .25);
        }
    }
    col += SPARK * halo * (.35 + .8 * low.x + .5 * hit.x); return float4(tame(col), 1) * q.full;
}
// The same rule that makes the flat sets of numbers, in space: a fruit covered with fruits. The second part says how deep in it one is.
float2 bulb_(float3 p, float n)
{
    float3 z = p; float r = length(p), dr = 1, near = 9; [loop] for (int k = 0; k < 4; k++) { if (r > 1.6) break; float th = acos(clamp(z.z / r, -1, 1)) * n, ph = atan2(z.y, z.x) * n, r3 = pow(r, n - 1); dr = r3 * n * dr + 1; r3 *= r; float s = sin(th); z = r3 * float3(s * cos(ph), s * sin(ph), cos(th)) + p; r = length(z); near = min(near, dot(z, z)); }
    return float2(.5 * log(max(r, 1e-4)) * r / dr, near);
}
float4 bulb(At q)
{
    FLAT_OUT float t = q.t * .34, n = 7 + 1.4 * sin(t * .31) + .20 * low.x; float3 o = float3(0, 0, -2.35 + .25 * sin(t * .5)), d = normalize(float3(q.p.x, -q.p.y, 1.85)); float yaw = t * .5, tilt = .9 + .5 * sin(t * .27); o.yz = turn(o.yz, tilt); d.yz = turn(d.yz, tilt); o.xy = turn(o.xy, yaw); d.xy = turn(d.xy, yaw);
    float far = length(q.p); float3 col = lerp(lerp(PALE, MAIN, saturate(far * 1.15 - .05)), SECOND, saturate(far - .55)); float side = dot(o, d), in_ball = side * side - dot(o, o) + 1.56, halo = 0;
    [branch] if (in_ball > 0)
    {
        float z = max(-side - sqrt(in_ball), .02), end = -side + sqrt(in_ball), used = 0; float2 m = 1; float3 p = o; bool on = false; [loop] for (int i = 0; i < 34; i++) { p = o + d * z; m = bulb_(p, n); if (m.x < .0018 * z) { on = true; break; } halo += .022 * exp(-m.x * 16); z += m.x; used += 1; if (z > end) break; }
        [branch] if (on)
        {
            const float2 e = float2(.0024 * z, 0); float3 v = normalize(float3(bulb_(p + e.xyy, n).x, bulb_(p + e.yxy, n).x, bulb_(p + e.yyx, n).x) - m.x + 1e-7); float open = 1 - used / 34, lit = saturate(dot(v, normalize(-d + float3(.5, .4, .3)))) * .75 + .25, w = saturate(m.y * 1.15), r = length(p);
            col = lerp(lerp(SPARK, MAIN, smoothstep(.10, .55, w)), lerp(SECOND, PALE, saturate(r * 2.2 - 1.45)), smoothstep(.45, 1, w)) * lit * (.32 + .95 * open); col = lerp(col, sky(reflect(d, v)), .20 + .35 * pow(1 - saturate(-dot(v, d)), 3)); float wave = exp(-sq((frac(r * 1.6 - q.t * .40) - .5) * 6)); col += lerp(SPARK, PALE, .4) * smoothstep(.55, .05, w) * (.20 + .9 * low.x + .5 * hit.x) + SPARK * wave * .30 * (low.x + hit.x); col = any_(tame(col), r * .75 + w * .35);
        }
    }
    col += lerp(SPARK, PALE, .3) * halo * (.25 + .7 * low.x + .5 * hit.x); return float4(tame(col), 1) * q.full;
}// A shaft whose walls are built of blocks, each with blocks of its own, straight down, and the beat pushes.
float2 shaft_(float3 p, float a)
{
    p.xy = turn(p.xy, p.z * .11 + .5 * sin(p.z * .07)); float r = length(p.xy), an = (frac(atan2(p.y, p.x) / TAU * 6) - .5) / 6 * TAU; float3 u = float3(1.75 - r * cos(an), r * sin(an), (frac(p.z * .5) - .5) * 2); float s = 1, near = 9, d = u.x;
    [unroll] for (int k = 0; k < 4; k++) { u.yz = abs(u.yz); if (u.y < u.z) u.yz = u.zy; float tall = .52 - .10 * k; float3 b = abs(float3(u.x, u.y - .52, u.z - .02)) - float3(tall, .25 + .10 * a, .60 - .15 * a); d = min(d, (length(max(b, 0)) + min(max(b.x, max(b.y, b.z)), 0) - .02) / s); near = min(near, abs(b.y) + abs(b.z)); u.x -= .30; u.y -= .52; u.yz = turn(u.yz, .785 * a); u *= 2.1; s *= 2.1; }
    return float2(d, near);
}
float4 shaft(At q)
{
    FLAT_OUT float t = q.t * .95, a = .55 + .45 * sin(q.t * .13); float3 o = float3(.14 * sin(t * .4), .14 * cos(t * .31), t), d = normalize(float3(q.p.x, -q.p.y, 1.05)); d.xy = turn(d.xy, .5 * sin(t * .10)); d.xz = turn(d.xz, .12 * sin(t * .27)); float z = .05, used = 0, halo = 0; float2 m = 1; float3 p = o;
    [loop] for (int i = 0; i < 48; i++) { p = o + d * z; m = shaft_(p, a); if (m.x < .0016 * z || z > 13) break; halo += .0035 * exp(-m.x * 26); z += m.x * .84; used += 1; }
    const float2 e = float2(.0016 * z + .0006, 0); float3 n = normalize(float3(shaft_(p + e.xyy, a).x, shaft_(p + e.yxy, a).x, shaft_(p + e.yyx, a).x) - m.x + 1e-7); float open = 1 - used / 48, r = length(p.xy), lit = saturate(dot(n, normalize(float3(-p.xy, -.9)))) * .8 + .2, w = saturate((1.75 - r) * 1.5);
    float3 col = lerp(lerp(GROUND, lerp(SECOND, MAIN, .25 + .75 * lit), .35 + .65 * lit), PALE, .55 * w * w * lit) * (.12 + 1.0 * open * open); col = lerp(col, sky(reflect(d, n)), .18); float front = exp(-sq((frac((p.z - t * 2.6) / 5.5) - .5) * 7)), seam = smoothstep(.055 + .02 * z, .015, abs(frac(r * 5) - .5)) * smoothstep(1.72, 1.5, r); col += lerp(SPARK, PALE, .35) * (seam * 1.1 * sq(level((uint)(abs(p.z) * 5) % 24)) + smoothstep(.22, .02, w) * (.18 * low.x + .55 * front * (.4 + hit.x))); col += SPARK * front * .16 * (.3 + low.x + hit.x);
    col = lerp(lerp(PALE, SPARK, .45), col, exp(-z * z * .016)) + SPARK * halo * (.4 + low.x); return float4(any_(tame(col), p.z * .11 + r * .20), 1) * q.full;
}
// Gate after gate of light, each turned a little further.
float4 gates(At q)
{
    FLAT_OUT float t = q.t * 1.15, at_ = frac(t), n0 = floor(t); float2 p = q.p; float a0 = atan2(p.y, p.x), r = length(p) + .001; float3 col = lerp(lerp(MAIN, SECOND, saturate(.25 + r * .6)), GROUND, .30) * (.55 + .30 * low.x); float fog = noise(float2(a0 * 0 + q.n.x * 2 + q.n.y, log(r) * 1.6 - t * .35)) ; col += lerp(MAIN, SPARK, .35) * fog * fog * .55; float3 light = 0; float shut = 1;
    [loop] for (int i = 0; i < 13; i++)
    {
        float z = (i + 1 - at_) * .74 + .10, n = n0 + i, turn_ = .34 * sin(n * .21) + n * .105 + .15 * sin(q.t * .2); float2 bend_ = float2(sin((t + z) * .37) - sin(t * .37), cos((t + z) * .29) - cos(t * .29)) * .42; float2 v = turn(p * z / 1.05 - bend_, turn_); uint kind = (uint)abs(fmod(n, 4)); float l = level((uint)abs(fmod(n * 5, 24))), size = 1.0 + .10 * l;
        float2 e = abs(v) - size + .16; float d = kind == 3 ? (abs(v.x) * .866 + abs(v.y) * .5 > abs(v.y) ? abs(v.x) * .866 + abs(v.y) * .5 : abs(v.y)) - size * .98 : length(max(e, 0)) + min(max(e.x, e.y), 0) - .16; float beat_ = exp(-sq((frac((n - q.t * 3.1) / 7) - .5) * 5)), near = smoothstep(.10, .55, z), far = exp(-z * .20) * near; float w = .020 + .012 * l; float line_ = abs(abs(d) - .045) - w * .35, aa = px() * z;
        float3 tint_ = kind == 0 ? SPARK : kind == 1 ? lerp(MAIN, PALE, .35) : kind == 2 ? PALE : lerp(SPARK, MAIN, .5); float on = .38 + .85 * l + 1.0 * beat_ * (.35 + hit.x); light += tint_ * (smoothstep(aa, -aa, line_) * 1.15 + .42 * exp(-max(line_, 0) * 15) + .10 * exp(-max(line_, 0) * 3.6)) * on * far * shut;
        // The frame itself hides a little of what is behind, and its wall catches the light.
        float frame = smoothstep(.10 + aa, .10 - aa, abs(d)); shut *= 1 - .45 * frame * near; light += tint_ * step(0, d) * exp(-d * 2.6) * .07 * on * far;
    }
    float core = exp(-r * (5.0 - 1.5 * hit.x - low.x)); col = col + light + lerp(SPARK, PALE, .5) * core * 1.1; return float4(any_(tame(col), log(r) * .3 - t * .06), 1) * q.full;
}
// Balls of mirror and the rods between them, on and on in every direction.
float2 net(float3 p, float R) { float3 g = abs(frac(p * .5 + .5) * 2 - 1); float ball = length(g) - R; float3 s = g * g; float rod = sqrt(min(s.x + s.y, min(s.y + s.z, s.z + s.x))) - .075; return ball < rod ? float2(ball, 1) : float2(rod, 0); }
float4 lattice(At q)
{
    FLAT_OUT float t = q.t * .52, R = .34 + .07 * low.x + .04 * hit.x; float3 o = float3(1 + .30 * sin(t * .7), 1 + .30 * cos(t * .55), t * 1.7), d = look_(q.p * 1.1, t * .20, .42 * sin(t * .31)); d.yz = turn(d.yz, .30 * sin(t * .23)); float z = .25, halo = 0; float2 m = 1; float3 p = o;
    [loop] for (int i = 0; i < 52; i++) { p = o + d * z; m = net(p, R); if (m.x < .0018 * z || z > 17) break; halo += .010 * exp(-m.x * 9); z += m.x * .95; }
    const float2 e = float2(.0012 * z + .0006, 0); float3 n = normalize(float3(net(p + e.xyy, R).x, net(p + e.yxy, R).x, net(p + e.yyx, R).x) - m.x + 1e-6), w = reflect(d, n); float3 id = floor(p * .5 + .5); float4 r = hash4(id.xy + id.z * 7); float l = level((uint)(r.x * 24)), lit = saturate(dot(n, normalize(float3(-.4, .75, -.5)))) * .75 + .25; float edge = pow(1 - saturate(-dot(n, d)), 3);
    // A ball mirrors its neighbours: one more look, only a short one.
    float3 col; [branch] if (m.y > .5) { float s = .12; float2 m2 = 1; [loop] for (int k = 0; k < 12; k++) { m2 = net(p + w * s, R); if (m2.x < .01 || s > 5) break; s += m2.x; } float3 seen = m2.x < .01 ? lerp(SECOND, MAIN, .5 + .4 * w.y) * (m2.y > .5 ? 1.05 : .75) : sky(w); col = lerp(seen, r.y < .35 ? SPARK : MAIN, .22 + .20 * r.z) * (.62 + .5 * lit); col += (r.y < .5 ? SPARK : PALE) * sq(l) * (.30 + .75 * hit.x) + PALE * edge * .45 + PALE * pow(saturate(dot(w, normalize(float3(-.4, .75, -.5)))), 30); }
    else { float run = frac((p.x + p.y + p.z) * .25 - q.t * .45); col = lerp(SECOND, MAIN, lit) * (.45 + .6 * lit) + lerp(SPARK, PALE, .4) * exp(-sq((run - .5) * 10)) * (.35 + 1.1 * low.x + .5 * hit.x); }
    float3 far = lerp(lerp(PALE, SPARK, .35), MAIN, saturate(.35 - d.y * .9)); col = lerp(far, col, exp(-z * z * .010)) + SPARK * halo * (.5 + low.x); return float4(any_(tame(col), r.w * .3 + z * .05), 1) * q.full;
}
// One surface without an edge parts all of space in two halves, and we are in one of them.
// Where we fly there is room for us.
float2 way_(float z) { return float2(.785 + .45 * sin(z * .23), 1.57 + .40 * sin(z * .31 + 1)); }
float gyr(float3 p, float thick) { return max((abs(dot(sin(p), cos(p.yzx))) - thick) * .52, .62 - length(p.xy - way_(p.z))); }
float4 gyroid(At q)
{
    FLAT_OUT float t = q.t * .74, thick = .13 + .10 * low.x; float3 o = float3(way_(t * 2.0), t * 2.0), d = look_(q.p * 1.25, t * .16, .30 * sin(t * .27)); d.yz = turn(d.yz, .22 * sin(t * .33)); float z = .3, used = 0, halo = 0, m = 1; float3 p = o;
    [loop] for (int i = 0; i < 50; i++) { p = o + d * z; float fine = .030 * sin(p.x * 9) * sin(p.y * 9) * sin(p.z * 9); m = gyr(p, thick) + fine * .5; if (m < .002 * z || z > 16) break; halo += .012 * exp(-m * 10); z += m; used += 1; }
    const float2 e = float2(.004 + .001 * z, 0); float3 n = normalize(float3(gyr(p + e.xyy, thick), gyr(p + e.yxy, thick), gyr(p + e.yyx, thick)) - gyr(p, thick) + 1e-6); n = normalize(n + .16 * cos(p * 9) * sin(p.yzx * 9)); float open = 1 - used / 50, lit = saturate(dot(n, normalize(float3(-.4, .7, -.55)))) * .8 + .2, side = dot(sin(p), cos(p.yzx)) > 0 ? 1 : 0; float edge = pow(1 - saturate(-dot(n, d)), 3);
    float3 skin = lerp(lerp(SECOND, MAIN, lit), lerp(MAIN, SPARK, .55 + .4 * lit), side); float3 col = skin * (.28 + .95 * lit) * (.35 + .75 * open); col = lerp(col, sky(reflect(d, n)), .24 + .3 * edge); float veins = abs(frac(dot(p, float3(.35, .5, .4)) * 2.0) - .5); uint part = (uint)abs(floor(dot(p, float3(.35, .5, .4)) * 2.0)) % 24; col += lerp(SPARK, PALE, .45) * smoothstep(.085 + .01 * z, .03, veins) * sq(level(part)) * 1.15;
    float front = exp(-sq((frac((z - q.t * 2.6) / 8) - .5) * 7)); col += lerp(SPARK, PALE, .3) * front * (.12 + .45 * low.x + .55 * hit.x) * (.35 + .65 * lit) + PALE * edge * .30; col = lerp(lerp(PALE, SPARK, .4), col, exp(-z * z * .014)) + SPARK * halo * (.45 + low.x); return float4(any_(tame(col), dot(p, .055) + side * .33), 1) * q.full;
}
// Over a field of columns that rise and fall as the song does, wave after wave, out from the middle.
float4 blocks(At q)
{
    FLAT_OUT float t = q.t * .80; float3 o = float3(3.0 * sin(t * .17), 5.4 + .8 * sin(t * .21), t * 2.2), d = look_(q.p, .16 * sin(t * .19), .30 * sin(t * .13)); d.yz = turn(d.yz, .60 + .10 * sin(t * .27)); float3 bg = evening(float3(d.x, abs(d.y), d.z)); float3 col = bg, n = 0, p = 0; bool on = false; float z = 0, tall = 0, lv = 0; float2 id = 0; float halo = 0;
    // Nothing is higher than this.
    const float most = 2.9; float skip_ = d.y < 0 ? max((o.y - most) / -d.y, 0) : 0; float3 s0 = o + d * skip_; float2 cell = floor(s0.xz), s = d.xz >= 0 ? 1 : -1, inv = 1 / (abs(d.xz) + 1e-5), next = (d.xz >= 0 ? cell + 1 - s0.xz : s0.xz - cell) * inv + skip_; float ground_ = d.y < 0 ? o.y / -d.y : 0;
    [branch] if (d.y < -.01) [loop] for (int i = 0; i < 44; i++)
    {
        float4 r = hash4(cell + 90); float2 v = cell + .5 - float2(0, o.z + 7); float far = length(v); lv = level((uint)min(far * 1.35 + r.x * 3, 23)); tall = .10 + 2.5 * lv * (.25 + .75 * r.y * r.y) + 1.05 * exp(-sq((frac(far * .055 - time.y * .30) - .5) * 9)) * (.4 + .6 * low.x) * step(.0, far); tall = min(tall, most - .02);
        float3 c = float3(cell.x + .5, tall * .5, cell.y + .5), h = float3(.43, tall * .5, .43), k = 1 / (d + 1e-5), a = (c - o) * k, b = h * abs(k), lo = a - b, hi = a + b; float in_z = max(lo.x, max(lo.y, lo.z)), out_z = min(hi.x, min(hi.y, hi.z)); if (in_z < out_z && out_z > 0) { on = true; z = max(in_z, 0); p = o + d * z; n = lo.x > lo.y && lo.x > lo.z ? float3(-sign(d.x), 0, 0) : lo.y > lo.z ? float3(0, 1, 0) : float3(0, 0, -sign(d.z)); id = cell; break; }
        if (min(next.x, next.y) > min(ground_, 34)) break; halo += .012 * lv; if (next.x < next.y) { cell.x += s.x; next.x += inv.x; } else { cell.y += s.y; next.y += inv.y; }
    }
    [branch] if (on)
    {
        float4 r = hash4(id + 90); float up = saturate(p.y / max(tall, .01)); float3 tint_ = r.z < .22 ? SPARK : lerp(MAIN, SECOND, r.w * .7); float2 u = abs(p.xz - id - .5) / .43; float rim_ = n.y > .5 ? smoothstep(.80, .90, max(u.x, u.y)) : smoothstep(.085, .03, tall - p.y); [flatten] if (n.y > .5) col = lerp(tint_, PALE, .22 + .55 * lv) * (.72 + .55 * lv); else col = tint_ * (abs(n.x) > .5 ? .62 : .42) * (.22 + .85 * up * up); col = lerp(col, sky(reflect(d, n)), n.y > .5 ? .18 : .14); col += lerp(SPARK, PALE, .35) * rim_ * (.35 + 1.25 * lv + .5 * hit.x); col = lerp(bg, col, exp(-z * z * .0019));
    }
    else if (d.y < -.01) { z = ground_; col = lerp(bg, lerp(GROUND, SECOND, .5) + SPARK * halo * .4, exp(-z * z * .0019)); }
    return float4(any_(tame(col + SPARK * halo * .22), length(id - float2(0, o.z + 7)) * .035 * (on ? 1 : 0) + .1), 1) * q.full;
}
// A knot of chrome that never comes undone.
float knot_(float3 p, float thin) { float a = atan2(p.z, p.x), r = length(p.xz) - 1.0; float2 v = turn(float2(r, p.y), a * 1.5); v.x = abs(v.x) - .40; v = turn(v, -a * 1.5 * 3); float2 e = abs(v) - thin; return (length(max(e, 0)) + min(max(e.x, e.y), 0) - .055) * .74; }
float4 knot(At q)
{
    FLAT_OUT float t = q.t * .5, thin = .085 + .035 * low.x + .02 * hit.x; float3 o = float3(0, 0, -4.1), d = normalize(float3(q.p.x, -q.p.y, 2.05)); float tilt = .85 + .55 * sin(t * .31), yaw = t * .55; float3 light_ = normalize(float3(-.5, .8, -.55)); float2 g = turn(q.p, .5) * 3.0 + float2(0, q.t * .10); float r2 = length(q.p); float3 back = lerp(lerp(PALE, MAIN, saturate(.10 + r2 * .95)), SECOND, saturate(r2 * .95 - .55)); float stripes = smoothstep(.02 + px() * 3, .0, abs(frac(g.y) - .5) - .16 * level((uint)(abs(floor(g.y)) * 3) % 24)); back = lerp(back, lerp(MAIN, SPARK, .55), stripes * .26); back += PALE * .32 * exp(-sq((frac(r2 * .8 - q.t * .30) - .5) * 9)) * (.3 + hit.x);
    o.yz = turn(o.yz, tilt); d.yz = turn(d.yz, tilt); light_.yz = turn(light_.yz, tilt); o.xz = turn(o.xz, yaw); d.xz = turn(d.xz, yaw); light_.xz = turn(light_.xz, yaw); float side = dot(o, d), ball = side * side - dot(o, o) + 2.6, halo = 0; float3 col = back;
    [branch] if (ball > 0)
    {
        float z = -side - sqrt(ball), end = -side + sqrt(ball), m = 1; float3 p = o; bool on = false; [loop] for (int i = 0; i < 50; i++) { p = o + d * z; m = knot_(p, thin); if (m < .0012 * z) { on = true; break; } halo += .016 * exp(-m * 12); z += m; if (z > end) break; }
        [branch] if (on) { const float2 e = float2(.0022, 0); float3 n = normalize(float3(knot_(p + e.xyy, thin), knot_(p + e.yxy, thin), knot_(p + e.yyx, thin)) - m + 1e-7), w = reflect(d, n); float lit = saturate(dot(n, light_)), edge = pow(1 - saturate(-dot(n, d)), 3), s = .08, dark = 1; [loop] for (int k = 0; k < 8; k++) { float h = knot_(p + w * s, thin); dark = min(dark, saturate(h / s * 3)); s += max(h, .04); if (s > 1.6) break; } float a = atan2(p.z, p.x) / TAU, run = frac(a * 2 - q.t * .30); col = lerp(sky(float3(w.x, w.y * .8 + .2 * w.z, w.z)), lerp(MAIN, SPARK, .5 + .5 * sin(a * TAU + t)), .30) * (.35 + .65 * dark) * (.62 + .60 * lit); col += PALE * (pow(saturate(dot(w, light_)), 40) * 1.2 + edge * .5) + lerp(SPARK, PALE, .35) * exp(-sq((run - .5) * 8)) * (.30 + .7 * low.x + .6 * hit.x); }
    }
    return float4(any_(tame(col + SPARK * halo * (.30 + .6 * low.x)), r2 * .4 + (q.p.x + q.p.y) * .15), 1) * q.full;
}
// Through clouds of gas where stars are made. They light up from within.
float4 nebula(At q)
{
    FLAT_OUT float t = q.t * .26, fly = frac(t); float3 col = lerp(GROUND, SECOND, .35 + .25 * q.p.y); float n0 = floor(t), clear_ = 1; float2 p = turn(q.p, .10 * sin(q.t * .11)); float3 light = 0;
    [loop] for (int i = 0; i < 6; i++)
    {
        float z = max(6 - i - fly, .02), n = n0 + 6 - i, near = smoothstep(.05, 1.5, z), far = smoothstep(6, 4.4, z); float4 r = hash4(float2(n, 5)); float2 u = turn(p, r.x * TAU) * (.30 + .34 * z) + r.yz * 30; float a = noise(u * 1.25), b = noise(u * 2.7 + a * 2.6 + q.t * .05), c = noise(u * 7.1 + b * 2.4 - q.t * .07); float f = a * .55 + b * .33 + c * .12, dens = smoothstep(.46, .74, f) * near * far, on = .35 + 1.0 * band((uint)(r.w * 5));
        // Bright where it is thin, dark in its folds, and hot at its heart.
        float lit = saturate(.50 + (b - c) * 1.9), rim_ = exp(-sq((f - .53) * 17)); float3 gas = lerp(lerp(GROUND, SECOND, saturate(a * 1.4)), MAIN, saturate(b * 1.7 - .30)) * (.30 + 1.05 * lit); gas += lerp(MAIN, SPARK, c) * rim_ * (.35 + .60 * on) + lerp(SPARK, PALE, .5) * pow(saturate((f - .60) * 4), 2) * on * 1.5; col = lerp(col, gas, dens * .88);
        float2 g = u * 4.2; float4 h = hash4(floor(g) + n); float l = length(frac(g) - .5 - (h.xy - .5) * .6) / (.30 + .34 * z); light = light * (1 - dens * .6) + step(.76, h.z) * near * far * lerp(PALE, SPARK, h.w) * (exp(-l * l * 800) * 1.5 + .15 * exp(-l * 13)) * (.5 + .9 * level((uint)(h.w * 24)));
    }
    float2 heart = .16 * float2(sin(q.t * .15), cos(q.t * .12)); float r = length(q.p - heart); light += lerp(SPARK, PALE, .5) * (exp(-r * (4.4 - 1.4 * hit.x)) * (.55 + .7 * low.x) + .35 * exp(-r * 1.6) * (.2 + hit.x)); float2 v = q.p - heart; light += PALE * (exp(-abs(v.y) * 90) * exp(-abs(v.x) * 2.2) + exp(-abs(v.x) * 90) * exp(-abs(v.y) * 3.2)) * .45 * (.3 + hit.x); return float4(any_(tame(col + light), r * .3 + (col.r - col.b) * .2), 1) * q.full;
}
// The heart of a machine that runs on sound: rings within rings, and none of them stands still.
float4 core(At q)
{
    FLAT_OUT float t = q.t * .62; float3 o = float3(0, 0, -4.2), d = normalize(float3(q.p.x, -q.p.y, 1.9)); float r = length(q.p), a0 = atan2(q.p.y, q.p.x); float3 col = lerp(lerp(MAIN, SECOND, saturate(r * .85)), GROUND, saturate(r * .75 - .25)) * (.75 + .3 * low.x); float2 g = float2(a0 / TAU * 48, log(r + .02) * 7 - q.t * .35); float4 h = hash4(floor(g) * float2(1, 1) + 60); col += lerp(MAIN, SPARK, .3) * smoothstep(.46, .34, max(abs(frac(g.x) - .5), abs(frac(g.y) - .5))) * step(.55, h.x) * (.10 + .55 * sq(level((uint)(h.y * 24)))) * saturate(r * 1.4 - .3);
    // The sun inside.
    float R = .52 + .07 * low.x + .07 * hit.x, b = dot(o, d), c = dot(o, o) - R * R, disc = b * b - c, sun = disc > 0 ? -b - sqrt(disc) : 1e4, near = sqrt(max(dot(o, o) - b * b, 0)); float3 star = 0; [branch] if (disc > 0) { float3 p = (o + d * sun) / R; float2 u = float2(atan2(p.x, -p.z), p.y * 1.6) * 2.2; float f = noise(u + q.t * .4) * .6 + noise(u * 2.7 - q.t * .7) * .4; float edge = 1 - saturate(-dot(p, d)); star = lerp(lerp(SPARK, PALE, saturate(f * 1.7 - .25 + .5 * low.x)), PALE, saturate(.7 - edge * 1.5)) * (1.0 + .5 * hit.x) + SPARK * pow(edge, 2) * .8; }
    float3 glow_ = lerp(SPARK, PALE, .35) * (.62 * exp(-max(near - R, 0) * 4.0) + .25 * exp(-max(near - R, 0) * 1.4)) * (.55 + .8 * low.x + .6 * hit.x); float rays = noise(float2(q.n.x * 5 + 9, q.n.y * 5 + q.t * .4)) * noise(float2(q.n.y * 11 - q.t * .3, q.n.x * 11)); glow_ += SPARK * rays * exp(-r * 1.1) * (.55 + 1.1 * hit.x);
    // Six rings: what is behind the sun first.
    float zs[7]; float3 cs[7]; float as[7]; [unroll] for (int i = 0; i < 6; i++)
    {
        float rr = .86 + .235 * i, w = .070 + .018 * (i % 3), s1, c1, s2, c2; sincos(t * (.55 + .13 * i) * (i & 1 ? 1 : -1) + i * 1.3, s1, c1); sincos(t * (.37 + .07 * i) + i * 2.1, s2, c2); float3 n = float3(s1 * c2, c1 * c2, s2), e1 = normalize(cross(n, float3(.31, .17, .93))), e2 = cross(n, e1); float k = -dot(o, n) / dot(d, n); float3 p = o + d * k; float l = length(p), y = (l - rr) / w, aa = px() * 2.3 / w / max(abs(dot(d, n)), .12); float a = atan2(dot(p, e2), dot(p, e1)) / TAU + t * .08 * (i & 1 ? 1 : -1), N = 24 + 12 * (i % 3), f = frac(a * N), id = floor(frac(a + 1) * N), on = level((uint)abs(id * 5 + i * 3) % 24);
        float body = smoothstep(1 + aa, 1 - aa, abs(y)) * step(0, k), hole = smoothstep(.42 + aa * .2, .42 - aa * .2, abs(y)) * smoothstep(.18, .23, f) * smoothstep(.82, .77, f), lit = saturate(.45 + .6 * abs(dot(n, normalize(-p)))) , trim = smoothstep(.72, .86, abs(y)); float3 m = lerp(lerp(SECOND, MAIN, .55 + .4 * lit), sky(reflect(d, n * sign(-dot(d, n)))), .32) * (.55 + .6 * lit) + SPARK * .30 * exp(-(rr - R) * 1.8) * (.5 + low.x + hit.x); m = lerp(m, lerp(MAIN, PALE, .65), trim * .8); m = lerp(m, (i & 1 ? SPARK : PALE) * (.30 + 1.25 * on), hole); zs[i] = k; cs[i] = m; as[i] = body;
    }
    [loop] for (int j = 0; j < 6; j++) { int far = 0; float fz = -1; [loop] for (int k = 0; k < 6; k++) if (zs[k] > fz) { fz = zs[k]; far = k; } if (fz < sun && disc > 0) { col = star; disc = -1; } col = lerp(col, cs[far], as[far]); zs[far] = -2; } if (disc > 0) col = star;
    return float4(any_(tame(col + glow_ * (r > .0 ? .75 : 1)), r * .5 + a0 / TAU * 1.0), 1) * q.full;
}
// Pyramids along a road of glass, under a sun that is far too large.
float pyr(float3 p, float2 id, out float lv) { float4 r = hash4(id + 21); lv = level((uint)(r.x * 24)); float H = .95 + .85 * r.y + .30 * lv, w = .80 + .30 * r.z; float2 u = abs(p.xz); float s = H / w; return (max(u.x, u.y) * s + p.y - H) / sqrt(1 + s * s); }
float4 pyramids(At q)
{
    FLAT_OUT float t = q.t * .85; float3 o = float3(.35 * sin(t * .21), .52 + .10 * sin(t * .3), t * 1.5), d = look_(q.p, .05 * sin(t * .17), .10 * sin(t * .13)); d.y += .07; float wet = d.y < 0 ? 1 : 0, ground_ = wet ? o.y / -d.y : 1e4; float u_ = saturate(abs(d.y) * 1.6); float3 col = lerp(lerp(PALE, MAIN, smoothstep(0, .45, u_)), SECOND, .85 * smoothstep(.35, 1, u_)); float3 v = float3(d.x, abs(d.y), d.z); float2 s_ = v.xy / v.z - float2(-o.x * .02, .34); float sun = length(s_); float cut = smoothstep(-.03, .03, frac(s_.y * 9 + q.t * .10) - .30 - saturate(.30 - s_.y) * .75); col = lerp(col, lerp(SPARK, PALE, saturate(.55 + s_.y * 1.3)), smoothstep(.40 + px(), .40 - px(), sun) * max(cut, step(.12, s_.y))); col += SPARK * exp(-max(sun - .40, 0) * 4) * (.22 + .45 * low.x + .25 * hit.x);
    float z = .3, m = 1, lv = 0; float2 id = 0; float3 p = o; bool on = false; [loop] for (int i = 0; i < 46; i++) { p = o + d * z; p.y = abs(p.y); id = float2(p.x > 0 ? 1 : -1, floor(p.z / 2.6)); float x = abs(p.x) - 1.75, far = floor(max(x + 1.3, 0) / 2.6); id.x *= 1 + far; float3 u = float3(x - far * 2.6, p.y, (frac(p.z / 2.6) - .5) * 2.6); m = pyr(u, id, lv); if (m < .0016 * z) { on = true; break; } if (p.y > 2.3 && d.y * sign(o.y + d.y * z) > 0 || z > 26) break; z += min(m * .92, .9); }
    [branch] if (on)
    {
        float x = abs(p.x) - 1.75, far = floor(max(x + 1.3, 0) / 2.6); float3 u = float3(x - far * 2.6, p.y, (frac(p.z / 2.6) - .5) * 2.6); bool front = abs(u.z) > abs(u.x); float4 r = hash4(id + 21); float H = .95 + .85 * r.y + .30 * lv, w = .80 + .30 * r.z, up = p.y / H, half_ = w * (1 - up), across = front ? u.x : u.z; float edge = half_ - abs(across), aa = .004 + .0024 * z; float3 body = front ? lerp(GROUND, SECOND, .70) : (u.x > 0) == (p.x > 0) ? SECOND * .55 : lerp(MAIN, SECOND, .30); float rows = abs(frac(up * 9 - q.t * .35) - .5); body = lerp(body, lerp(MAIN, PALE, .35), smoothstep(.16, .10, rows) * .28); body += lerp(SPARK, PALE, .25) * smoothstep(.10, .02, rows) * sq(level((uint)(up * 20))) * .95; float line_ = smoothstep(.018 + aa, .010, edge) + smoothstep(.018 + aa, .010, p.y); body = lerp(body, lerp(SPARK, PALE, .5), saturate(line_) * (.65 + .35 * hit.x)); body += SPARK * exp(-edge * 9) * .30 * (.4 + low.x); float tip = smoothstep(.80, .84, up); body = lerp(body, lerp(SPARK, PALE, .3 + .6 * lv) * (1 + .4 * hit.x), tip); col = lerp(col, body, exp(-z * z * .0042));
    }
    [branch] if (wet > .5) { float2 at_ = (o + d * ground_).xz; float2 g = abs(frac(at_ * float2(1.25, 1.25)) - .5); float line_ = smoothstep(.5 - .02 - .006 * ground_, .5, max(g.x, g.y)); float3 mirror = col; col = lerp(lerp(GROUND, SECOND, .6), mirror, .58 + .30 * pow(1 - saturate(-d.y), 5)); float wave = exp(-sq((frac(at_.y / 9 - q.t * .33) - .5) * 9)); col += lerp(MAIN, SPARK, .4) * line_ * (.40 + .5 * low.y + 1.0 * wave * (.4 + hit.x)) * exp(-ground_ * .13); }
    return float4(any_(tame(col), p.z * .05 + q.p.y * .3), 1) * q.full;
}
// ---- From one to the next ----
// Nothing here has an edge: what goes and what comes lie over each other for a good while, and most ways bend both of them
// alike, so that one seems to turn into the other. What goes sets out unbent, what comes arrives unbent.
// 0 fades, 1 melts, 2 opens from the middle, 3 slants across, 4 swirls, 5 rushes through, 6 clears like mist, 7 follows a
// ripple, 8 lets the light come first, 9 drifts, 10 follows the arms of a spiral, 11 comes in waves.
float2 moved(float2 at)
{
    // In the bar it is the upper right corner of what will be on the screen, a good deal smaller.
    [branch] if (high.z > 0) return float2(view.x - (high.w - at.x) * high.z, at.y * high.z);
    [branch] if (ROLE < .5) return at;
    float2 mid = view.xy * .5, p = (at / view.xy * 2 - 1) * float2(view.z, 1); float bent = ROLE > 1.5 ? COME - 1 : COME, side = SEED < .5 ? 1 : -1, much = view.w > .5 ? 1 : .35, unit = view.y * .5;
    if (WAY == 1) { float2 g = p * 1.15 + SEED * 40; return at + (float2(noise(g), noise(g + 17.3)) - .5) * bent * .85 * much * unit; }
    if (WAY == 4) { float a = side * 1.5 * bent * sq(saturate(1 - length(p) / (view.w > .5 ? 1.7 : 1))); return mid + turn(p, a) * unit; }
    if (WAY == 5) return mid + (at - mid) / (1 + bent * (bent > 0 ? .42 : .20) * much);
    if (WAY == 7) { float far = length(p), ring_ = exp(-sq((far / length(float2(view.z, 1)) - COME * 1.7 + .35) * 4.5)); return at - p / (far + .45) * ring_ * .20 * much * unit; }
    if (WAY == 9) return at + float2(side * .42, .10) * bent * much * unit;
    if (WAY == 10) { float far = length(p); return mid + turn(p, side * .55 * bent * exp(-far * .9)) * unit / (1 + bent * .16 * much); }
    if (WAY == 11) return at + float2(0, sin(p.x * 2.3 + SEED * 6 + COME * 4)) * bent * .16 * much * unit;
    return at;
}
// How much of what comes is there at a place already, and how close to half that is.
float2 there(float2 at)
{
    [branch] if (ROLE < .5) return float2(1, 0);
    float half_ = view.z, side = SEED < .5 ? 1 : -1, soft = .8, far; float2 p = (at / view.xy * 2 - 1) * float2(half_, 1);
    if (WAY == 1) far = noise(p * 1.15 + SEED * 40 + 5);
    else if (WAY == 2) { soft = 1.1; far = view.w > .5 ? length(p) / length(float2(half_, 1)) : abs(atan2(p.x, p.y)) / (TAU * .5); }
    else if (WAY == 3) { soft = .55; far = (side * p.x + .45 * p.y) / (half_ + .45) * .5 + .5; }
    else if (WAY == 4) far = saturate(length(p) / (half_ + .3));
    else if (WAY == 6) { soft = 1.3; far = .8 * noise(p * 1.4 + SEED * 50) + .2 * noise(p * 3.7 + 9); }
    else if (WAY == 7) { soft = 1; far = length(p) / length(float2(half_, 1)); }
    else if (WAY == 9) far = side * p.x / half_ * .5 + .5;
    else if (WAY == 10) { soft = 1.2; float r = length(p); far = .55 * r / length(float2(half_, 1)) + .45 * (.5 + .5 * sin(atan2(p.y, p.x) * 3 * side + log(r + .12) * 3.2 - COME * 2)) * smoothstep(0, .35, r); }
    else if (WAY == 11) { soft = 1.1; far = .5 + .28 * sin(p.x * 2.1 + SEED * 9 + .8 * sin(p.y * 1.7)) + .22 * sin(p.y * 3.1 - p.x * .9 + SEED * 5); }
    else return float2(COME, 0);
    float m = smoothstep(0, 1, saturate((COME * (1 + soft) - far) / soft)); return float2(m, 4 * m * (1 - m));
}struct Out { float4 c : SV_Target0; float4 much : SV_Target1; };
// How far the ribbon of the bar hangs down, seen from its corner, 0 to 1.
float ribbon(float x, out float ends)
{
    float e = saturate(1 - x * x), w = 17 * pow(abs(x), 1.45); ends = e * sqrt(e); uint i = (uint)w; float f = smoothstep(0, 1, frac(w)); float l = lerp(level(i), level(i + 1), f) * .85 + .15 * lerp(level(i + 1), level(i + 2), f);
    return ends * (2.0 + 21 * l * (.75 + .25 * feel.x));
}
At place(float2 at)
{
    At q; float2 half_ = float2(view.z, 1);
    q.p = (at / view.xy * 2 - 1) * half_; q.t = time.x; q.full = view.w; float kick = own.x * own.z;
    // How far from the rim, whose corners are round.
    const float R = .30; float2 c = abs(q.p) - half_ + R;
    q.d = max(R - length(max(c, 0)) - min(max(c.x, c.y), 0), 0);
    q.n = normalize(q.p / half_ + 1e-5); q.a = atan2(q.n.y, q.n.x) / TAU + .5;
    // With the beat all of it comes closer, and on the desktop it reaches further in.
    q.p *= 1 - .056 * kick * q.full; q.d *= 1 - .20 * kick * (1 - q.full);
    q.mask = pow(saturate(1 - q.d / lerp(.60, 1.35, q.full)), lerp(1.9, 1.15, q.full));
    return q;
}
// What is behind the lights once they have the whole screen: a deep space in their colours. Each look has its own: a sky that
// is lit from the horizon, clouds that flash from within, rays out of the middle, or slow haze. They would be thin lines in the
// dark without it.
float3 air(At q, float slow, uint n)
{
    bool rays = n == 10 || n == 12 || n == 15 || n == 18 || n == 20, sky_ = n == 1 || n == 4 || n == 5 || n == 14 || n == 16 || n == 17, storm_ = n == 13 || n == 11 || n == 21 || n == 9; float seed = n * 5.31, own = n * .137;
    float2 p = q.p, u = turn(p, n * .7) * (sky_ ? float2(.7, 1.6) : 1.1) + seed; float n1 = noise(u + float2(q.t * .07, -q.t * .045)), n2 = noise(u * 2.3 + n1 * (storm_ ? 3.4 : 2.2) - q.t * .06), fog = n1 * .6 + n2 * .4, r = length(p) / view.z;
    float3 a = pal(own + slow), b = pal(own + .34 + slow), c = pal(own + .62 + slow), col = lerp(lerp(a, b, smoothstep(-.8, .8, p.y + (fog - .5) * 1.2)), c, smoothstep(.52, .86, n2) * .75), dark = dot(col, .333); col = saturate(lerp(dark, col, 1.22));
    float much = .045 + .74 * pow(fog, 2.6);
    [flatten] if (sky_) much = .035 + .30 * fog * fog + .52 * exp(-sq((p.y - (n == 1 ? -.55 : n == 5 ? .30 : n == 17 ? .12 : .85)) * 1.55)) * (.65 + .6 * fog);
    [flatten] if (storm_) much = .040 + .85 * pow(fog, 3) * (.75 + .5 * low.x) + .55 * smoothstep(.42, .75, n2) * hit.x;
    col *= much * (.72 + .55 * low.x + .16 * hit.x) * (1.14 - .55 * r);
    [branch] if (rays) { float ray = noise(q.n * 4.6 + float2(q.t * .10, seed)) * noise(q.n * 10.3 - float2(seed, q.t * .16)); col += c * ray * ray * (.35 + 1.5 * low.x + 1.0 * hit.x) * exp(-r * 1.4) * smoothstep(.02, .30, r) * 1.1; }
    [unroll] for (int k = 0; k < 2; k++) { float2 g = p * (4.2 + 3.7 * k) + (sky_ ? float2(q.t * .012, 0) : float2(q.t * .09 * (k + 1), -q.t * .06)) + k * 7.7 + seed; float4 h = hash4(floor(g) + k * 31); float d = length(frac(g) - .5 - (h.xy - .5) * .7); col += lerp(c, 1, .45) * step(.62, h.z) * exp(-d * d * (sky_ ? 700 : lerp(150, 520, h.w))) * (.25 + .60 * sq(sin(time.y * (.5 + h.w) + h.x * 20)) + .5 * hit.x * h.y) * (sky_ ? saturate(.9 - p.y) : 1); }
    return col;
}
float4 shine(float2 at, At q, float2 s, uint n)
{
    float slow = time.y * .012;
    float3 light = s.x * pal(s.y + slow);
    [branch] if (q.full > .01) light = light * lerp(1, 1.22, q.full) + air(q, slow, n) * q.full * (1 - .7 * saturate(s.x));
    // What all have in common: a glow along the rim that breathes with the music.
    float swell = .20 + .42 * lerp(low.x, low.y, .5 + .5 * sin(q.a * TAU * 2 + q.t * .3)) + .22 * hit.x * feel.x;
    swell += .10 * time.w * sq(1 - time.z);
    light += pal(q.a + slow * 2) * swell * exp(-q.d * lerp(12, 5.5, q.full));
    // When everything sets in, one wave runs inwards.
    [branch] if (hit.y > .004) light += pal(q.a + .3) * hit.y * 1.1 * exp(-sq((q.d - (1 - hit.y) * 1.15) * 6));
    // The brightest spots turn white-hot, the fiercer the sooner.
    // All three parts of a colour grow alike, or orange would turn yellow where lights meet.
    float top = max(max(light.r, max(light.g, light.b)), 1e-4), lit = 1 - exp(-top * 1.35);
    light = (light * (lit / top) + sq(saturate(top - lerp(1.15, .85, feel.x))) * .34) * hit.z;
    float a = saturate(max(light.r, max(light.g, light.b)) * .5);
    light += (hash(at + frac(time.y) * 61) - .5) / 255 * saturate(a * 40);
    return float4(saturate(light), a);
}
// A drawing lies on the same light and passes away with it.
float4 draw(float2 at, At q, float4 art)
{
    float k = hit.z;
    // Flat colour gets the same moving light as the rest on the whole screen, and falls off towards the corners.
    [branch] if (q.full > .01) { float n = noise(q.p * 1.25 + float2(q.t * .07, -q.t * .045)), m = noise(q.p * 2.7 + n * 2.4 - q.t * .06), v = dot(q.p, q.p) / (view.z * view.z + 1); art.rgb *= lerp(1, (.86 + .34 * (n * .55 + m * .45)) * (1.06 - .30 * v * v), q.full); }
    art *= k;
    [branch] if (art.a < .996)
    {
        // The glow along the rim that the lights have, in the colours that shine.
        float3 light = lerp(MAIN, SPARK, .22 + .22 * sin(q.a * TAU * 2 + time.y * .15)) * (.18 + .40 * low.x + .22 * hit.x * feel.x) * exp(-q.d * lerp(12, 5.5, q.full));
        light += SPARK * hit.y * 1.1 * exp(-sq((q.d - (1 - hit.y) * 1.15) * 6));
        light = (1 - exp(-light * 1.35)) * k + (hash(at + frac(time.y) * 61) - .5) / 255 * saturate(max(light.r, light.g) * 40);
        art += float4(saturate(light), saturate(max(light.r, max(light.g, light.b)) * .5)) * (1 - art.a);
    }
    return art;
}
// Each is a program of its own, so that the graphics chip only ever loads what is seen.
// `far` is where on the desktop, seen from the rim, nothing is left of a look: there it need not be asked.
// What is not seen, because the other one is there, is not worked out.
Out done(float4 c, float2 m, At q)
{
    Out o; float3 hot = lerp(tone[4].rgb, tone[3].rgb, .5); float at_rim = lerp(q.mask, 1, view.w);
    float e = ROLE > 1.5 ? m.y * .10 * at_rim * hit.z : 0;
    [branch] if (high.z > 0)
    {
        // It shows through the bar and a little below it, further the louder it is.
        float unit = view.y * .5 / high.z / high.w, ends, thick = ribbon((view.z - q.p.x) * unit, ends), y = (q.p.y + 1) * unit * 320;
        float a = max(c.a, max(c.r, max(c.g, c.b))); o.c = float4(saturate(c.rgb / max(a, .002)), 1); o.much = saturate(a) * m.x * smoothstep(13, -5, y - 9 * ends - thick * 1.25) * smoothstep(0, .35, ends); return o;
    }
    // It breathes with how loud the music is, and every beat is a little brighter.
    c.rgb *= (.86 + .26 * own.w) * (1 + .30 * own.x * own.z); c += float4(hot * e, e * .7); [branch] if (max(c.r, max(c.g, c.b)) > 1) c.rgb = tame(c.rgb); 
    [branch] if (high.y > .001)
    {
        // Out of the bar in the upper right corner it washes over the screen in one soft wave.
        float far = length(float2(view.z - q.p.x, 1 + q.p.y)) / (2 * length(float2(view.z, 1))), r = smoothstep(0, 1, saturate(((1 - high.y) * 1.45 - far) / .45));
        c = c * r + (ROLE > 1.5 ? 0 : float4(hot, .7) * 5 * sq(r * (1 - r)) * at_rim * hit.z);
    }
    // Its brightest parts shine through first, the dark ones follow.
    [branch] if (ROLE > 1.5 && WAY == 8) m.x = smoothstep(0, 1, saturate(COME * 1.75 - .75 * (1 - saturate(max(c.r, max(c.g, c.b))))));
    o.c = saturate(c); o.much = m.x; return o;
}
#define BEGIN Out o; o.c = 0; o.much = 0; float2 m = there(at.xy); [branch] if (ROLE > 1.5 ? m.x < .004 : ROLE > .5 && m.x > .996) return o; At q = place(moved(at.xy));
#define LOOK(n, f, far) Out p##n(float4 at : SV_Position) { BEGIN float2 s = 0; [branch] if (q.d < (q.full > .01 ? 9 : far)) s = f(q); return done(shine(at.xy, q, s, n), m, q); }
LOOK(0, silk, .6) LOOK(1, aurora, 9) LOOK(2, motes, .6) LOOK(3, petals, .6) LOOK(4, rain, 9) LOOK(5, tide, 9) LOOK(6, smoke, .6)
LOOK(7, ribbons, 9) LOOK(8, ripples, 9) LOOK(9, pillars, 9) LOOK(10, prism, .6) LOOK(11, beams, 9) LOOK(12, embers, .8) LOOK(13, volt, 9)
LOOK(14, lanterns, 9) LOOK(15, orbit, .6) LOOK(16, skyline, 9) LOOK(17, grid, 9) LOOK(18, ring_, .4) LOOK(19, hive, .6) LOOK(20, tunnel, .6) LOOK(21, glitch, .6)
#define ART(n, f) Out p##n(float4 at : SV_Position) { BEGIN float4 a = 0; [branch] if (q.full > .01 || q.d < .62 || abs(q.p.y) > .2) a = f(q); return done(draw(at.xy, q, a), m, q); }
// Those with one colour for everything take all of them where all are allowed.
#define ANY(n, f) Out p##n(float4 at : SV_Position) { BEGIN float4 a = 0; [branch] if (q.full > .01 || q.d < .62 || abs(q.p.y) > .2) { a = f(q); a.rgb = any_(a.rgb, .26 * length(q.p) + .14 * q.p.x - .10 * q.p.y); } return done(draw(at.xy, q, a), m, q); }
ART(22, clocks) ART(23, woods) ART(24, space) ART(25, peaks) ART(26, web) ART(27, eyes) ART(28, tube) ART(29, rays) ART(30, fire) ART(31, slash_) ART(32, jaws) ART(33, ruff) ART(34, clown) ART(35, clouds) ART(36, swamp) ART(37, vinyl) ART(38, crowd) ART(39, hands) ART(40, scrawl) ART(41, billboard) ART(42, garden)
ART(43, racer) ART(44, purge) ART(45, flask) ART(46, lamps) ART(47, road) ART(48, dial) ART(49, pistons) ART(50, exhaust)
ART(51, shift_) ART(52, turbo) ART(53, circuit) ART(54, wipers) ART(55, drift) ART(56, aero)
ART(57, leaves) ART(58, joint) ART(59, shrooms) ART(60, acid) ART(61, puff) ART(62, rainbow)
ANY(63, lake) ANY(64, soap) ANY(65, orbs) ANY(66, chrome) ANY(67, neon) ANY(68, crystal) ANY(69, disco) ANY(70, fireworks) ANY(71, lasers)
ART(72, snow) ART(73, julia) ART(74, tree) ART(75, mandala) ART(76, gasket) ART(77, burst) ART(78, storm) ART(79, shards)
ART(80, scope) ART(81, moire) ART(82, pipework) ART(83, facets) ART(84, quasi) ART(85, radar) ART(86, foil) ART(87, deco) ART(88, hyper) ART(89, ridges) ART(90, cubes)
ART(91, cassette) ART(92, plasma) ART(93, warp) ART(94, planet) ART(95, helix) ART(96, cells)
ANY(97, flight) ANY(98, hall) ANY(99, mercury) ANY(100, city) ANY(101, wormhole) ANY(102, temple) ART(103, relic) ART(104, bulb) ART(105, shaft)
ART(106, gates) ART(107, lattice) ART(108, gyroid) ART(109, blocks) ART(110, knot) ART(111, nebula) ART(112, core) ART(113, pyramids)
// The bar in the upper right corner while somebody works: a ribbon that hangs from the edge, the bass in the corner and the
// treble where it ends. Everything is in units of its height, 44 of them.
Out p114(float4 at : SV_Position)
{
    Out o; o.much = 1; float x = 1 - at.x / high.w, y = at.y / high.w * 320, ends; float thick = ribbon(x, ends), below = y - thick, ink = smoothstep(.8, -.8, below) * smoothstep(0, .06, ends);
    float3 c = pal(x * .22 + time.y * .03); c = lerp(c, tone[4].rgb, .35 * saturate(1 - y / max(thick, 1)) * low.x); float glow = exp(-max(below, 0) * .20) * ends * (.22 + .40 * low.x + .15 * hit.x);
    // A breath of shadow, so that it can be told from a white window too.
    float dark = .20 * exp(-max(below, 0) * .16) * ends, a = saturate(max(ink, glow * .75 + dark)); o.c = float4(tame(c * max(ink, glow)), a); return o;
}
