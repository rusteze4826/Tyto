// All that shines while music plays: one light in twenty-two shapes, and what is drawn, from ink to rooms one flies through; `dj.rs` has the list. Every shape only says how bright it is somewhere and which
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
    float4 shift;   // by which part of a dot all of it is moved, to see what its edges should look like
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
// How much smaller the bar shows it, and where in the bar this dot is.
static float LESS = 1; static float2 BAR;
float px() { return 2 / view.y * max(high.z, 1) * LESS; }
float in_(float d) { return saturate(.5 - d / px()); }
void lay(inout float4 c, float3 col, float a) { a = saturate(a); c = float4(c.rgb * (1 - a) + col * a, c.a * (1 - a) + a); }
void glow(inout float4 c, float3 col, float a) { c.rgb += col * a; c.a = saturate(c.a + a * .55); }
// A shape with its outline.
// Darker towards its edge, as if sprayed, so that it is not a cut-out but has a body.
void put(inout float4 c, float3 col, float d, float line_) { lay(c, INK, in_(d - line_)); lay(c, lerp(col * .74, lerp(col, PALE, .10), 1 - exp(min(d, 0) * 26)), in_(d)); }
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
// Light that falls in from a point in broad, soft shafts, and the glow around it. Swells with the bass.
float shafts(At q, float2 from, float many) { float2 v = q.p - from; float l = length(v), a = atan2(v.y, v.x) * many; float s = noise(float2(a + q.t * .10, 3)) * .6 + noise(float2(a * 2.3 - q.t * .13, 9)) * .4; return (smoothstep(.38, .80, s) * exp(-l * .75) + .8 * exp(-l * 3.4)) * (.55 + .55 * low.x + .30 * hit.x); }
// Dots as in a cheap comic, larger where there is more.
float dots(float2 p, float many, float much) { float2 g = turn(p, .6) * many; return in_((length(frac(g) - .5) - .62 * saturate(much)) / many); }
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
    lay(c, GROUND, q.full * .72);
    [branch] if (q.full > .01)
    {
        // Moonlight between trunks, one row behind the other, each paler for the mist before it.
        float2 moon = float2(-.42 * view.z, -.62); float l = length(q.p - moon); float3 col = lerp(lerp(GROUND, SECOND, .55), GROUND * .55, saturate(.35 - q.p.y * .6)); col = lerp(col, lerp(SPARK, PALE, .4), .70 * exp(-l * 2.1) * (.7 + .5 * low.x)); col = lerp(col, PALE, in_(l - .20) * .92);
        [unroll] for (int m = 2; m >= 0; m--)
        {
            float f = 1.15 + .85 * m, x = q.p.x * f + q.t * .02 * (3 - m) + m * 3.3, n = floor(x); float4 h = hash4(float2(n, m + 310)); float d = (abs(x - n - .5 - (h.x - .5) * .5 + .05 * sin(q.p.y * 2.3 + h.y * 9)) - .055 - .06 * h.z - .07 * sq(saturate(q.p.y * .7 + .3)) - .02 * noise(float2(q.p.y * 9, n))) / f;
            col = lerp(col, lerp(GROUND * .30, lerp(SECOND, SPARK, .35), .10 + .17 * m), in_(d) * step(.25, h.w)); col = lerp(col, lerp(SECOND, SPARK, fog), .16 + .20 * saturate(q.p.y) * fog);
        }
        col += lerp(SPARK, PALE, .5) * shafts(q, moon, 3.4) * .40; lay(c, col, q.full);
    }
    lay(c, lerp(SPARK, SECOND, fog), exp(-b * lerp(6, 2.2, q.full)) * .55 * (.6 + .6 * fog));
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
    lay(c, GROUND, q.full * .82);
    [branch] if (q.full > .01)
    {
        // A whole galaxy, seen at a slant, with dust in its arms and a heart that swells.
        float2 v = turn(p - float2(-.12, .04), -.42) * float2(1, 1.75); float l = length(v) + .02, a = atan2(v.y, v.x), arm = .5 + .5 * cos(2 * (a + 2.5 * log(l) - q.t * .10)); float2 w = v * 2.3 + .9 * (float2(noise(v * 2.1 + t), noise(v * 2.1 + 7 - t)) - .5); float dust = noise(w * 1.6) * .6 + noise(w * 4.3) * .4, much = pow(arm, 1.6) * exp(-l * 1.05) * (.35 + 1.1 * dust);
        float3 col = lerp(GROUND * .30, lerp(GROUND, SPARK, .30), smoothstep(.35, .85, n) * .7); col = lerp(col, lerp(SECOND, MAIN, smoothstep(.25, .75, dust + .25 * sin(a + l * 3))), saturate(much * 2.2) * (.75 + .35 * low.x)); col = lerp(col, GROUND * .25, .55 * smoothstep(.55, .75, noise(w * 2.7 + 3)) * arm * exp(-l)); col += lerp(PALE, MAIN, saturate(l * 2)) * (exp(-l * 4.2) * (.9 + .5 * low.x + .5 * hit.x));
        lay(c, col, q.full);
    }
    lay(c, lerp(MAIN, SECOND, smoothstep(.35, .7, n)), (1 - q.full) * here * smoothstep(.34, .85, n) * (.62 + .35 * low.x));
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
        // Northern lights: curtains that hang in folds and run with the music.
        [branch] if (q.full > .01) { lay(s, lerp(lerp(MAIN, SECOND, .55), GROUND * .5, saturate(b * .75 - .35)), q.full); [unroll] for (int m = 0; m < 3; m++) { float fold = q.p.x * (1.1 + .3 * m) + .5 * sin(q.p.x * 1.7 + q.t * .22 + m * 2) + m * 1.9, foot = -.10 - .24 * m + .16 * sin(fold * 1.5 + q.t * .15) + .05 * sin(fold * 5 - q.t * .3), up = foot - q.p.y; float ray_ = .45 + .75 * noise(float2(fold * 7 + q.t * .2, m)) * (.6 + .9 * level((uint)(frac(fold * .13 + .2) * 24))); glow(s, m == 1 ? SPARK : lerp(SECOND, PALE, .35), q.full * smoothstep(-.05, .02, up) * exp(-max(up, 0) * (3.4 - .8 * low.x)) * ray_ * .62); } }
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
    // Behind them it glows, and each beat runs through the rows as a ring of light.
    [branch] if (q.full > .01) { float l = length(q.p), run_ = 0; [unroll] for (int m = 0; m < 4; m++) run_ += ring[m].w * exp(-sq((l - ring[m].z * 1.5) * 4.5)); lay(c, lerp(MAIN, SECOND, .5 + .5 * sin(l * 2.2 - q.t * .5)), q.full * saturate(.20 + .22 * low.x + .75 * run_) * (.35 + .65 * dots(q.p, 34, .30 + .5 * run_ + .25 * low.x))); }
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
        float2 w = turn(v, -.7); float slice = max(-w.x, abs(w.y) - w.x * .55); lay(c, r.x > .5 ? MAIN : SECOND, in_(max(oval(v, float2(.54, .80) * R), d + .004))); lay(c, INK, in_(max(abs(oval(v, float2(.54, .80) * R)) - .004, d + .004)));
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
    // Between them something wants to come through: light that folds, its colours apart, and the wave of the sound.
    [branch] if (q.full > .01) { At s = q; s.p = p * (1 + .10 * hit.x); lay(c, behind_(s, GROUND * .5, SECOND, MAIN, 0), q.full); float u = p.x / view.z * .5 + .5, wave = (level((uint)(u * 23)) * (1 - frac(u * 23)) + level(min((uint)(u * 23) + 1, 23u)) * frac(u * 23)) * .42 * sin(u * 46 + q.t * 5); [unroll] for (int m = 0; m < 3; m++) glow(c, m == 0 ? MAIN : m == 1 ? SPARK : PALE, q.full * exp(-abs(p.y - wave * (1 - .22 * m) - .015 * (m - 1)) * 42) * (.55 + .4 * hit.x)); }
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
    float hot = lerp(.36, .98, q.full) * (.60 + .40 * low.x + .25 * hit.x); [branch] if (q.full > .01) { float heat = noise(float2(p.x * 1.6 + .5 * noise(p * 3 + t), p.y * 1.2 + t * .7)); lay(c, lerp(lerp(SPARK, MAIN, .55), GROUND * .45, saturate(b * 1.05 - .55 * heat - .30 * low.x - .2 * hit.x + .1)), q.full); lay(c, INK, q.full * .55 * smoothstep(.52, .78, noise(float2(p.x * 2.2 - .6 * noise(p * 2 - t), p.y * 1.9 + t * .5) + 40)) * saturate(b * 1.6 - .5)); } float v = n * 1.55 - b / hot, w = px() * 3.2, o = .055;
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
    // Down the throat: ribs of flesh, one behind the other, and something that burns at the bottom of it.
    [branch] if (q.full > .01) { float2 v = q.p * float2(.82, 1.25) + float2(.06 * sin(q.t * .5), .04); float l = length(v) + .02, z = log(l) * 3.1 - q.t * .55 + .18 * sin(atan2(v.y, v.x) * 5 + q.t * .4), f = frac(z); float3 col = lerp(GROUND * .28, lerp(MAIN, GROUND, .30), smoothstep(0, .45, f) * smoothstep(1, .72, f)) * saturate(l * 1.5 - .02); col = lerp(col, INK, .7 * smoothstep(.10, 0, min(f, 1 - f))); col += lerp(SPARK, PALE, saturate(1 - l * 3.4)) * exp(-l * 4.6) * (.55 + .8 * low.x + .9 * hit.x); lay(c, col, q.full); }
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
    // The big top: broad stripes that meet above, dots where they darken, and a spotlight that goes with the beat.
    [branch] if (q.full > .01) { float2 v = q.p - float2(0, -.35); float l = length(v), s = frac(atan2(v.y, v.x) / TAU * 14 + q.t * .05), w = min(abs(s - .5), .5 - abs(s - .5)) * TAU / 14 * l; lay(c, s > .5 ? lerp(MAIN, GROUND, .38) : lerp(SECOND, GROUND, .55), q.full); lay(c, INK, q.full * in_(w - .006)); lay(c, GROUND * .6, q.full * .75 * dots(q.p, 30, l * .52 - .30)); glow(c, lerp(SPARK, PALE, .5), q.full * .60 * exp(-l * 1.7) * (.35 + .7 * low.x + .7 * hit.x)); }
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
    // As far as the widest of them reaches, or it would be cut off there.
    float i = floor(p.x), d = 9; [unroll] for (int k = -2; k <= 2; k++) { float2 r = float2(hash(float2(i + k, seed)), hash(float2(i + k, seed + 7))); d = min(d, length(p - float2(i + k + .5 + (r.x - .5) * .3, .10 - .42 * r.y)) - .50 - .22 * r.x); }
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
        lay(s, lerp(SECOND, GROUND, saturate(.5 - q.p.y * .5)), q.full * .92); [branch] if (q.full > .01) { lay(s, lerp(lerp(PALE, MAIN, .45), lerp(SECOND, SPARK, .35), smoothstep(.45, -.85, q.p.y + .12 * sin(q.p.x * 1.3 + q.t * .1))), q.full * .88); float2 vp = float2(q.p.x * .8 + q.t * .04, q.p.y * 2.6); float veil = noise(turn(vp, .6)) * .60 + noise(turn(vp * 2.1, 1.7) + 7) * .28 + noise(turn(vp * 4.3, 2.5) + 3) * .12; lay(s, PALE, q.full * .55 * smoothstep(.45, .78, veil)); glow(s, PALE, q.full * .42 * shafts(q, float2(.50 * view.z, -.50), 3.0)); } lay(s, PALE, step(.5, frac(a)) * smoothstep(lerp(.62, 2.3, q.full), .2, l) * .28);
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
    // A stage light from below, stripes that wave in it, and rings for what they reach for.
    [branch] if (q.full > .01) { float2 v = q.p - float2(0, -.55); float l = length(v), s = frac(fan * .5 + .10 * sin(l * 7 - q.t * 1.2) + q.t * .04), w = .5 - abs(s - .5); lay(c, s > .5 ? lerp(SECOND, GROUND, .42) : lerp(MAIN, GROUND, .45), q.full); lay(c, INK, q.full * .8 * smoothstep(.03, .01, min(w, .5 - w))); [unroll] for (int m = 0; m < 4; m++) lay(c, m & 1 ? SPARK : PALE, q.full * .75 * ring[m].w * in_(abs(l - .16 - ring[m].z * 1.3) - .030 * saturate(1 - ring[m].z * .8)) * saturate(1.2 - ring[m].z)); lay(c, GROUND * .5, q.full * .7 * dots(q.p, 32, l * .50 - .34)); glow(c, lerp(SPARK, PALE, .6), q.full * exp(-l * 3.2) * (.45 + .6 * low.x + .6 * hit.x)); }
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
    // Where the paper is torn off the evening comes through.
    [branch] if (q.full > .01) { float2 from = float2(.18, .52); float3 col = lerp(lerp(SPARK, PALE, .35), lerp(MAIN, GROUND, .25), saturate(length(q.p - from) * .95)); lay(c, col, q.full); lay(c, lerp(PALE, SPARK, .2), q.full * in_(length(q.p - from) - .26 - .03 * low.x)); glow(c, PALE, q.full * .55 * shafts(q, from, 3.6)); }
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
        // A summer sky: the sun with a wreath of rays, veils of cloud, hills far away, and pollen in the light.
        float2 sun = float2(.45 * view.z, -.50), v = q.p - sun; float l = length(v), a = atan2(v.y, v.x); float3 col = lerp(lerp(PALE, MAIN, .42), lerp(SECOND, SPARK, .42), smoothstep(.35, -.95, q.p.y)); col = lerp(col, PALE, .65 * smoothstep(.52, .82, noise(float2(q.p.x * 1.3 + q.t * .05, q.p.y * 4 + .7 * noise(q.p * 2.3)))));
        col = lerp(col, lerp(PALE, SPARK, .25), .60 * in_((l - .27 - .10 * low.x - .05 * hit.x - .07 * cos(a * 16 + q.t * .4)) * .7)); col = lerp(col, lerp(MAIN, PALE, .15), in_(l - .19 - .012 * hit.x)); col += PALE * .30 * shafts(q, sun, 3.2);
        [unroll] for (int m = 0; m < 2; m++) { float top = .10 + .17 * m - .10 * sin(q.p.x * (1.5 + m) + m * 2.6) - .03 * sin(q.p.x * 4.3 + m); col = lerp(col, lerp(lerp(SECOND, PALE, .45 - .20 * m), SPARK, .18), in_(top - q.p.y)); }
        float2 g = q.p * 5 + float2(q.t * .12, sin(q.t * .3 + q.p.x * 2) * .3); float4 h = hash4(floor(g) + 5); col += PALE * step(.62, h.z) * smoothstep(.09, .03, length(frac(g) - .5 - (h.xy - .5) * .6)) * .55 * (.5 + .5 * sin(q.t + h.w * 9)); lay(c, col, q.full);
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
        float3 back = lerp(MAIN, PALE, smoothstep(.75, -.9, p.y) * .75 + .10 * low.x); back = lerp(back, SECOND, smoothstep(.30, .72, p.y));
        // A low sun behind a city that goes by, its windows lit as high as the music, and the barrier along the road.
        float2 sun = p - float2(.30, .28); float l = length(sun); back = lerp(back, lerp(PALE, SPARK, .18), in_(l - .40 - .02 * low.x) * .85); back += PALE * .30 * exp(-l * 2.4) * (.5 + low.x);
        [unroll] for (int m = 1; m >= 0; m--) { float f = 4.2 - 1.4 * (1 - m), x = p.x * f + t * (.30 + .45 * (1 - m)) + m * 9, n = floor(x); float4 h = hash4(float2(n, m + 77)); float top = road - .10 - (.16 + .42 * h.x * h.x) * (m ? 1.25 : .85), in1 = in_((top - p.y)) * step(.07, frac(x)) ; float3 wall = lerp(lerp(MAIN, SECOND, .5), GROUND, m ? .20 : .62); float2 w = float2(frac(x) * 7, (p.y - top) * 26), wf = abs(frac(w) - .5); wall = lerp(wall, lerp(SPARK, PALE, .5), step(max(wf.x, wf.y), .30) * step(.45, hash(floor(w) + n * 7)) * step(1 - .95 * level((uint)(h.y * 24)), saturate((road - p.y) / max(road - top, .01) * -1 + 1.0)) * .85); back = lerp(back, wall, in1 * (m ? .75 : 1)); }
        back = lerp(back, frac(p.x * 1.6 + t * 1.6) < .5 ? PALE : MAIN, in_(abs(p.y - road + .035) - .020)); lay(c, back, q.full);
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
    // Behind it stand other vessels out of focus, each as bright as its part of the music, and the light plays on the wall.
    [branch] if (q.full > .01) { lay(c, lerp(lerp(MAIN, SPARK, .35), GROUND, saturate(length(q.p - float2(0, .35)) * .72)), q.full * .85); float2 w = q.p * 2.1; w += .35 * float2(sin(w.y * 1.7 + t * .5), sin(w.x * 1.9 - t * .4)); float net = 1 - abs(sin(w.x * 2.2 + sin(w.y * 2.6 + t * .4)) * .5 + sin(w.y * 2.1 - w.x + t * .3) * .5); glow(c, PALE, q.full * .22 * pow(saturate(net), 6) * (.5 + low.x)); [unroll] for (int m = 0; m < 7; m++) { float2 v = q.p - float2((m - 3) * .52, .12 + .10 * (m % 3)); float round_ = length(v - float2(0, .16)) - .19, neck = max(abs(v.x) - .055, abs(v.y + .15) - .24), d = min(round_, neck); float3 col = m % 3 == 0 ? SECOND : m % 3 == 1 ? SPARK : MAIN; lay(c, lerp(col, PALE, .30), q.full * .60 * smoothstep(.05, -.05, d) * (.35 + .75 * level((uint)(m * 3 + 1)))); glow(c, col, q.full * .35 * exp(-max(d, 0) * 9) * level((uint)(m * 3 + 1))); } }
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
    // Between them turns the shaft they all drive, in front of the glow of the block.
    [branch] if (q.full > .01)
    {
        lay(c, behind_(q, GROUND, SECOND, MAIN, 0), q.full); lay(c, lerp(MAIN, SPARK, .35), q.full * (.45 + .35 * low.x) * exp(-sq(q.p.y * 2.6))); lay(c, PALE, q.full * (.10 + .30 * hit.x) * exp(-sq(q.p.y * 4.5)));
        float g = q.p.x / .41, i = floor(g), v = (frac(g) - .5) * .41, a = q.t * 2.4 + i * 2.094, s = sin(a), z = cos(a), y = q.p.y;
        float rod_ = max(abs(v) - .066, abs(y - .085 * s) - .036), web = max(abs(abs(v) - .088) - .024, abs(y + .035 * s) - .155) - .008, main_ = max(.102 - abs(v), abs(y) - .046);
        float d = min(web, min(rod_, main_)), h = (y - (web <= d ? -.035 * s : rod_ <= d ? .085 * s : 0)) / (web <= d ? .16 : .046); float3 metal = lerp(lerp(SECOND, GROUND, .35), PALE, sq(saturate(.5 + .5 * h + .18 * z))) + MAIN * .20; metal += PALE * .8 * exp(-sq((h - .45 - .2 * z) * 7));
        lay(c, INK, q.full * in_(d - .008)); lay(c, metal, q.full * in_(d)); glow(c, SPARK, q.full * exp(-max(d, 0) * 26) * step(0, d) * (.18 + .55 * hit.x));
    }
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
        float grain = noise(p * 60 + float2(0, -t * 40)); lay(c, lerp(lerp(GROUND, SECOND, .22 + .16 * grain), MAIN, .30 * saturate(-p.y)), 1);
        // The lights of the stands lie on the asphalt, and the ring that is burnt into it already.
        [unroll] for (int m = 0; m < 4; m++) { float2 v = (p - float2((m - 1.5) * .92, -.95)) * float2(1, .42); glow(c, m & 1 ? SPARK : MAIN, .75 * exp(-dot(v, v) * 15) * (.35 + .9 * band((uint)m))); } { float2 v = p - float2(.55, .15); float l = abs(length(v + .02 * sin(atan2(v.y, v.x) * 9)) - .62); lay(c, INK, .40 * smoothstep(.09, .06, l) * (.5 + .5 * noise(p * 14))); }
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
    // The tunnel behind it: rings of light that recede, and the fan that turns at its end.
    [branch] if (q.full > .01 && floor_ - q.p.y > 0) { float2 v = q.p - float2(-.55, -.12); float l = length(v * float2(.8, 1)), a = atan2(v.y, v.x), z = log(l + .02) * 2.6 - t * .30; lay(c, lerp(lerp(MAIN, SECOND, .45), GROUND, saturate(1.15 - l * .85)), q.full); lay(c, lerp(SPARK, PALE, .4), q.full * .55 * smoothstep(.10, .03, abs(frac(z) - .5) - .02) * (.25 + .9 * level((uint)(abs(floor(z)) * 5) % 24)) * saturate(l * 1.4)); float blade = smoothstep(.30, .22, abs(frac(a / TAU * 7 - t * .55 + l * .9) - .5)); lay(c, lerp(GROUND, PALE, .20 + .55 * blade), q.full * in_(l - .30)); lay(c, INK, q.full * in_(abs(l - .305) - .012)); lay(c, SPARK, q.full * in_(l - .055 - .02 * hit.x)); }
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
// ---- Fifty more: patterns of India, games, drawn films, and what follows from a rule ----
float fl(float d, float a) { return smoothstep(a, -a, d); }
float ln_(float d, float w, float a) { return smoothstep(w + a, w - a, abs(d)); }
// Seen from the nearest of n spokes, with y outwards, and which one that is.
float2 spoke(float2 p, float n, float by, out float id) { float a = atan2(p.x, -p.y) / TAU * n + by; id = floor(a + .5); a = (a - id) / n * TAU; id = fmod(id + n * 64, n); return length(p) * float2(sin(a), cos(a)); }
// Pointed at both ends, from a to b.
float petal(float2 v, float a, float b, float w) { float u = saturate((v.y - a) / (b - a)); return max((abs(v.x) - w * pow(sin(u * 3.14159), .8)) * .85, max(a - v.y, v.y - b)); }
// What runs out from the middle with each beat.
float fronts(float r, float sharp_) { float s = 0; [unroll] for (int k = 0; k < 4; k++) s += ring[k].w * exp(-abs(r - ring[k].z * 1.4) * sharp_) * saturate(1.2 - ring[k].z * .7); return min(s, 1.6); }
// Each layer is turned, so that the squares it is made of do not lie upon each other.
float fbm(float2 p) { const float2x2 T = float2x2(1.6, 1.2, -1.2, 1.6); float v = 0; p = mul(float2x2(.8, .6, -.6, .8), p); v += noise(p) * .46; p = mul(T, p) + 7.1; v += noise(p) * .29; p = mul(T, p) + 3.7; v += noise(p) * .16; p = mul(T, p) + 1.9; return v + noise(p) * .09; }

// Powder strewn into a flower, ring upon ring, that opens with the music.
float4 rangoli(At q)
{
    float2 p = q.p; float r = length(p), w = px(), t = q.t; float grain = hash(floor(p / w * .7)); float3 col = lerp(GROUND, SECOND, .30 + .25 * noise(p * 2.4 + t * .05)); col += SPARK * fronts(r, 7) * .25;
    [loop] for (int k = 8; k >= 0; k--)
    {
        float R = k * .235, l = level((uint)(k * 2.7)), len = .235 * (1.12 + .55 * l + .22 * hit.x); [branch] if (r > R + len + .06 || r < R - .06) continue;
        float n = 8 + 4 * k, id, wide = (R + .13) * TAU / n * .47; float2 v = spoke(p, n, t * .10 * (k & 1 ? 1 : -1) * (1 + .1 * k), id); float d = petal(v, R - .05, R + len, wide), d2 = petal(v, R - .02, R + len * .72, wide * .58), d3 = petal(v, R, R + len * .42, wide * .28);
        float3 a = k % 3 == 0 ? MAIN : k % 3 == 1 ? SPARK : lerp(SECOND, PALE, .25), b = k % 3 == 0 ? SPARK : k % 3 == 1 ? lerp(MAIN, SECOND, .4) : MAIN; if (fmod(id, 2) > .5) { float3 x = a; a = lerp(b, a, .25); b = x; }
        float up = saturate((v.y - R) / len); col *= 1 - .45 * fl(d - .022, .022); col = lerp(col, PALE, fl(d - .007, w)); col = lerp(col, a * (.72 + .45 * up + .5 * l), fl(d, w)); col = lerp(col, b * (.8 + .5 * l), fl(d2, w)); col = lerp(col, PALE, fl(d3, w) * (.7 + .3 * l)); col = lerp(col, PALE, fl(length(v - float2(0, R + len + .018)) - .010 - .008 * l, w));
    }
    col = lerp(col, lerp(SPARK, PALE, hit.x), fl(r - .055 - .02 * hit.x, w)); col *= .88 + .22 * grain; col += SPARK * exp(-r * 3.2) * (.12 + .5 * hit.x); return whole(q, col, r * .42 - t * .05);
}
// Drops with a bent tip, line within line, as on shawls. Each lights up with its own part of the sound.
float4 paisley(At q)
{
    float2 p = turn(q.p, .12 * sin(q.t * .11)) * 1.75 + float2(q.t * .06, -q.t * .10); float row = floor(p.y / .86), flip = fmod(abs(row), 2) > .5 ? -1 : 1; p.x += row * .37 + .5 * flip * .2; float2 id = float2(floor(p.x / .92), row), g = float2((frac(p.x / .92) - .5) * .92, (frac(p.y / .86) - .5) * .86), v = g; float w = px() * 1.75; float4 r = hash4(id + 11); float l = level((uint)(r.x * 24)), b = .6 + .8 * l;
    float3 col = lerp(GROUND, SECOND, .35 + .30 * noise(q.p * 1.3 - q.t * .06)); { float n, id2; float2 c = float2((frac(p.x / .92 + .5) - .5) * .92, (frac(p.y / .86) - .5) * .86); float rr = length(c); float2 s = spoke(c, 6, q.t * .06, id2); col = lerp(col, lerp(MAIN, PALE, .3), fl(petal(s, .015, .085 + .03 * low.x, .022), w)); col = lerp(col, SPARK, fl(rr - .018, w)); }
    v.x *= flip; v = turn(v, .22 * sin(q.t * .35 + r.y * 6)); v /= .98 + .10 * l + .06 * hit.x; { float2 c = v - float2(-.05, .13); v = turn(c, 4.6 * dot(c, c)) + float2(0, .13); } float u = saturate((v.y + .40) / .76); float hw = .60 * pow(u, .85) * sqrt(saturate(1 - u)) + .006, d = max((abs(v.x) - hw) * .72, max(-.40 - v.y, v.y - .36)), f = saturate(1 - abs(v.x) / hw), in_f = min(f, saturate((1 - u) * 3.2));
    col *= 1 - .5 * fl(d - .03, .03); col = lerp(col, PALE, fl(d - .012, w)); float3 body = lerp(MAIN, SECOND, r.y * .8); float bands = in_f * 4 - q.t * .10; float k = floor(in_f * 4); float3 a = k < 1 ? lerp(body, GROUND, .35) : k < 2 ? SPARK * b : k < 3 ? body * b : lerp(PALE, SPARK, .3) * b; float edge = smoothstep(.10, .02, min(frac(in_f * 4), 1 - frac(in_f * 4))); a = lerp(a, PALE, edge * .75);
    float beads = length(float2(frac(v.y * 17) - .5, (in_f * 4 - .5) * 1.1)); if (k < 1) a = lerp(a, PALE, smoothstep(.34, .22, beads) * (.5 + .6 * l)); col = lerp(col, a, fl(d, w)); col += SPARK * exp(-length(g) * 5) * sq(l) * .35 + SPARK * hit.x * .10; return whole(q, col, r.z * .5 + in_f * .4 + q.t * .03);
}
// A screen cut from stone, and what shines through it.
float4 jali(At q)
{
    float2 p = q.p * 1.55 + float2(q.t * .035, 0); float w = px() * 1.55; float2 id = floor(p), v = frac(p) - .5; float a = atan2(v.y, v.x) / TAU * 8, k = abs(frac(a) - .5) / 8 * TAU, l = length(v); float2 s = l * float2(cos(k), sin(k));
    float d1 = abs(dot(s, float2(.924, .383)) - .345), d2 = abs(dot(s, float2(.38, .925)) - .150), d3 = abs(l - .115), c = 9; float2 e = .5 - abs(v); c = abs(max(e.x + e.y - .30, -min(e.x, e.y))); float stone = min(min(d1, d2), min(d3, c)) - .020, hole = fl(-stone, w);
    // The light behind goes round, and with the bass it comes closer.
    float2 at_ = float2(sin(q.t * .23) * view.z * .8, cos(q.t * .31) * .6), at2 = float2(sin(q.t * .19 + 2.6) * view.z * .9, sin(q.t * .27 + 1) * .7); float g1 = length(q.p - at_), g2 = length(q.p - at2), lit = exp(-g1 * 1.7) * (1.0 + 1.1 * low.x + .5 * hit.x), lit2 = exp(-g2 * 1.9) * (.8 + 1.1 * low.z), on = level((uint)(hash(id + 5) * 24));
    float3 far = lerp(GROUND, SECOND, .55) * (.5 + .3 * noise(q.p * 2 + q.t * .1)) + lerp(SPARK, PALE, .35) * lit * 1.25 + MAIN * lit2 * 1.35 + SPARK * on * smoothstep(.17, .0, l) * 1.3 + PALE * fronts(length(q.p), 8) * .30; float near = saturate(1 - stone / .035);
    float2 to = normalize(at_ - q.p); float bevel = saturate(-stone * 40), edge = smoothstep(0, .013, -stone) * smoothstep(.026, .008, -stone); float3 rock = lerp(lerp(GROUND, SECOND, .40), MAIN, .16 + .20 * noise(p * 9)) * (.24 + .42 * lit + .18 * lit2) + lerp(SPARK, PALE, .4) * edge * (.18 + 1.0 * lit + .7 * lit2);
    float3 col = lerp(rock, far, hole); col += lerp(SPARK, MAIN, .5) * (lit * .07 + lit2 * .04) * (1 - hole); return whole(q, col, l * .3 + length(q.p) * .12);
}
// Lamps of clay on the river, one for every sound.
float4 diyas(At q)
{
    float2 p = q.p; float h = lerp(.10, -.30, q.full), t = q.t, w = px(); float3 col; float3 light = 0;
    [branch] if (p.y < h) { col = lerp(lerp(GROUND, SECOND, .25), lerp(SECOND, MAIN, .45), pow(saturate((p.y + 1) / (h + 1)), 2.2)); [unroll] for (int i = 0; i < 2; i++) { float2 g = p * (3.1 + 2.2 * i) + float2(i * 3.1, -t * (.10 + .05 * i)); float4 r = hash4(floor(g) + i * 19); float d = length(frac(g) - .5 - (r.xy - .5) * .5); light += lerp(SPARK, MAIN, r.w) * step(.55, r.z) * (smoothstep(.12, .10, d) * .30 + exp(-d * 9) * .55) * (.5 + 1.0 * band((uint)(r.w * 5))); } col += SECOND * exp(-abs(p.y - h) * 7) * .5; }
    else { float s = p.y - h, z = .30 / (s + .05); float wv = noise(float2(p.x * z * 2.4, z * 5 - t * .8)) - .5; col = lerp(lerp(SECOND, MAIN, .30), GROUND, saturate(s * 1.0)) * (.62 + .5 * wv); col += SPARK * pow(saturate(wv + .55), 9) * (1.2 + 2 * low.x); }
    [loop] for (int k = 0; k < 5; k++)
    {
        float u = (k + .35) / 4.6, y0 = h + .07 + (1 - h) * .92 * u * u, sz = .040 + .150 * u, x = (p.x + t * .05 * (k & 1 ? 1 : -1) * (.4 + u)) / (sz * 3.3) + k * .37, id = floor(x); float4 r = hash4(float2(id, k + 3)); float on = level((uint)(r.x * 24)); float2 v = float2((frac(x) - .5 - (r.y - .5) * .35) * 3.3, (p.y - y0) / sz + .10 * sin(t * .9 + r.z * 9)); float a = w / sz, own = smoothstep(.5, .30, abs(frac(x) - .5));
        // The bowl, the wick's flame, and both again in the water.
        float bowl = max(oval(v, float2(.95, .52)), -v.y - .02), lip = oval(v + float2(0, .02), float2(.95, .17)); col = lerp(col, lerp(GROUND, SECOND, .6), fl(oval(v - float2(0, .42), float2(1.1, .22)), .2) * .6); col = lerp(col, lerp(MAIN, SECOND, .35 + .6 * saturate(v.y * 1.6)) * (.70 + .6 * on), fl(bowl, a)); col = lerp(col, lerp(SPARK, MAIN, .35) * (.9 + .5 * on), fl(lip, a));
        float tall = .85 + 1.25 * on + .35 * hit.x, f = saturate(-(v.y + .05) / tall); float2 m = float2(v.x - .10 * sin(t * 5 + r.w * 40 + v.y * 2) * f, v.y); float flame = abs(m.x) - .30 * pow(saturate(1 - f), .8) * pow(f + .03, .32); flame = max(flame, max(m.y + .03, -m.y - tall)); light += lerp(SPARK, PALE, .25) * fl(flame, .10 + a) * 1.05 + PALE * fl(flame + .10, .09) * .8 + own * SPARK * exp(-length(float2(v.x, v.y + tall * .42)) * 1.35) * (.32 + .70 * on); light += own * SPARK * exp(-abs(v.x) * 3.2) * exp(-max(v.y - .35, 0) * .9) * step(.35, v.y) * (.12 + .5 * on) * (.6 + .5 * sin(v.y * 9 - t * 3)) ;
    }
    col += light * .85; return whole(q, col, p.x * .10 + .1 * p.y);
}
// The fan of a peacock: every feather has an eye, and it sees the beat.
float4 peacock(At q)
{
    float2 c0 = float2(0, lerp(1.9, 1.32, q.full)), p = q.p - c0; float r = length(p), w = px(), t = q.t; float3 col = lerp(GROUND, SECOND, .30 + .2 * noise(q.p * 2)); 
    [loop] for (int k = 0; k < 9; k++)
    {
        float R = 2.75 - k * .255, l; [branch] if (r > R + .20 || r < R - .62) continue; float n = floor(R * 13), id; float2 v = spoke(p, n, .5 * (k & 1) + .10 * sin(t * .5 + k * .7) + .06 * sin(t * 1.3 + r * 4), id); l = level((uint)(hash(float2(id, k)) * 24)); v.y -= R + .035 * sin(t * .8 + id * .9) + .03 * hit.x; float wide = R * TAU / n * .56;
        float d = max(abs(v.x) - wide * pow(saturate((v.y + .62) / .70), .6), length(v / float2(1, 1.25)) - (v.y > -.05 ? wide * 1.05 : 9)); [branch] if (d > .03) continue; float side = v.x / wide, barb = abs(frac((v.y + abs(v.x) * .9) * 34) - .5) * 2; float3 sheen = lerp(lerp(SECOND, MAIN, saturate(.5 + .5 * sin(v.y * 9 + t * .7 + id))), SPARK, .30 * saturate(.5 + .5 * sin(side * 2.5 - t * .9 + k)));
        col *= 1 - .5 * fl(d - .012, .018); col = lerp(col, sheen * (.42 + .42 * barb + .45 * l) * (.75 + .25 * saturate(1 + v.y * 1.5)), fl(d, w)); col = lerp(col, lerp(SPARK, PALE, .3), ln_(v.x, .0022, w) * step(v.y, -.05) * .8);
        // The eye.
        float2 e = v - float2(0, -.012); float s = wide / .105 * (1 + .16 * l + .10 * hit.x), o1 = oval(e, float2(.086, .098) * s), o2 = oval(e, float2(.062, .074) * s), o3 = oval(e - float2(0, .012) * s, float2(.040, .046) * s), o4 = max(oval(e - float2(0, .016) * s, float2(.022, .024) * s), -oval(e - float2(0, .046) * s, float2(.014, .020) * s)); col = lerp(col, lerp(SPARK, MAIN, .25) * (.85 + .6 * l), fl(o1, w)); col = lerp(col, MAIN * (.85 + .5 * l), fl(o2, w)); col = lerp(col, lerp(PALE, SPARK, .35) * (.85 + .5 * l), fl(o3, w)); col = lerp(col, lerp(GROUND, SECOND, .4), fl(o4, w)); col += SPARK * exp(-length(e) * 16) * sq(l) * .8;
    }
    col += lerp(SPARK, PALE, .4) * fronts(r * .8 - .3, 9) * .22; return whole(q, col, r * .30 - t * .05);
}
// Lotus flowers seen from above; they open and close as the song breathes.
float4 lotus(At q)
{
    float2 p = q.p; float t = q.t, w = px(); float n1 = noise(p * 3 + float2(t * .3, t * .2)), n2 = noise(p * 3.1 - float2(t * .25, -t * .3) + 5); float3 col = lerp(lerp(GROUND, SECOND, .75), MAIN, .30 * noise(p * .9 - t * .05)) * (.70 + .35 * low.x); col += lerp(MAIN, PALE, .5) * pow(saturate(1 - abs(n1 - n2) * 3.4), 7) * (.22 + .35 * band(2)); col += PALE * fronts(length(p), 14) * .22;
    [unroll] for (int j = 0; j < 2; j++)
    {
        float S = j ? .92 : 1.45; float2 g = p * S + float2(t * (.05 - .09 * j), t * .035) + j * 3.7, id = floor(g), c = frac(g) - .5; float4 r = hash4(id + j * 31); c -= (r.xy - .5) * .16; float a = w * S, l = level((uint)(r.z * 24)), open_ = saturate(.35 + .30 * sin(t * .4 + r.w * 9) + .50 * l + .25 * hit.x), R = .27 + .11 * open_, rr = length(c), id2;
        // Its leaf on the water, and the flower on it.
        float2 lf = turn(c - (r.zw - .5) * .22, r.x * 9 + t * .05); float la = atan2(lf.y, lf.x), pad = max(length(lf) - .30, -(abs(lf.y) - .10 * saturate(lf.x * 4)) * step(0, lf.x)); col *= 1 - .35 * fl(pad - .03, .04); col = lerp(col, lerp(SECOND, MAIN, .20 + .15 * abs(sin(la * 9))) * (.62 + .5 * length(lf) * 2), fl(pad, a) * .92); [branch] if (r.w < .22 || rr > .46) continue;
        [loop] for (int k = 0; k < 4; k++) { float n = 11 - 2 * k, len = R * (1 - .21 * k), lift = open_ * (1 - .16 * k); float2 v = spoke(c, n, .5 * (k & 1) + t * .03 + k * .21, id2); float d = petal(v, .0, len, len * (.30 + .05 * k)), u = saturate(v.y / len); col *= 1 - .30 * fl(d - .016, .018); float3 b = lerp(lerp(MAIN, SPARK, .35 + .12 * k), PALE, saturate(u * u * .9 + .14 * k)); b *= .74 + .30 * u + .40 * l * lift; b = lerp(b, MAIN, .35 * smoothstep(.10, .0, abs(v.x) / len) * (1 - u)); b = lerp(b, PALE, ln_(d + .004, .0016, a) * .7); col = lerp(col, b, fl(d, a)); }
        col = lerp(col, SPARK * (1 + .5 * l), fl(rr - .045 * (1 + .3 * l), a)); col = lerp(col, lerp(MAIN, GROUND, .4), fl(length(frac(c * 62) - .5) - .24, .2) * fl(rr - .034, a)); col += SPARK * exp(-rr * 7) * (sq(l) * .45 + .20 * hit.x);
    }
    return whole(q, col, length(p) * .22 + .15 * n1);
}
// Wheels within wheels, each with a pattern of its own, and each turns its own way.
float4 chakra(At q)
{
    float2 p = q.p; float r = length(p), t = q.t, w = px(), g = r * 7.2 + .10 * sin(r * 3 - t), i = floor(g), f = frac(g) - .5; float4 h = hash4(float2(i, 7)); float l = level((uint)(i * 1.7)), way = fmod(i, 2) > .5 ? 1 : -1, n = 8 * (1 + floor(i * .75)) + 4 * floor(h.x * 2), id; float2 v = spoke(p, n, way * t * (.10 + .22 * h.y) , id); float u = v.x / max(r, .01) * n / TAU, a = w * 7.2, au = w * n / (TAU * max(r, .05)); uint kind = i < 1 ? 9 : (uint)fmod(i + floor(h.z * 2), 6);
    float on = .55 + .75 * l + .35 * hit.x; float3 base = lerp(lerp(GROUND, SECOND, .55 + .3 * h.w), MAIN, fmod(i, 3) < 1 ? .55 : .12) * (.62 + .45 * l), ink = fmod(i, 3) < 1 ? PALE : fmod(i, 3) < 2 ? SPARK : lerp(MAIN, PALE, .30); float m = 0;
    [branch] if (kind == 0) m = fl(abs(u) * 1.9 - (.5 - f) * .98, a + au); else if (kind == 1) m = fl(length(float2(u * TAU * r / n * 7.2, f)) - .30 - .10 * l, a) - .8 * fl(length(float2(u * TAU * r / n * 7.2, f)) - .13, a); else if (kind == 2) m = fl(abs(f - (abs(u) * 4 - 1) * .32) - .11, a + au); else if (kind == 3) { float2 z = float2(u, (f + .5) * .98); m = fl((abs(z.x) - .44 * pow(sin(saturate(z.y) * 3.14159), .7)), a + au) - .85 * fl((abs(z.x) - .20 * pow(sin(saturate(z.y) * 3.14159), .7)), a + au); } else if (kind == 4) m = fl(abs(u) - .15 - .06 * f, au) + fl(abs(abs(f) - .36) - .05, a); else m = fl(abs(length(float2(u * TAU * r / n * 7.2, f + .34)) - .52) - .09, a) + fl(length(float2(u * TAU * r / n * 7.2, f + .12)) - .13, a);
    float3 col = lerp(base, ink * on, saturate(m)); col = lerp(col, lerp(SPARK, PALE, .55) * (.75 + .5 * l), ln_(abs(f) - .485, .022, a)); float beam = pow(saturate(.5 + .5 * cos(atan2(p.y, p.x) * 3 - t * .6 * way)), 10); col += SPARK * beam * .16 * on; col += lerp(SPARK, PALE, .3) * fronts(r, 8) * .55; col += PALE * exp(-r * 8) * (.5 + 1.2 * hit.x); col *= 1.05 - .10 * r; return whole(q, col, i * .085 - t * .04);
}
// Cloth that was tied before it was dyed: thousands of small rings, and the figures they make.
float4 bandhani(At q)
{
    float2 p = q.p + .035 * float2(sin(q.p.y * 4 + q.t * .7), cos(q.p.x * 4 - q.t * .6)) * (1 + low.x); float2 big = p * 1.15 + float2(q.t * .03, q.t * .02), B = floor(big), b = frac(big) - .5; float t = q.t, rr = length(b), aa = atan2(b.y, b.x); float4 h = hash4(B + 3); float N = h.x < .5 ? 8 : 6, star_ = rr - .30 - .07 * cos(aa * N + t * .3 * (h.y < .5 ? 1 : -1)); float l = level((uint)(h.z * 24));
    float f = min(abs(star_), min(abs(rr - .16 - .04 * cos(aa * 5 - t * .3)), rr * .9)), edge = min(.5 - abs(b.x), .5 - abs(b.y)); f = min(f, abs(edge - .025)); float2 g = p * 21; g.x += .5 * fmod(abs(floor(g.y)), 2); float2 id = floor(g), v = frac(g) - .5; v += (hash4(id).xy - .5) * .18; float s = hash(id + 9), a = px() * 21; float in_fig = smoothstep(.055, .018, f), run = level((uint)(frac(length(q.p) * .55 - t * .11) * 24)), size = .13 + .20 * in_fig * (.75 + .35 * l) + .13 * run * (.35 + .65 * in_fig) + .05 * hit.x;
    float3 dye = lerp(lerp(MAIN, SECOND, smoothstep(-.05, .10, star_)), lerp(GROUND, SECOND, .55), smoothstep(.05, .01, edge)); dye = lerp(dye, SPARK, .55 * smoothstep(.0, -.05, rr - .17)); float fold = noise(p * float2(2.2, 5) + t * .1); dye *= .60 + .50 * fold + .25 * l; float d = length(v), ring__ = fl(d - size, a) - fl(d - size * .42, a); float3 col = dye * (1 - .28 * fl(d - size - .14, .16)); col = lerp(col, lerp(PALE, SPARK, .25 * s) * (.72 + .55 * run + .25 * hit.x), saturate(ring__) * (.55 + .45 * in_fig)); col += SPARK * fronts(length(q.p), 6) * .20; return whole(q, col, star_ * .6 + length(q.p) * .15);
}
// As lorries are painted there: every row another pattern, all of them bright, none of them still.
float4 lorry(At q)
{
    float2 p = q.p; float t = q.t, w = px(), y = p.y * 2.35 + .5 + t * .06, i = floor(y), f = frac(y) - .5, way = fmod(abs(i), 2) > .5 ? 1 : -1; float4 h = hash4(float2(i, 3)); float x = p.x * 2.35 + way * t * (.20 + .18 * h.y); uint kind = (uint)fmod(abs(i) + 40, 5); float a = w * 2.35, l = level((uint)(h.x * 24)), id = floor(x), u = frac(x) - .5, jump = 1 + .10 * hit.x + .08 * l; float2 v = float2(u, f); float4 r = hash4(float2(id, i)); float on = level((uint)(r.x * 24)); float3 ground_ = fmod(abs(i), 3) < 1 ? MAIN : fmod(abs(i), 3) < 2 ? lerp(SECOND, MAIN, .15) : lerp(SPARK, MAIN, .15), col = ground_ * (.75 + .30 * l), rim_ = PALE;
    [branch] if (kind == 0)
    {
        float k; float2 s = spoke(v, 8, t * .06 * way, k); float d = petal(s, .06, .40 * jump, .115), d2 = petal(s, .06, .27 * jump, .06); col = lerp(col, INK, fl(d - .024, a)); col = lerp(col, fmod(k, 2) > .5 ? PALE : SPARK, fl(d, a)); col = lerp(col, MAIN * 1.1, fl(d2, a)); col = lerp(col, INK, fl(length(v) - .115, a)); col = lerp(col, SPARK * (1 + .5 * on), fl(length(v) - .090, a)); float2 c = float2(frac(x + .5) - .5, abs(f) - .5); col = lerp(col, INK, fl(length(c) - .20, a)); col = lerp(col, lerp(SECOND, PALE, .2), fl(length(c) - .175, a)); col = lerp(col, PALE, fl(length(c) - .07 - .03 * on, a));
    }
    else if (kind == 1) { float z = (f + abs(frac(x * 2) - .5) * .9) * 3.4 - t * .3, k = floor(z); col = fmod(abs(k), 4) < 1 ? MAIN : fmod(abs(k), 4) < 2 ? PALE : fmod(abs(k), 4) < 3 ? SPARK : SECOND; col *= .8 + .35 * level((uint)(frac(k * .37) * 24)); col = lerp(col, INK, smoothstep(.09, .04, min(frac(z), 1 - frac(z)))); }
    else if (kind == 2) { float d = (abs(u) + abs(f)) * 1.0, k = floor(d * 7 - t * .25 * way); col = fmod(k + 40, 3) < 1 ? SPARK : fmod(k + 40, 3) < 2 ? lerp(MAIN, SECOND, .2) : PALE; col *= .78 + .55 * on * smoothstep(.5, .1, d); float e = frac(d * 7 - t * .25 * way); col = lerp(col, INK, smoothstep(.12, .05, min(e, 1 - e))); float e2 = abs(d - .5); col = lerp(col, INK, fl(e2 - .018, a)); }
    else if (kind == 3) { [loop] for (int k = 2; k >= 0; k--) { float X = frac(x * 2 + .5 * (k & 1)) - .5, R = (.62 - .02 * k) * jump, d = length(float2(X, (f + .80 - .27 * k) * 1.35)) - R; float3 c = k == 0 ? PALE : k == 1 ? SPARK : MAIN; col = lerp(col, INK, fl(d - .03, a * 1.5)); col = lerp(col, c * (.85 + .3 * on), fl(d, a * 1.5)); col = lerp(col, lerp(SECOND, c, .3), fl(d + .16, a * 1.5)); col = lerp(col, c, fl(d + .26, a * 1.5)); } }
    else { float2 s = float2(abs(u), f); float leaf_d = max(oval(turn(s - float2(.24, 0), .5 * way), float2(.24, .13 * jump)), -9); col = lerp(col, INK, fl(leaf_d - .022, a)); col = lerp(col, lerp(SECOND, PALE, .30), fl(leaf_d, a)); col = lerp(col, INK, ln_(dot(s - float2(.24, 0), float2(.48, -.88 * way)), .008, a) * fl(leaf_d, a)); float R = length(v); col = lerp(col, INK, fl(R - .175 * jump, a)); col = lerp(col, PALE, fl(R - .150 * jump, a)); col = lerp(col, SPARK, fl(R - .105 * jump, a)); col = lerp(col, MAIN, fl(R - .05, a)); float2 dts = float2(frac(x * 8) - .5, (abs(f) - .43) * 8); col = lerp(col, PALE, fl(length(dts) - .26, a * 8)); }
    float bar_ = abs(abs(f) - .5); col = lerp(col, INK, fl(bar_ - .035, a)); col = lerp(col, lerp(SPARK, PALE, saturate(.5 + .5 * sin(x * 9 + t * 4 * way))), fl(bar_ - .014, a)); float shine = pow(saturate(.5 + .5 * sin(p.x * 1.1 + p.y * .8 - t * .9)), 22); col += PALE * shine * .28 + SPARK * hit.x * .10; return whole(q, col, i * .13 + x * .04);
}
// Henna: the vine winds up and unwinds, and its leaves are the sound.
float4 henna(At q)
{
    float2 p = q.p * 1.28 + float2(.05 * q.t, .03 * q.t); float t = q.t, w = px() * 1.28; float3 skin = lerp(lerp(SECOND, MAIN, .35 + .35 * noise(q.p * 1.1 + t * .04)), GROUND, .58 + .22 * saturate(length(q.p) * .6)) * (.66 + .30 * low.x), col = skin; float3 ink = lerp(PALE, SPARK, .25); float lit = 0, line_ = 0;
    [unroll] for (int j = 0; j < 2; j++)
    {
        float2 g = p + j * .5, id = floor(g), v = frac(g) - .5; float4 h = hash4(id + j * 17); float way = h.x < .5 ? 1 : -1, r = length(v) + 1e-4, l = level((uint)(h.y * 24)); v.x *= way; float a = atan2(v.y, v.x) / TAU + t * .035 + h.z, s = log(r / .46) / log(.50) - a, k = frac(s) - .5, wd = r * .69, on = smoothstep(.47, .40, r) * smoothstep(.02, .05, r); float d = abs(k) * wd; line_ = max(line_, ln_(d, .0065 + .004 * l, w) * on); lit += exp(-d * 60) * on * l;
        // Leaves on its outer side.
        float along = (floor(s + .5) + a) * 11, u = frac(along) - .5; float2 f = float2(u * r * .57 - k * wd * .5, k * wd - .030 * (r / .3)) / max(r / .30, .25); float lf = oval(turn(f, .7), float2(.036 * (1 + .5 * l), .015)); line_ = max(line_, fl(lf * r / .3, w) * on * step(r, .42) * step(.06, r)); float dots = length(float2(frac(atan2(v.y, v.x) / TAU * 28) - .5, (r - .475) * 9)) - .22 - .10 * l; line_ = max(line_, fl(dots, w * 9) * step(.44, r)); float e, k2; float2 fl_ = spoke(v, 6, t * .05, e); line_ = max(line_, fl(petal(fl_, .008, .052 + .012 * hit.x, .013), w));
    }
    col += lerp(MAIN, SPARK, .4) * saturate(lit) * .30; col = lerp(col, ink * (.80 + .35 * hit.x), line_); col += SPARK * lit * .55 + SPARK * fronts(length(q.p), 7) * .28; float run = exp(-sq((frac(length(q.p) * .5 - time.y * .16) - .5) * 9)); col += lerp(SPARK, PALE, .5) * line_ * run * .7; return whole(q, col, length(q.p) * .2 + line_ * .2 - t * .03);
}
float tri_(float2 v, float R) { v.y += R * .25; return max(abs(v.x) * .8660254 + v.y * .5, -v.y) - R * .5; }
// Triangles through triangles, falling inwards without end.
float4 yantra(At q)
{
    float2 p = q.p; float r = length(p) + 1e-4, t = q.t * .22, w = px(), at_ = frac(t); float3 col = lerp(lerp(MAIN, SECOND, .55), GROUND, saturate(.25 + .35 * r)) * (.55 + .35 * low.x), light = 0; float n0 = floor(t);
    [loop] for (int i = 0; i < 14; i++)
    {
        float z = i - at_, R = 3.6 * exp2(-z * .40), n = n0 + i, seen = smoothstep(14, 9, i + 1 - at_) * smoothstep(-1, 1.5, z), up = fmod(n, 2) > .5 ? 1 : -1, l = level((uint)fmod(n * 5, 24)); float2 v = float2(p.x, p.y * up); v = turn(v, .035 * sin(q.t * .3 + n)); float d = tri_(v, R), wd = .0045 + .007 * l * R + .003 * hit.x; float3 tint_ = fmod(n, 3) < 1 ? SPARK : fmod(n, 3) < 2 ? PALE : lerp(MAIN, PALE, .30); col = lerp(col, lerp(col, lerp(MAIN, SPARK, fmod(n, 3) * .4), .15 + .22 * l), fl(d, w) * seen); light += tint_ * seen * (ln_(d, wd, w) * (.65 + .8 * l) + exp(-abs(d) * 16 / (.5 + R)) * (.12 + .30 * l + .22 * hit.x));
        // Every fourth stands in a ring of petals.
        [branch] if (fmod(n, 4) < 1) { float id; float2 s = spoke(p, 16, q.t * .04 * up, id); float pd = petal(s, R * .60, R * .82, R * .085); light += lerp(SPARK, MAIN, .4) * seen * (ln_(pd, .004 + .004 * l, w) * .9 + fl(pd, w) * (.14 + .45 * level((uint)(id * 1.5)))); light += PALE * seen * ln_(r - R * .59, .004, w) * .7; }
    }
    light += lerp(SPARK, PALE, .6) * exp(-r * 6) * (.8 + 1.6 * hit.x) + SPARK * fronts(r, 8) * .45; return whole(q, col + light, log(r) * .30 + t * .2);
}
// A line that is never lifted goes round all the dots.
float4 kolam(At q)
{
    float2 p = turn(q.p, .7853982) * 2.9; float t = q.t, w = px() * 2.9; float2 m = abs(q.p); float2 id = floor(p), v = frac(p) - .5; float2 c = id + .5, sym = turn(c, -.7853982); float2 key = floor(abs(sym) * 2 + .5); float age = floor(time.y * .11), pass_ = frac(time.y * .11), h0 = hash(key + age * 7), h1 = hash(key + (age + 1) * 7), sweep = smoothstep(0, .08, pass_ * 1.3 - length(sym) * .055 - .55); float h = sweep > .5 ? h1 : h0, l = level((uint)(hash(key + 2) * 24)); float gap = abs(sweep - .5) * 2;
    // Around the dots on the corners, or straight across between them.
    float2 e = abs(v); float d; [flatten] if (h < .62) { float2 u = v.x * v.y > 0 ? 0 : 0; float s = h < .31 ? 1 : -1; float2 z = float2(v.x * s, v.y); d = min(abs(length(z - .5) - .5), abs(length(z + .5) - .5)); } else d = min(e.x, e.y);
    float2 near = abs(frac(p) - .5); float dot_ = length(frac(p + .5) - .5); float r = length(q.p); float3 col = lerp(lerp(GROUND, SECOND, .62), MAIN, .22 + .18 * noise(q.p * 1.5 + t * .05)) * (.72 + .30 * low.x + .10 * noise(p * 17)); float run = level((uint)(frac(r * .5 - t * .08) * 24)), wd = .038 + .030 * run + .012 * hit.x; col += lerp(MAIN, SPARK, .6) * exp(-d * 9) * (.10 + .55 * run) * gap; col = lerp(col, lerp(PALE, SPARK, .55 * run) * (.88 + .3 * run), ln_(d, wd, w) * gap); col = lerp(col, SPARK * (.85 + .5 * l), fl(dot_ - .070 - .05 * l - .02 * hit.x, w)); col += SPARK * exp(-dot_ * 9) * sq(l) * .5 + PALE * fronts(r, 9) * .25; return whole(q, col, r * .25 - t * .04);
}
// ---- Out of the arcade ----
// A creature of eight by eight, the same on both sides; `n` says which, and it has two poses.
float being(float2 u, float n, float pose) { float2 c = floor(u * 8); if (any(c < 0) || any(c > 7)) return 0; float x = min(c.x, 7 - c.x), y = c.y; if (y > 5.5) return hash(float2(x + pose * 3 + 1, n + y * 5)) > .52 ? 1 : 0; if (y > 1.5 && y < 3.5 && x > 1.5 && x < 2.5) return 0; float mid = x * .16 + (3.5 - abs(y - 3.5)) * .11; return hash(float2(x + 7, y * 3 + n * 11)) < .24 + mid ? 1 : 0; }
// Rank upon rank marches to the beat, and some of them do not come back.
float4 invaders(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float3 col = lerp(GROUND, SECOND, .22 + .25 * saturate(p.y * .5 + .5)) * .85; [unroll] for (int i = 0; i < 3; i++) { float2 g = p * (7 + 5 * i) + float2(0, -t * (.8 - .2 * i)); float4 r = hash4(floor(g) + i * 9); float2 v = abs(frac(g) - .5 - (r.xy - .5) * .6); col += lerp(PALE, SPARK, r.w) * step(.86, r.z) * step(max(v.x, v.y), .055) * (.4 + .8 * band(3)); }
    float pace_ = floor(hit.w) + smoothstep(0, 1, hit.x) * 0, march = .14 * sin(t * .55), S = 3.05; float2 g = float2((p.x + march) * S, p.y * S + .5 + t * .16); float2 id = floor(g), v = frac(g); float4 r = hash4(id + 3); float l = level((uint)(r.x * 24)), jump = .10 * hit.x * step(.5, r.y); v.y += jump; float2 u = (v - .5) / (.70 + .10 * l) + .5; float kind = fmod(abs(id.y), 4) + 3, on = being(u, kind * 7 + 1, fmod(pace_ + id.x + 64, 2)); float2 cell = abs(frac(u * 8) - .5); float dot_ = smoothstep(.50, .42, max(cell.x, cell.y));
    float3 body = fmod(abs(id.y), 4) < 1 ? SPARK : fmod(abs(id.y), 4) < 2 ? lerp(MAIN, PALE, .35) : fmod(abs(id.y), 4) < 3 ? MAIN : PALE; 
    // Whoever is hit flies apart into its dots.
    float gone = frac(t * .07 + r.z * 5), out_ = smoothstep(.84, .86, gone), age = saturate((gone - .85) / .15); [branch] if (out_ > .5) { float2 c = (v - .5) * 8, k = floor(c / (1 + 2.2 * age)); float2 z = c / (1 + 2.2 * age) - k - .5; on = being((k + 4.5) / 8, kind * 7 + 1, 0) * step(max(abs(z.x), abs(z.y)) * (1 + 2.2 * age), .5) * (1 - age); col += SPARK * exp(-length(v - .5) * (4 + 5 * age)) * (1 - age) * 1.3; body = lerp(PALE, SPARK, age); dot_ = 1; }
    col += body * exp(-length(v - .5) * 4.5) * (.10 + .38 * l + .20 * hit.x) * (1 - out_); col = lerp(col, body * (.72 + .60 * l + .25 * hit.x), on * dot_);
    // Shots, theirs down and ours up.
    float X = p.x * 6.5, c = floor(X); [unroll] for (int k = 0; k < 2; k++) { float4 h = hash4(float2(c, k * 3 + 5)); float run = frac(p.y * .45 * (k ? 1 : -1) + t * (.55 + .4 * h.y) * (k ? 1.4 : .8) + h.z); float s = step(.62, h.x) * smoothstep(.90, .905, run) * smoothstep(1, .995, run) * smoothstep(.10, .06, abs(frac(X) - .5)); col = lerp(col, k ? PALE : SPARK, s); col += (k ? PALE : SPARK) * step(.62, h.x) * exp(-abs(frac(X) - .5) * 9) * exp(-abs(run - .95) * 22) * .55; }
    col *= .88 + .12 * sin(q.p.y / w * 1.2) ; col += SPARK * fronts(length(p), 9) * .22; return whole(q, col, id.y * .11 + id.x * .03);
}
// Four squares at a time fall into place. What is piled up below is what is heard.
float4 falling(At q)
{
    float t = q.t, C = 9.0; float2 g = float2(q.p.x, -q.p.y) * C; float2 id = floor(g), v = frac(g) - .5; float w = px() * C, x01 = saturate((id.x + .5) / (view.z * C) * .5 + .5), l = lerp(level((uint)(x01 * 23)), level((uint)(x01 * 23) + 1), frac(x01 * 23)), top = -C + 1.0 + floor(l * 9.5 + 1.5 * hash(float2(id.x, 3)) + 1.2 * hit.x); float3 col = lerp(GROUND, SECOND, .20 + .22 * saturate(.5 - q.p.y * .5)); col = lerp(col, lerp(SECOND, MAIN, .4), smoothstep(.46, .5, max(abs(v.x), abs(v.y))) * .28);
    float kind = -1, lit = .6; [branch] if (id.y < top) { float4 r = hash4(floor(float2(id.x + 2 * floor(hash(float2(id.y, 5)) * 2), id.y) * float2(.5, 1)) + 7); kind = floor(r.x * 4); lit = .55 + .35 * l + .60 * smoothstep(3, 0, top - id.y - 1) * (.4 + hit.x); }
    // One piece on its way in every lane, a step at a time.
    float lane = floor(id.x / 5), n = 0; float4 h = 0; [unroll] for (int k = 0; k < 2; k++) { float span = 30, go_ = t * (1.5 + 1.1 * hash(float2(lane, 9))) + hash(float2(lane, 2)) * 60 + k * 15, round__ = floor(go_ / span); h = hash4(float2(lane * 3 + k, round__)); float s = frac(go_ / span) * span, fall = floor(s) + smoothstep(.55, 1, frac(s)), y0 = C + 3 - fall; float2 u = float2(id.x - lane * 5 - 1 - floor(h.y * 2), floor(g.y - y0 + .001)); if (h.z > .5) u = float2(1 - u.y + 0, u.x); int shape = (int)(h.x * 7); bool in4 = all(u >= 0) && u.x < 4 && u.y < 2; int bits = shape == 0 ? 15 : shape == 1 ? 51 : shape == 2 ? 39 : shape == 3 ? 23 : shape == 4 ? 71 : shape == 5 ? 54 : 99; [flatten] if (in4 && ((bits >> (int)(u.y * 4 + u.x)) & 1) && y0 > -C) { kind = floor(h.w * 4); lit = 1.0 + .35 * hit.x; v.y = frac(g.y - y0) - .5; } float X = q.p.x * C - lane * 5 - 2.5; col += (h.w < .5 ? MAIN : SPARK) * exp(-abs(X) * .9) * smoothstep(y0 - 1, y0 + 9, g.y) * smoothstep(y0 + 12, y0 + 2, g.y) * step(y0, g.y) * .20; }
    [branch] if (kind > -.5) { float3 b = kind < 1 ? MAIN : kind < 2 ? SPARK : kind < 3 ? lerp(MAIN, PALE, .55) : lerp(SECOND, MAIN, .45); float2 e = abs(v); float d = max(e.x, e.y), bev = smoothstep(.33, .35, d); float3 f = b * (.80 + .20 * (-v.y + v.x)); float light_ = e.y > e.x ? (v.y > 0 ? 1.45 : .52) : (v.x < 0 ? 1.20 : .72); f = lerp(f, b * light_ + (light_ > 1 ? PALE * .18 : 0), bev); f = lerp(f, lerp(b, PALE, .75), smoothstep(.10, .06, length(v - float2(-.15, .16))) * .8); col = lerp(col, f * lit, smoothstep(.485 + w * .5, .485 - w * .5, d)); }
    float flash = exp(-abs(id.y + C - 1.5) * .8) * hit.y; col += PALE * flash * 1.1 + SPARK * fronts(length(q.p), 9) * .18; return whole(q, col, max(kind, 0) * .17 + q.p.y * .12);
}
// A maze of light. Something runs through it and eats the dots.
float4 maze(At q)
{
    float t = q.t; float2 g = q.p * 4.6 + float2(t * .22, t * .13), id = floor(g), v = frac(g); float w = px() * 4.6; float wall = 9; wall = min(wall, hash(id) < .5 ? v.y : v.x); wall = min(wall, hash(id + float2(0, 1)) < .5 ? 1 - v.y : 9); wall = min(wall, hash(id + float2(1, 0)) >= .5 ? 1 - v.x : 9); float2 c = min(v, 1 - v); wall = min(wall, length(c));
    float r = length(q.p), l = noise(g * .35 + t * .2) * (.5 + low.x), run = level((uint)(frac(r * .55 - t * .09) * 24)); float3 tint_ = lerp(MAIN, SPARK, saturate(.5 + .5 * sin(id.x * .5 + id.y * .3 + t * .3))); float3 col = lerp(GROUND, SECOND, .20 + .20 * l) * .8; float e = abs(wall - .085); col += tint_ * (exp(-e * 15) * smoothstep(0, .16, min(c.x, c.y) + step(wall, min(c.x, c.y) + .001)) * (.16 + .65 * run + .18 * hit.x)); col = lerp(col, lerp(tint_, PALE, .35 + .3 * run) * (.75 + .6 * run), ln_(e, .020 + .010 * run, w)); col *= 1 - .55 * fl(wall - .05, w);
    // The dots, those that are left, and the runners.
    float dot_ = length(v - .5), eaten = frac(dot(id, float2(.13, .21)) - t * .16), big = step(.93, hash(id + 5)); col = lerp(col, lerp(PALE, SPARK, big), fl(dot_ - (.055 + .09 * big * (1 + .5 * hit.x)), w) * step(.22, eaten)); col += SPARK * exp(-dot_ * 8) * big * (.3 + .6 * hit.x) * step(.22, eaten);
    [unroll] for (int k = 0; k < 5; k++) { float go_ = t * (.75 + .11 * k) + k * 13.7, n = floor(go_), f = smoothstep(.0, 1, frac(go_)); float2 a = 0; float4 h = hash4(float2(k, 3)); a = float2((h.x - .5) * 14, (h.y - .5) * 7) + floor(float2(t * .22, t * .13)); float2 s = float2(fmod(n, 2) < 1 ? 1 : 0, fmod(n, 2) < 1 ? 0 : 1); float2 at_ = floor(a) + .5 + float2(floor((n + 1) / 2) + (s.x > .5 ? f : 0), 0) * (h.z < .5 ? 1 : -1) + float2(0, (fmod(floor(n / 2), 6) < 3 ? 1 : -1) * (s.y > .5 ? sin(f * 3.14159) : 0)); at_.x = fmod(at_.x - g.x + 9 + 1800, 18) - 9; at_.y = fmod(at_.y - g.y + 6 + 1200, 12) - 6; float d = length(at_); float3 c2 = k % 2 ? SPARK : PALE; col += c2 * exp(-d * 3.4) * (.55 + .5 * hit.x); col = lerp(col, c2, fl(d - .20 - .03 * hit.x, w)); float2 ey = abs(at_ - float2(0, .02)) - float2(.075, 0); col = lerp(col, GROUND, fl(length(ey) - .035, w)); }
    return whole(q, col, r * .2 + l * .2);
}
// A world of large dots with hills, clouds and coins; it runs along with the song.
float4 platform(At q)
{
    float t = q.t * .55, P = 92; float2 p = (floor(q.p * P) + .5) / P; float y = -p.y; float3 col = lerp(lerp(PALE, MAIN, .35), lerp(MAIN, SECOND, .55), saturate((floor((y + .2) * 9) / 9) * 1.1)); float2 s = p - float2(.9, -.52); float sun = length(s); col = lerp(col, lerp(SPARK, PALE, .5), step(sun, .20 + .03 * low.x)); col += SPARK * .14 * step(sun, .30 + .06 * hit.x) + SPARK * .08 * step(sun, .42 + .10 * hit.x);
    [unroll] for (int i = 0; i < 2; i++) { float X = p.x * (1.6 - .4 * i) + t * (.10 + .10 * i) + i * 5, c = floor(X), f = frac(X) - .5; float4 r = hash4(float2(c, i + 4)); float cy = .40 + .32 * r.y; float2 v = float2(f, (y - cy) * 1.6); float d = min(min(length(v) - .17, length(v - float2(.15, -.03)) - .12), length(v + float2(.15, .03)) - .12); d = max(d, -.09 - v.y); col = lerp(col, lerp(PALE, MAIN, v.y < -.02 ? .28 : .04), step(d, 0) * step(.3, r.x)); }
    [unroll] for (int k = 0; k < 3; k++) { float X = p.x + t * (.16 + .20 * k) + k * 7, step_ = floor(X * (14 - 3 * k)) / (14 - 3 * k), n = noise(float2(step_ * (1.1 + .5 * k), k * 9)), l = level((uint)(hash(float2(floor(step_ * 3), k)) * 24)), h = -.42 - .22 * k + .62 * n + .16 * l; float3 b = lerp(lerp(MAIN, SECOND, .35 + .30 * k), GROUND, .10 + .14 * k); b = lerp(b, lerp(SPARK, b, .45), step(h - .035, y)); b *= 1 - .12 * step(.5, frac(X * 7 + floor(y * 14) * .5)); col = lerp(col, b, step(y, h)); }
    // The ground, and what floats above it.
    float X = p.x + t * 1.05, T = 7.5; float2 g = float2(X, y + 1) * T, id = floor(g), v = frac(g) - .5; float gap = step(.12, hash(float2(floor(id.x / 3), 8))); float3 brick = lerp(MAIN, GROUND, .25); if (id.y < 2 && gap > .5) { float top = id.y > .5 ? step(.12, v.y) : 0; float2 b = frac(float2(g.x + .5 * fmod(floor(g.y * 2), 2), g.y * 2)); col = lerp(brick * (step(.08, b.x) * step(.12, b.y) * .35 + .65), lerp(SPARK, MAIN, .2), top); }
    float4 r = hash4(float2(floor(id.x / 4), 2)); float row = 5 + floor(r.x * 5), hop = level((uint)(hash(float2(id.x, 6)) * 24)); float2 b = float2(g.x, g.y - row - .55 * hop - .25 * hit.x); if (r.y > .35 && b.y > 0 && b.y < 1) { float2 u = frac(b) - .5; float e = max(abs(u.x), abs(u.y)); float3 f = fmod(abs(id.x), 2) < 1 ? SPARK : lerp(MAIN, PALE, .3); f *= (u.y > .3 || u.x < -.3) && e > .3 ? 1.3 : e > .34 ? .55 : 1; f = lerp(f, PALE, step(max(abs(u.x) * 1.6, abs(u.y)), .15)); col = lerp(col, f, step(e, .48)); }
    float2 cn = float2(g.x, g.y - row - 1.7 - .8 * hop - .5 * hit.x); if (r.y > .35 && cn.y > -.1 && cn.y < 1.1) { float2 u = frac(float2(cn.x, 0)) - .5; u.y = cn.y - .5; float turn_ = abs(cos(q.t * 2.4 + id.x)); float d = length(float2(u.x / max(turn_, .15), u.y)); col = lerp(col, d < .20 ? PALE : SPARK, step(d, .34)); }
    // Who runs there.
    float2 m = float2(q.p.x + .62, y + .73 + 0 - .26 * abs(sin(q.t * 1.6))) * 4.6; float on = being(float2(m.x + .5, .5 - m.y), 29, fmod(floor(q.t * 4), 2)); col = lerp(col, lerp(INK, SPARK, .0), step(max(abs(m.x), abs(m.y)), .56) * being(float2(m.x * .86 + .5, .5 - m.y * .86), 29, fmod(floor(q.t * 4), 2)) * .8); col = lerp(col, PALE, on); return whole(q, col, q.p.y * .25 + .1);
}
// More shots than anybody could dodge, in spirals that turn against each other.
float4 barrage(At q)
{
    float t = q.t; float3 col = lerp(lerp(SECOND, MAIN, .25), GROUND, saturate(.30 + .35 * length(q.p))) * (.50 + .30 * low.x); { float s = streaks(q.p, .15, t * .25, 40); col += lerp(MAIN, PALE, .3) * s * .20; } float3 light = 0;
    [loop] for (int k = 0; k < 4; k++)
    {
        float2 c = k == 0 ? 0 : float2(cos(t * .23 + k * 2.1) * view.z * .62, sin(t * .31 + k * 2.1) * .55); float2 v = q.p - c; float r = length(v) + .001, way = k & 1 ? -1 : 1, n = k == 0 ? 18 : 11, a = atan2(v.y, v.x) / TAU, l = band((uint)k); float gapr = .150 + .025 * k, run = r / gapr - t * (1.25 + .25 * k), i = floor(run), tw = a * n + way * (i * .27 + t * .16) , id = floor(tw), arc = TAU * r / n; float2 u = float2((frac(tw) - .5) * arc, (frac(run) - .5) * gapr); float on = step(.18, hash(float2(fmod(i + 400, 9), k + 3))) * smoothstep(.02, .16, r) * smoothstep(k == 0 ? 2.4 : 1.25, .4, r); float R = min(.030 + .012 * l + .010 * hit.x, arc * .42), d = k % 2 ? length(u) - R : oval(u, float2(R * .62, R * 1.6)); float3 tint_ = k == 0 ? SPARK : k == 1 ? lerp(MAIN, PALE, .30) : k == 2 ? MAIN : lerp(SPARK, MAIN, .4); float w = px();
        light += tint_ * on * exp(-max(d, 0) * 34) * (.30 + .55 * l + .30 * hit.x); col = lerp(col, tint_ * 1.15, fl(d, w) * on); col = lerp(col, PALE, fl(d + R * .42, w * 1.5) * on); float core = length(v) - .055 - .02 * hit.x; light += tint_ * exp(-max(core, 0) * 13) * (.45 + .7 * hit.x); col = lerp(col, PALE, fl(core, w)); col = lerp(col, tint_, ln_(core - .035, .007, w));
    }
    // A beam sweeps through when the bass is heavy.
    float2 b = turn(q.p, t * .33); float beam = abs(b.y), wd = .028 + .06 * sq(low.x); light += lerp(SPARK, MAIN, .3) * exp(-beam * 9 / (.4 + low.x)) * sq(low.x) * .8; col = lerp(col, PALE, fl(beam - wd * sq(low.x), .012) * smoothstep(.35, .6, low.x) * .9); col += light + PALE * fronts(length(q.p), 12) * .35; return whole(q, col, length(q.p) * .3 - t * .05);
}
// Fire as the first games had it: few colours, large dots, and no end to it.
float4 pixelfire(At q)
{
    float P = 60, t = q.t * 1.25; float2 p = (floor(q.p * P) + .5) / P; float x01 = saturate(p.x / view.z * .5 + .5), f01 = x01 * 23, l = lerp(level((uint)f01), level((uint)f01 + 1), smoothstep(0, 1, frac(f01))); float up = lerp(max(1 - p.y, 0) * .5, .0, 0), side = view.z - abs(p.x); [flatten] if (q.full < .5) up = min(up, side * .42 + .05); float2 u = float2(p.x * 3.1, p.y * 2.2 + t * 1.7); u.x += .55 * (noise(float2(p.x * 2, p.y * 3 + t * 2.2)) - .5) * 2; float n = noise(u) * .55 + noise(u * 2.3 + float2(0, t * 1.3)) * .30 + noise(u * 5.1 + float2(0, t * 2.4)) * .15; float tall = .34 + .62 * l + .22 * low.x + .16 * hit.x, h = saturate(.99 - up / tall * .82 + (n - .5) * 1.75 * saturate(.25 + up * 2)); 
    float lv = h * 6.4, k = floor(lv), dith = hash(floor(q.p * P)) ; k += step(1 - .30 * frac(lv), dith) * step(k, 5); float3 back = lerp(GROUND * .55, SECOND * .45, saturate(p.y * .5 + .5)); float3 col = k < 1 ? back : k < 2 ? lerp(GROUND, SECOND, .75) : k < 3 ? lerp(SECOND, MAIN, .45) : k < 4 ? MAIN : k < 5 ? lerp(MAIN, SPARK, .75) : k < 6 ? lerp(SPARK, PALE, .35) : PALE;
    float2 g = floor(q.p * P * .5) / P * 2; float2 e = float2(g.x * 6 + .8 * sin(g.y * 3 + t), g.y * 5 + t * 5.5); float4 r = hash4(floor(e * 2)); float sp = step(.955, r.x) * step(k, 1.5) * saturate(1.7 - up * 1.4); col = lerp(col, lerp(SPARK, PALE, r.y), sp * (.6 + .8 * high.x)); col += SPARK * .10 * exp(-up * 1.6) * (low.x + hit.x); float2 c = abs(frac(q.p * P) - .5); col *= 1 - .16 * smoothstep(.36, .5, max(c.x, c.y)); return whole(q, col, h * .45 + p.x * .08);
}
// Lanes of light with notes on them, and every note arrives with its beat.
float4 highway(At q)
{
    float t = q.t, h = lerp(-.30, -.42, q.full), w = px(); float2 p = q.p; float3 col = lerp(lerp(GROUND, SECOND, .35), lerp(SECOND, MAIN, .5), saturate(1 - abs(p.y - h) * 1.5)); { float s = streaks(p - float2(0, h), .10, t * .30, 46); col += lerp(SPARK, PALE, .3) * s * .32; } float x01 = abs(p.x) / view.z; float bars_ = level((uint)(x01 * 23)); col = lerp(col, lerp(MAIN, SPARK, x01) * .8, step(abs(frac(p.x * 13) - .5), .36) * step(h - p.y, .04 + .52 * bars_) * step(p.y, h) * .75);
    [branch] if (p.y > h)
    {
        float s = p.y - h + .004, z = .42 / s, x = p.x * z * .92 + .10 * sin(z * .35 + t * .4) * (z - .3), go_ = z * 1.55 + t * 2.6; float lane = floor(x * 2.5 + 2.5), u = frac(x * 2.5 + 2.5) - .5, on = step(0, lane) * step(lane, 4), seen = exp(-z * .13), a = w * z * 2.6; float l = band((uint)clamp(lane, 0, 4)); float3 tint_ = lane < 1 ? MAIN : lane < 2 ? SPARK : lane < 3 ? PALE : lane < 4 ? lerp(MAIN, SPARK, .5) : lerp(SECOND, PALE, .45);
        float3 road = lerp(GROUND, SECOND, .35) * .75 + tint_ * (.06 + .38 * sq(l)) * smoothstep(.55, 0, abs(u)); road += PALE * .30 * smoothstep(.035 + a * .4, .01, abs(frac(go_) - .5)) * step(.5, frac(go_ * .25)); road = lerp(road, lerp(MAIN, PALE, .4), smoothstep(.485 - a, .5, abs(u)) * .7);
        float row = floor(go_), f = frac(go_) - .5; float4 r = hash4(float2(lane, fmod(row, 61))); float note_ = step(.60, r.x) , aay = w * z * z * 3.6; float2 e = float2(abs(u) - .33, abs(f) - .16); float d = max(e.x, e.y); road += tint_ * note_ * exp(-max(d, 0) * 7) * .55; road = lerp(road, tint_ * 1.15, note_ * smoothstep(a + aay * .3, -a, d)); road = lerp(road, PALE, note_ * smoothstep(a + aay * .3, -a, max(abs(u) - .20, abs(f) - .07)));
        float hold_ = step(.80, r.y) * step(note_, .5); road = lerp(road, tint_ * (.75 + .5 * l), hold_ * smoothstep(.12 + a, .12 - a, abs(u)) * .85);
        // Where they are caught.
        float line_ = abs(p.y - .74), hitz = exp(-line_ * 14); road += tint_ * hitz * (.18 + 1.35 * sq(l)) * smoothstep(.5, .1, abs(u)); road = lerp(road, PALE, smoothstep(.012, .006, line_)); col = lerp(col, road, on * smoothstep(0, .05, s) * (.35 + .65 * seen)); float rail = abs(abs(x) - 1.03); col += lerp(SPARK, PALE, .4) * (smoothstep(.03 + a * .4, .012, rail) + exp(-rail * 9) * .4) * (.6 + .9 * hit.x) * seen; [unroll] for (int k = 0; k < 5; k++) { float zz = .42 / (.74 - h + .004), cx = ((k + .5 - 2.5) / 2.5 - .10 * sin(zz * .35 + t * .4) * (zz - .3)) / zz / .92; float2 v = float2(p.x - cx, (p.y - .74)); float lk = band((uint)k); col += (k == 0 ? MAIN : k == 1 ? SPARK : k == 2 ? PALE : MAIN) * exp(-abs(v.x) * 15) * smoothstep(.02, -.6, v.y) * smoothstep(-.75, -.05, v.y) * sq(lk) * .95; }
    }
    col += SPARK * exp(-abs(p.y - h) * 16) * (.45 + .6 * low.x); return whole(q, col, p.x * .22 + t * .02);
}
// A table full of bumpers; each has its own sound and lights up when it is struck.
float4 pinball(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float3 col = lerp(lerp(SECOND, MAIN, .30), GROUND, saturate(.35 + .30 * length(p))) * .78; float2 st = p * 1.3; float arcs = abs(frac(length(st - float2(0, 1.9)) * 3.2 - t * .10) - .5); col += lerp(MAIN, SPARK, .4) * smoothstep(.10, .06, arcs) * .16 * (1 + low.x); { float2 g = p * 9; float2 v = frac(g) - .5; float l = level((uint)(frac(dot(floor(g), float2(.07, .11)) - t * .12) * 24)); col += lerp(SPARK, PALE, .4) * smoothstep(.13, .07, length(v)) * (.10 + .75 * sq(l)); }
    float2 S = float2(.86, .74); float2 g = p / S; g.x += .5 * fmod(abs(floor(g.y + .5)), 2); float2 id = floor(g + .5), v = (g - id) * S; float4 r = hash4(id + 7); float l = level((uint)(r.x * 24)), k = saturate(l * 1.1 + .35 * hit.x * step(.5, r.y)), R = (.150 + .055 * r.z) * (1 + .13 * k), d = length(v), a = atan2(v.y, v.x) / TAU; float3 tint_ = r.w < .34 ? MAIN : r.w < .67 ? SPARK : lerp(MAIN, PALE, .45);
    col *= 1 - .5 * fl(length(v - float2(.02, .04)) - R - .02, .06); col += tint_ * exp(-max(d - R, 0) * 9) * smoothstep(0, .13, min(S.x * .5 - abs(v.x), S.y * .5 - abs(v.y))) * (.12 + 1.0 * sq(k)); float tick = step(.5, frac(a * 12 + t * .22 * (r.y < .5 ? 1 : -1))); col = lerp(col, lerp(GROUND, tint_, .35 + .65 * tick) * (.75 + .7 * k), fl(d - R, w)); col = lerp(col, PALE, ln_(d - R, .007, w)); col = lerp(col, lerp(tint_, PALE, .25 + .6 * k) * (.70 + .6 * k), fl(d - R * .72, w)); col = lerp(col, lerp(GROUND, SECOND, .5), ln_(d - R * .72, .007, w)); col = lerp(col, lerp(PALE, tint_, .25), fl(star(turn(v, t * .4 * (r.y < .5 ? 1 : -1)), R * .52), w)); col += PALE * exp(-length(v - float2(-.35, -.45) * R) * 26) * .5;
    // Balls, each with its trail.
    [unroll] for (int j = 0; j < 3; j++) { [unroll] for (int n = 0; n < 6; n++) { float T = t * (.62 + .13 * j) - n * .035 + j * 7.3; float2 at_ = float2((abs(frac(T * .53 + j * .3) - .5) * 4 - 1) * view.z * .94, (abs(frac(T * .71 + j * .7) - .5) * 4 - 1) * .92); float dd = length(p - at_); if (n == 0) { col += lerp(SPARK, PALE, .4) * exp(-dd * 11) * .55; col = lerp(col, lerp(MAIN, PALE, saturate(.75 - (p.y - at_.y) * 9)), fl(dd - .052, w)); col = lerp(col, PALE, fl(length(p - at_ + .017) - .013, w)); } else col += SPARK * exp(-dd * 17) * .26 * (1 - n / 6.0); } }
    col += SPARK * fronts(length(p), 9) * .30; return whole(q, col, r.w * .5 + length(p) * .1);
}
// ---- As in drawn films ----
// Lines of speed, black and white, and what they all run towards.
float4 speed(At q)
{
    float2 p = q.p - float2(.16 * sin(q.t * .21), .10 * sin(q.t * .29)); float r = length(p) + .001, a = atan2(p.y, p.x) / TAU + .5, w = px(), tick = floor(time.y * 11) % 59; float3 col = lerp(lerp(PALE, SPARK, .30), MAIN, smoothstep(.05, .85, r)); col = lerp(col, SECOND, smoothstep(.75, 2.0, r) * .9); float2 g = turn(q.p, .6) * 30; float dots = length(frac(g) - .5); col = lerp(col, lerp(col, SECOND, .55), fl(dots - .46 * smoothstep(.35, 1.5, r) , px() * 30));
    [unroll] for (int k = 0; k < 3; k++) { float N = 34 + 27 * k, x = a * N, i = floor(x), f = abs(frac(x) - .5) * 2; float4 h = hash4(float2(i, k * 7 + tick)), h2 = hash4(float2(i, k * 7 + 80)); float l = level((uint)(h2.x * 24)), from = .30 + .75 * h.y - .30 * l - .20 * hit.x, wide = saturate((r - from) * (.75 + .5 * h2.w)) * (.35 + .65 * h2.z), arc = r * TAU / N * .5; float d = (f - wide) * arc; float on = step(.30 + .1 * k, h2.y); float3 c = k == 0 ? INK : k == 1 ? PALE : INK; col = lerp(col, c, fl(d, w) * on); }
    float s = 0; { float b = atan2(p.y, p.x) / TAU * 11 + q.t * .12, f = abs(frac(b) - .5) * 2, R = (.20 + .10 * low.x + .13 * hit.x) * (1 + .85 * sq(f)); s = r - R; col = lerp(col, INK, fl(s - .030, w)); col = lerp(col, SPARK, fl(s, w)); col = lerp(col, PALE, fl(s + .055, w)); } col += PALE * fronts(r, 10) * .35; col = lerp(col, PALE, .45 * sq(hit.y)); return whole(q, col, r * .35 - q.t * .05);
}
// Cherry blossom in front of a great moon, and a wind that takes the petals with it.
float blossom(float2 v, float R, out float in_) { float id; float2 s = spoke(v, 5, 0, id); float d = max(length(s - float2(0, R * .58)) - R * .44, -(length(s - float2(0, R * 1.10)) - R * .16)); in_ = length(v); return d; }
float4 sakura(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float3 col = lerp(lerp(GROUND, SECOND, .55), lerp(SECOND, MAIN, .60), saturate(p.y * .5 + .5)); float2 m = p - float2(.55, -.12); float R = .58 + .02 * low.x, l = length(m); col += lerp(MAIN, PALE, .5) * exp(-max(l - R, 0) * 2.1) * (.34 + .35 * low.x); col = lerp(col, lerp(PALE, MAIN, .10 + .16 * noise(m * 4 + 2) + .10 * smoothstep(.3, 0, noise(m * 9))), fl(l - R, w)); float cl = fbm(float2(p.x * .9 - t * .05, p.y * 3.2)); col = lerp(col, lerp(MAIN, PALE, .35), smoothstep(.52, .70, cl) * .45);
    // Three branches reach in, and flowers sit on them.
    [unroll] for (int k = 0; k < 3; k++) { float side = k == 1 ? -1 : 1; float2 v = float2((view.z - p.x * side) , p.y + (k == 2 ? -.55 : .95 - .30 * k)); v.y += .018 * sin(t * .8 + v.x * 3 + k); float bend_ = .22 * sin(v.x * 2.2 + k * 1.7) + .06 * sin(v.x * 7 + k), long_ = 1.9 - .35 * k, d = abs(v.y - .10 - bend_) - .034 * saturate(1 - v.x / long_) - .003; d = max(d, v.x - long_); col = lerp(col, lerp(INK, GROUND, .5), fl(d, w)); [loop] for (int n = 0; n < 9; n++) { float4 h = hash4(float2(n, k + 51)); float x = (n + .4) / 9 * long_, y = .10 + .22 * sin(x * 2.2 + k * 1.7) + .06 * sin(x * 7 + k); float2 c = v - float2(x, y) - (h.xy - .5) * float2(.10, .17); float on = level((uint)(h.z * 24)), S = (.055 + .040 * h.w) * (1 + .28 * on + .12 * hit.x), rr; [branch] if (dot(c, c) > S * S * 1.6) continue; float f = blossom(turn(c, h.x * 6 + .2 * sin(t + n)), S, rr); col = lerp(col, lerp(MAIN, INK, .35), fl(f - .006, w)); col = lerp(col, lerp(lerp(MAIN, SPARK, .3), PALE, .45 + .5 * saturate(rr / S)), fl(f, w)); col = lerp(col, SPARK, fl(rr - S * .16, w)); } }
    [unroll] for (int j = 0; j < 4; j++) { float S = 5.2 - 1.25 * j; float2 g = p * S + float2(-t * (.62 + .22 * j), -t * (.34 + .12 * j)) + .35 * sin(p.yx * 2 + t * .7 + j) + j * 5.3; float4 h = hash4(floor(g) + j * 29); float2 v = turn(frac(g) - .5 - (h.xy - .5) * .45, h.z * TAU + t * (.7 + h.w)); v.x /= .30 + .70 * abs(sin(t * (.8 + h.x) + h.y * 9)); float sz = .15 + .07 * h.w, d = max(length(v * float2(1.35, 1)) - sz, -(length(v - float2(0, sz * 1.15)) - sz * .32)); float on = step(.36, h.z), a = w * S; col = lerp(col, lerp(lerp(MAIN, PALE, .35 + .5 * h.w), SPARK, .15) * (.86 + .4 * band((uint)j)), fl(d, a + .02 * j) * on * (j == 3 ? .85 : 1)); }
    return whole(q, col, l * .3 + p.y * .1);
}
// Power that breaks out of somebody, drawn in flat flames, and sparks that jump across it.
float4 aura(At q)
{
    float t = q.t * 1.15, w = px(); float2 p = q.p; float up = p.y * .5 + .5, x = q.full > .5 ? abs(p.x + .05 * sin(t * .7)) : q.d * 1.5, side = p.x > 0 ? 7 : 0; float2 u = float2(x * 2.6 + side, p.y * 1.7 + t * 1.9); u.x -= t * .25; float n = noise(u) * .55 + noise(u * 2.1 + float2(3, t * 1.1)) * .30 + noise(u * 4.4 + float2(1, t * 1.9)) * .15; float tongue = pow(abs(frac(x * 3.3 + noise(float2(p.y * 1.6 + t * 1.5, side)) * 1.2) - .5) * 2, 1.4); float power = .62 + .55 * low.x + .32 * hit.x + .15 * own.y, d = x / (power * (1.05 + .35 * up)) + (n - .5) * 1.5 + tongue * .20 - .22; if (q.full < .5) d = x / (.50 + .40 * power) + (n - .5) * 1.2 - .1;
    float3 back = lerp(GROUND * .7, SECOND * .8, saturate(.55 - .30 * length(p) + .25 * low.x)); float s = streaks(p - float2(0, .3), 0, t * .28, 44); back += MAIN * s * .22; float e = fwidth(d) + 1e-4; float3 col = back; col = lerp(col, INK, fl(d - 1.06, e) * .8); col = lerp(col, lerp(SECOND, MAIN, .45), fl(d - 1.0, e)); col = lerp(col, MAIN * 1.05, fl(d - .74, e)); col = lerp(col, lerp(MAIN, SPARK, .85), fl(d - .50, e)); col = lerp(col, lerp(SPARK, PALE, .65), fl(d - .27, e)); col = lerp(col, PALE, fl(d - .08, e)); col += MAIN * exp(-max(d - 1, 0) * 3.5) * (.30 + .4 * low.x) * step(1, d);
    // Stones that rise, and lightning.
    [unroll] for (int k = 0; k < 2; k++) { float2 g = float2(p.x * (2.6 + k), p.y * (2.2 + k) + t * (.55 + .3 * k)) + k * 4; float4 h = hash4(floor(g) + 60 + k * 9); float2 v = turn(frac(g) - .5 - (h.xy - .5) * .5, t * (h.z - .5) * 2); float rk = max(max(abs(v.x) * .9 + abs(v.y) * .5, abs(v.y)), abs(v.x + v.y * .4)) - .05 - .07 * h.w; float on = step(.66, h.z), a = w * 3; col = lerp(col, INK, fl(rk - .015, a) * on); col = lerp(col, lerp(GROUND, SPARK, v.x + v.y < 0 ? .65 : .25), fl(rk, a) * on); }
    float beat_ = floor(time.y * 9) % 97; [unroll] for (int j = 0; j < 3; j++) { float4 h = hash4(float2(j, floor(beat_ / 2) + 3)); float2 v = turn(p - float2((h.x - .5) * 2.2, (h.y - .5) * 1.2), h.z * 3); float jagd = v.y - .16 * (noise(float2(v.x * 5, beat_ + j)) - .5) * 2 - .06 * (noise(float2(v.x * 17, beat_)) - .5) * 2; float on = step(.55 - .4 * hit.x, h.w) * smoothstep(.75, .2, abs(v.x)) * (.25 + .9 * hit.x + .3 * high.x); col += SPARK * exp(-abs(jagd) * 26) * on * .8; col = lerp(col, PALE, saturate(ln_(jagd, .008, w * 1.4) * on * 1.4)); }
    return whole(q, col, saturate(1 - d) * .45 + p.y * .1);
}
// Signs nobody can read, in rings that turn against each other: something is being called.
float glyph(float2 u, float n) { float2 e = abs(u); if (max(e.x, e.y) > .5) return 9; float4 h = hash4(float2(n, 3)), k = hash4(float2(n, 8)); float d = 9; if (h.x > .35) d = min(d, seg(u, float2(-.28, -.38), float2(-.28, .38))); if (h.y > .40) d = min(d, seg(u, float2(.28, -.38), float2(.28, .38))); if (h.z > .45) d = min(d, seg(u, float2(-.28, -.38), float2(.28, k.x > .5 ? -.38 : .10))); if (h.w > .5) d = min(d, seg(u, float2(-.28, .38), float2(.28, k.y > .5 ? .38 : -.10))); if (k.z > .5) d = min(d, seg(u, float2(-.28, 0), float2(.28, 0))); if (k.w > .55) d = min(d, abs(length(u) - .20)); return min(d, seg(u, float2(0, -.40), float2(0, k.x > .6 ? .40 : -.12))); }
float4 sigil(At q)
{
    float t = q.t; float2 p = q.p; p = turn(p, .10 * sin(t * .2)); p.y *= 1 + .10 * sin(t * .23); float r = length(p) + 1e-4, a = atan2(p.x, -p.y) / TAU, w = px(); float3 back = lerp(lerp(SECOND, MAIN, .25), GROUND, saturate(.25 + .40 * r)) * (.52 + .35 * low.x); float fog = fbm(p * 1.6 + float2(t * .10, -t * .16)); back += MAIN * sq(fog) * .45; float3 light = 0; float line_ = 0, soft_ = 0; float3 col = back;
    [unroll] for (int k = 0; k < 4; k++)
    {
        float R = .34 + .42 * k, way = k & 1 ? -1 : 1, N = 10 + 10 * k, l = level((uint)(3 + 5 * k)), wide = .060 + .010 * k; line_ += ln_(r - R - wide, .0045, w) + ln_(r - R + wide, .0045, w) + ln_(r - R - wide - .018, .0018, w); soft_ += (exp(-abs(r - R) * 9) * .30 + exp(-abs(abs(r - R) - wide) * 40) * .4) * (.5 + l + .4 * hit.x); float x = a * N + way * t * (.22 + .05 * k), i = floor(x); float2 u = float2((frac(x) - .5) * TAU * R / N, (R - r)) / (wide * 1.45); float n = fmod(i + N * 50, N) + k * 31, on = level((uint)(hash(float2(n, 2)) * 24)); float g = glyph(u, n) * wide * 1.45; float s = ln_(g, .0055, w); light += lerp(SPARK, PALE, .5) * s * (.45 + 1.0 * on); soft_ += exp(-g * 38) * .35 * on;
    }
    // Two triangles, a square and a star between the rings.
    [unroll] for (int j = 0; j < 4; j++) { float2 v = turn(p, t * .11 * (j & 1 ? 1 : -1) + j * .5236 * (j < 2 ? 2 : 1)); float R = j < 2 ? .68 : 1.13; float d = j < 2 ? tri_(float2(v.x, v.y), R * 1.0) : max(abs(v.x), abs(v.y)) - R * .7071; line_ += ln_(d, .0042, w) * .9; soft_ += exp(-abs(d) * 34) * .30; }
    { float id; float2 s = spoke(p, 8, t * .05, id); float on = level((uint)(id * 3)); float d = petal(s, .06, .24 + .05 * on, .035); line_ += ln_(d, .004, w); light += SPARK * fl(d, w) * (.25 + .8 * on); float2 o = s - float2(0, 1.40); d = length(o) - .10; line_ += ln_(d, .005, w); light += SPARK * exp(-length(o) * 16) * (.3 + 1.0 * on); }
    float charge = exp(-sq((r - frac(time.y * .14 + .1 * hit.x) * 2.1) * 5)); light += lerp(SPARK, MAIN, .35) * soft_ * (.42 + .55 * charge) + lerp(PALE, SPARK, .25) * saturate(line_) * (.62 + .8 * charge + .3 * hit.x); light += lerp(SPARK, PALE, .5) * exp(-r * 5) * (.35 + 1.2 * hit.x) + SPARK * fronts(r, 9) * .5; float2 g = float2(p.x * 7, p.y * 5 + t * .9); float4 h = hash4(floor(g)); light += lerp(SPARK, PALE, h.w) * step(.80, h.z) * exp(-length(frac(g) - .5 - (h.xy - .5) * .5) * 15) * (.6 + .6 * high.x); return whole(q, col + light * .92, r * .32 - t * .05);
}
// Cuts through the picture itself: with every beat another, and the halves slip apart.
float4 blades(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float n = hit.w; float3 light = 0; float shade = 0;
    [unroll] for (int k = 0; k < 5; k++)
    {
        float4 h = hash4(float2(fmod(n - k + 4096, 4096), 21)); float ang = (h.x - .5) * 2.4 + (h.y < .5 ? 0 : 3.14159), age = k + 1 - (k == 0 ? hit.x : 0), pow_ = k == 0 ? .45 + .75 * hit.x : .42 * (1 - k / 5.0); float2 c = (h.zw - .5) * float2(1.5, .8), v = turn(p - c, ang); v.y += .10 * v.x * v.x * (h.y - .5) * 2; float side = v.y > 0 ? 1 : -1; p += turn(float2(side, 0), -ang) * .055 * pow_ * smoothstep(2.4, .3, abs(v.x)) * (k < 3 ? 1 : 0);
        float long_ = 2.3, taper = saturate(1 - sq(v.x / long_)), wd = (.004 + .030 * pow_) * taper; light += PALE * smoothstep(w, -w, abs(v.y) - wd) * (.5 + pow_) + lerp(SPARK, MAIN, .25 * k) * exp(-max(abs(v.y) - wd, 0) * (30 - 20 * pow_)) * pow_ * taper * 1.1; float2 g = float2(v.x * 9 - t * 4 * (h.y < .5 ? 1 : -1), v.y * 26); float4 s = hash4(floor(g) + k * 7); light += SPARK * step(.86, s.x) * smoothstep(.5, .1, abs(frac(g.y) - .5)) * exp(-abs(v.y) * 7) * pow_ * .9;
    }
    // Behind it ink runs, and a great disc hangs there.
    float f = fbm(p * float2(1.5, 2.4) + float2(t * .16, -t * .06)), f2 = fbm(p * 3.0 + f * 2.2 - t * .10); float3 col = lerp(lerp(GROUND, SECOND, .55), MAIN, smoothstep(.40, .75, f2) * .75); float R = .52 + .05 * low.x, l = length(p - float2(.10, -.05)); float disc = l - R + .05 * (f2 - .5); col = lerp(col, lerp(MAIN, SPARK, saturate(.5 - p.y)), fl(disc, w * 1.5)); col += MAIN * exp(-max(disc, 0) * 4) * (.25 + .4 * low.x); float br = smoothstep(.60, .66, f + .10 * sin(p.y * 5 + f2 * 6)); col = lerp(col, INK, br * .85); col = lerp(col, INK, smoothstep(.50, .53, abs(frac(p.y * 1.1 + .25 * sin(p.x * 1.3 + t * .2)) - .5) * 2 * f2 * 1.3) * .0);
    [unroll] for (int j = 0; j < 2; j++) { float2 g = p * (3.4 - j) + float2(-t * .5, t * .22) + j * 3; float4 h = hash4(floor(g) + j * 13 + 90); float2 v = turn(frac(g) - .5 - (h.xy - .5) * .5, h.z * 6 + t); float d = oval(v, float2(.12, .05) * (.7 + .6 * h.w)); col = lerp(col, lerp(SPARK, PALE, h.w), fl(d, w * 3) * step(.62, h.z)); }
    return whole(q, col + light, l * .3 + f * .2);
}
// A summer that never ends: clouds like mountains, a meadow, and the wind in it.
float heap(float2 p, float seed) { float d = 9; [unroll] for (int k = 0; k < 7; k++) { float4 h = hash4(float2(k, seed)); float2 c = float2((k - 3) * .15 + (h.x - .5) * .10, -(1 - abs(k - 3) / 3.6) * (.30 + .16 * h.y)); d = min(d, length(p - c) - .13 - .09 * h.z * (1 - abs(k - 3) * .16)); } return max(min(d, max(abs(p.x) - .52, abs(p.y + .06) - .10)), p.y - .05 - .02 * sin(p.x * 20)); }
float4 summer(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float3 col = lerp(lerp(MAIN, SECOND, .45), lerp(MAIN, PALE, .62), saturate(pow(p.y * .55 + .60, 1.3))); float2 s = p - float2(-.95, -.62); float sl = length(s); col += PALE * (exp(-sl * 5.5) * 1.0 + exp(-sl * 1.5) * .28 * (1 + low.x)); { float a = atan2(s.y, s.x); float rays = noise(float2(a * 5 + 9, t * .15)) * noise(float2(a * 11, -t * .1)); col += PALE * rays * exp(-sl * .8) * .55 * (.6 + .8 * hit.x); }
    [unroll] for (int k = 0; k < 4; k++) { float S = 1.65 - .30 * k, X = p.x * S - t * (.018 + .016 * k) + k * 1.37, c = floor(X / 1.5); float2 v = float2((frac(X / 1.5) - .5) * 1.5, p.y * S + .20 - .20 * k + .22 * (hash(float2(c, k)) - .5)); float sd = c * 3 + k * 17; v.y *= .82; float grow = 1 + .05 * low.x + .03 * hit.x, d = heap(v / grow, sd), d2 = heap((v + float2(.055, .075)) / grow, sd), d3 = heap((v + float2(.11, .16)) / grow, sd); float3 b = lerp(lerp(MAIN, SECOND, .25), PALE, .42); b = lerp(b, lerp(MAIN, PALE, .72), fl(d2 + .02, w * S)); b = lerp(b, PALE, fl(d3 + .045, w * S)); col = lerp(col, b, fl(d, w * S) * (k == 0 ? .75 : 1)); }
    // A trail across the sky, then hills, then grass.
    float2 v = turn(p - float2(.4, -.62), -.32); col = lerp(col, PALE, smoothstep(.016 + .02 * saturate(-v.x), 0, abs(v.y)) * step(v.x, frac(t * .02) * 3 - 1.2) * .65);
    [unroll] for (int j = 0; j < 3; j++) { float h = .50 + .15 * j - (.11 - .02 * j) * sin(p.x * (1.0 + .4 * j) + j * 2.3 + .4) - .03 * sin(p.x * 3.1 + j); float gust = noise(float2(p.x * 2.2 - t * (.8 + .25 * j), p.y * 3 + j * 4)), blade = noise(float2(p.x * (60 - 12 * j) + gust * 7, j * 5)) * .035 * (j + 1) * (.6 + .8 * band((uint)j + 1)); float d = h - blade - p.y; float3 g = lerp(lerp(SPARK, MAIN, .25 + .15 * j), SECOND, saturate((p.y - h) * 1.8 + .10 * j)); g = lerp(g, PALE, smoothstep(.58, .75, gust) * (.28 + .30 * low.y)); g *= .88 + .24 * noise(float2(p.x * 45 + gust * 5, p.y * 7)); col = lerp(col, g, fl(d, w * 1.5)); }
    [unroll] for (int i = 0; i < 2; i++) { float2 g = p * (4 - i) + float2(-t * .55, -t * .10 + .3 * sin(p.x * 3 + t)) + i * 9; float4 h = hash4(floor(g) + i * 41); float d = length(turn(frac(g) - .5 - (h.xy - .5) * .6, t + h.z * 9) * float2(1, 2.4)) - .050; col = lerp(col, lerp(PALE, SPARK, .3), fl(d, w * 4) * step(.74, h.w)); } return whole(q, col, p.y * .25 + .1);
}
// The great wave, as if cut in wood: line beside line, and claws of foam.
float4 wave(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float3 col = lerp(lerp(PALE, MAIN, .12), lerp(SPARK, PALE, .35), saturate(.35 - p.y * .7)); float2 s = p - float2(.55, -.36); float R = .30 + .025 * low.x; col = lerp(col, lerp(MAIN, SPARK, .55), fl(length(s) - R, w)); float bk = fbm(float2(p.x * 1.2 - t * .04, p.y * 5)); col = lerp(col, lerp(PALE, SECOND, .22), smoothstep(.55, .57, bk) * .55); col *= .94 + .08 * noise(float2(p.x * 3, p.y * 90));
    [unroll] for (int k = 0; k < 5; k++)
    {
        float l = band((uint)(4 - k)), A = (.15 + .05 * k) * (.75 + .55 * l + .15 * hit.x), F = 1.55 - .16 * k, x = p.x * F + t * (.22 + .07 * k) * (k & 1 ? -1 : 1) + k * 1.9, way = k & 1 ? -1 : 1; float base = -.12 + .27 * k; x += way * .24 * sin(x) * 1.0 + way * .55 * saturate((base - p.y) / A) * .5; float c = pow(.5 + .5 * sin(x), 1.7), y0 = base - A * (2.0 * c - .55), dep = p.y - y0; float claws = .030 * (abs(frac(x * 3.6 + .3 * sin(x * 5)) - .5) * 2) * smoothstep(.25, .9, c) + .012 * abs(frac(x * 9.7) - .5) * c; dep += claws * 1.2;
        float d = -dep * .8; float3 b = lerp(SECOND, MAIN, .18 + .14 * (k % 3)); float st = abs(frac(dep * (9 - k) / (.55 + .45 * c) + .15 * sin(x * 2)) - .5); b = lerp(b, lerp(MAIN, PALE, .55), smoothstep(.17, .13, st) * smoothstep(.03, .10, dep) * .85); b = lerp(b, lerp(GROUND, SECOND, .5), smoothstep(.28, .85, dep) * .75); float foam = smoothstep(.035 + .070 * c, .025 + .055 * c, dep + .018 * sin(x * 23) * c); b = lerp(b, PALE, foam); col = lerp(col, INK, fl(d - .010, w)); col = lerp(col, b, fl(d, w)); col = lerp(col, INK, ln_(dep - .055 * (.6 + c) - .018 * sin(x * 23) * c, .0035, w) * step(.2, c) * .75);
        float2 g = float2(x * 4.5, (p.y - y0 + .10) * 13 + .5 * sin(t + x)); float4 h = hash4(floor(g) + k * 11); float dr = length((frac(g) - .5 - (h.xy - .5) * .5) * float2(1, .8)) - .10 - .12 * h.w; col = lerp(col, PALE, fl(dr, w * 11) * step(.55, h.z) * step(-.22, p.y - y0) * step(p.y - y0, .02) * smoothstep(.45, .8, c + .25 * l));
    }
    return whole(q, col, p.y * .3 + .05);
}
// Two of them, each with everything they have, and where it meets the air breaks.
float4 clash(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float m = .34 * sin(t * .43) + .10 * sin(t * 1.3) + .10 * (low.x - low.z); float2 c = float2(m, .04 * sin(t * .9)), v = p - c; float r = length(v) + .001, side = v.x < 0 ? 0 : 1; float3 A = lerp(MAIN, SPARK, .15), B = lerp(SECOND, PALE, .30), tint_ = side < .5 ? A : B; float3 col = lerp(lerp(GROUND, tint_, .35), GROUND * .7, saturate(r * .55)) * (.75 + .3 * low.x); float s = streaks(v, .05, -t * .45, 52); col += lerp(tint_, PALE, .3) * s * .45; float dbr = noise(v * 3.4 + 4); col = lerp(col, INK, step(.80, noise(float2(atan2(v.y, v.x) * 7, 3))) * smoothstep(.5, 1.6, r) * .6);
    // The two beams, drawn in flat steps.
    float reach = abs(v.x), run = side < .5 ? 1 : -1, n = noise(float2(v.x * 3.4 * run - t * 5.5, v.y * 5 + side * 9)) * .6 + noise(float2(v.x * 8 * run - t * 9, v.y * 13)) * .4, power = side < .5 ? .75 + .55 * low.x : .75 + .55 * low.z; float thick = (.17 + .10 * smoothstep(.2, 1.7, reach)) * power + .06 * hit.x, d = abs(v.y + .02 * sin(v.x * 9 + t * 8)) / thick + (n - .5) * .75; float e = fwidth(d) + 1e-4; col += tint_ * exp(-max(d - .9, 0) * 1.6) * .55; col = lerp(col, lerp(tint_, INK, .35), fl(d - 1.02, e)); col = lerp(col, tint_ * 1.1, fl(d - .84, e)); col = lerp(col, lerp(tint_, PALE, .65), fl(d - .56, e)); col = lerp(col, PALE, fl(d - .30, e));
    float a = atan2(v.y, v.x), spike = pow(abs(sin(a * 4 + t * 1.7) * sin(a * 7 - t * 2.3)), .6), R = .27 + .10 * low.x + .15 * hit.x + .16 * spike * (.5 + hit.x) + .05 * noise(float2(a * 5, t * 6)); float b = r - R; col += lerp(SPARK, PALE, .4) * exp(-max(b, 0) * 4.5) * (.60 + .6 * hit.x); col = lerp(col, SPARK, fl(b, w)); col = lerp(col, lerp(SPARK, PALE, .7), fl(b + .055, w)); col = lerp(col, PALE, fl(b + .11, w)); col += PALE * fronts(r, 9) * .75; float cross_ = abs(v.x + .03 * (noise(float2(v.y * 9, t * 5)) - .5)); col += PALE * exp(-cross_ * 24) * exp(-abs(v.y) * 1.5) * (.35 + .8 * hit.x);
    float bt = floor(time.y * 10) % 83; [unroll] for (int j = 0; j < 4; j++) { float4 h = hash4(float2(j, floor(bt / 2) + 7)); float2 u = turn(v, h.x * TAU); float jg = u.y - .20 * (noise(float2(u.x * 4, bt + j * 5)) - .5) * saturate(u.x * 2) - .07 * (noise(float2(u.x * 15, bt)) - .5); float on = step(.25, u.x) * step(u.x, .7 + .9 * h.y) * step(.45 - .35 * hit.x, h.z) * (.35 + hit.x); col = lerp(col, PALE, saturate(ln_(jg, .007, w * 1.3) * on * 1.5)); col += SPARK * exp(-abs(jg) * 24) * on * .5; } return whole(q, col, r * .3 + side * .5);
}
// A star falls and breaks, over hills and still water, and the whole sky has colours.
float4 comet(At q)
{
    float t = q.t, w = px(), h = lerp(.50, .42, q.full); float2 p = q.p; float mir = 0; [branch] if (p.y > h) { mir = 1; float s = p.y - h; p.y = h - s * 1.15; p.x += (noise(float2(p.x * 5, s * 40 - t * 1.2)) - .5) * .07 * (.3 + s * 2) * (1 + low.x); } float y01 = saturate((p.y + 1) / (h + 1)); float3 col = lerp(lerp(GROUND, SECOND, .45), lerp(SECOND, MAIN, .60), smoothstep(.05, .75, y01)); col = lerp(col, lerp(SPARK, PALE, .35), smoothstep(.72, 1.05, y01) * .75); float veil = fbm(float2(p.x * 1.1 + t * .03, p.y * 1.8 - t * .02)); col += lerp(MAIN, SPARK, veil) * smoothstep(.42, .75, veil) * .42 * (1 - y01 * .6); float band_ = exp(-sq(dot(p, float2(.45, .89)) + .35 + .12 * (veil - .5)) * 9); col += lerp(MAIN, PALE, .5) * band_ * sq(veil) * .75;
    [unroll] for (int i = 0; i < 3; i++) { float2 g = p * (8 + 7 * i) + i * 3; float4 r = hash4(floor(g) + i * 21); float d = length(frac(g) - .5 - (r.xy - .5) * .7); col += lerp(PALE, SPARK, r.w) * step(.70, r.z) * exp(-d * d * lerp(120, 420, r.w)) * (.35 + .65 * sq(sin(time.y * (.6 + r.x) + r.y * 20))) * (1 - y01 * .8) * (1 + 1.2 * high.x); }
    // The head and its two tails; behind it the pieces.
    float2 dir = normalize(float2(-.86, -.50)); [unroll] for (int k = 0; k < 6; k++) { float4 r = hash4(float2(k, 33)); float2 c = k == 0 ? float2(.52 + .05 * sin(t * .1), -.10 + .03 * sin(t * .13)) : float2(.52, -.10) + float2(-.10 + .62 * r.x, .10 + .38 * r.y) * (.55 + .30 * sin(t * .15 + k)) ; float l = k == 0 ? low.x : level((uint)(r.z * 24)), big = k == 0 ? 1 : .22 + .22 * r.w; float2 v = p - c; float along = dot(v, dir), off = dot(v, float2(-dir.y, dir.x)); float len = (1.5 + .5 * l) * big; float tail = step(0, along) * exp(-along / len * 1.7), wide = (.010 + .115 * along) * lerp(1, .7, k > 0); float wisp = .65 + .5 * noise(float2(along * 3 - t * 1.6, off / max(wide, .01) * 2 + k * 7)); col += lerp(lerp(PALE, SPARK, saturate(along * 1.1)), MAIN, saturate(along * .9 - .2)) * tail * exp(-sq(off / max(wide, .004)) * 1.6) * wisp * (.85 + .5 * l) * lerp(1, .8, k > 0); float2 v2 = turn(v, .16); col += lerp(MAIN, PALE, .3) * step(0, dot(v2, dir)) * exp(-dot(v2, dir) * 1.9 / big) * exp(-abs(dot(v2, float2(-dir.y, dir.x))) * 42) * .45 * (k == 0); float d = length(v); col += PALE * (exp(-d * 34 / big) * 1.6 + exp(-d * 8 / big) * .45 * (1 + 1.2 * hit.x)); }
    [unroll] for (int j = 0; j < 3; j++) { float top = h - .09 + .045 * j - (.13 - .035 * j) * noise(float2(p.x * (1.3 + j) + j * 6, 2)) - .02 * noise(float2(p.x * 9, j)); col = lerp(col, lerp(lerp(SECOND, GROUND, .45 + .22 * j), MAIN, .14 - .04 * j), fl(top - p.y, w * 1.4)); } { float2 g = float2(p.x * 26, floor((p.y - h) * 60)); float4 r = hash4(float2(floor(g.x), g.y + 9)); float2 u = float2(frac(g.x) - .5, frac((p.y - h) * 60) - .5); col += lerp(SPARK, PALE, .4) * step(.80, r.x) * step(h - .055, p.y) * step(p.y, h - .008) * exp(-length(u) * 5) * (.4 + 1.2 * level((uint)(r.y * 24))); }
    [branch] if (mir > .5) { float s = q.p.y - h; col = lerp(col * .82, lerp(GROUND, SECOND, .6), saturate(.10 + s * .55)); col += PALE * pow(noise(float2(q.p.x * 9, s * 70 + t)), 9) * .7; } col += PALE * exp(-abs(q.p.y - h) * 130) * .22; return whole(q, col, y01 * .4 + veil * .15);
}
// From within a machine as large as a house: everything is measured, and something has been found.
float4 cockpit(At q)
{
    float t = q.t, w = px(); float2 p = q.p, lean = float2(.10 * sin(t * .31), .06 * sin(t * .43)); float2 f = p + lean; float3 col = lerp(lerp(SECOND, MAIN, .35), GROUND, saturate(length(f) * .62)) * (.55 + .30 * low.x); float s = streaks(f, .0, t * .42, 60); col += lerp(PALE, SPARK, .3) * s * .75; float hz = turn(f, .10 * sin(t * .37)).y; col = lerp(col, lerp(GROUND, SECOND, .5) * .8, smoothstep(0, w * 2, hz - .16) * .55); col += SPARK * exp(-abs(hz - .16) * 22) * .35; float3 light = 0; float ln0 = 0, r = length(p); 
    // Aim, scale and horizon.
    float a = atan2(p.x, -p.y) / TAU; ln0 += ln_(r - .30 - .02 * hit.x, .0032, w) * step(.10, abs(frac(a * 4 + .125) - .5) * 2 - .0) ; ln0 += ln_(r - .345, .010, w) * step(.62, frac(a * 48 + t * .3)) * .8; float2 e = abs(p); ln0 += ln_(e.y, .0022, w) * step(.05, e.x) * step(e.x, .22) + ln_(e.x, .0022, w) * step(.05, e.y) * step(e.y, .22) + fl(r - .008, w); { float2 v = turn(p, .10 * sin(t * .37)); float y = v.y + .12 * sin(t * .5), k = floor(y / .13 + .5), yy = y - k * .13; float half_ = fmod(abs(k), 2) < 1 ? .20 : .12; ln0 += ln_(yy, .0022, w) * step(.44, abs(v.x)) * step(abs(v.x), .44 + half_) * step(abs(y), .56) * .9 + ln_(abs(v.x) - .44, .0022, w) * step(abs(yy), .022) * step(abs(y), .56); }
    [unroll] for (int k = 0; k < 4; k++) { float4 h = hash4(float2(k, 12)); float2 c = float2(sin(t * (.27 + .08 * k) + h.x * 9) * 1.15, sin(t * (.35 + .06 * k) + h.y * 9) * .56), v = p - c; float l = level((uint)(h.z * 24)), S = .085 + .035 * l + .05 * (1 - smoothstep(0, .6, frac(t * .13 + h.w))) + .02 * hit.x; float2 b = abs(v); float box_ = max(b.x, b.y) - S, corner = step(S * .45, min(b.x, b.y)); light += (k == 0 ? SPARK : lerp(MAIN, PALE, .45)) * (ln_(box_, .0045, w) * corner * 1.3 + exp(-abs(box_) * 40) * corner * .28); float bod = star(turn(v, t * (.5 + h.x)), S * .42); light += (k == 0 ? SPARK : PALE) * (fl(bod, w) * (.55 + .8 * l) + exp(-length(v) * 20) * .5); if (k == 0) { float2 u = v - float2(S + .02, -S); ln0 += ln_(dot(u - float2(.05, -.05), normalize(float2(1, 1))), .002, w) * step(0, u.x) * step(u.x, .10); ln0 += ln_(v.y + S + .10, .002, w) * step(S + .12, v.x) * step(v.x, S + .42); [unroll] for (int j = 0; j < 3; j++) ln0 += fl(max(abs(v.y + S + .07 - j * .028) - .007, max(S + .14 - v.x, v.x - S - .14 - .24 * level((uint)(j * 6 + 2)))), w) * .8; } }
    // The frame, with everything that is heard.
    float2 c2 = float2(e.x / view.z, e.y); float rim_ = max(c2.x - .90, c2.y - .88) ; float cut = (c2.x + c2.y) - 1.62, frame = max(rim_, cut); col = lerp(col, lerp(GROUND, SECOND, .42) * (.7 + .3 * noise(p * 3)), smoothstep(0, w * 1.5, frame)); ln0 += ln_(frame, .004, w) + ln_(frame - .030, .0018, w) * .6; { float i = floor((p.x / view.z * .5 + .5) * 72), l = level((uint)(abs(i - 36) / 1.5)); ln0 += step(abs(frac((p.x / view.z * .5 + .5) * 72) - .5), .30) * step(.93 - .16 * l, e.y) * step(e.y, .93) * step(e.x, 1.0) * .85 * step(0, p.y); float j = floor((p.y * .5 + .5) * 60), m = level((uint)(abs(j - 30) * .8)); ln0 += step(abs(frac((p.y * .5 + .5) * 60) - .5), .28) * step(view.z - .10 - .20 * m, e.x) * step(e.x, view.z - .10) * step(e.y, .42) * .8; }
    light += lerp(SPARK, PALE, .45) * saturate(ln0) * (.72 + .45 * hit.x) + SPARK * saturate(ln0) * .15; float scan_ = exp(-abs(p.y - (frac(t * .12) * 2.6 - 1.3)) * 26); light += MAIN * scan_ * .22; col = col * (.93 + .07 * sin(q.p.y / w * 1.6)) + light + SPARK * fronts(r, 10) * .28; return whole(q, col, r * .25 + p.x * .08);
}
// A page of a comic: every panel has its own way to shout, and new ones come with the bar.
float4 panels(At q)
{
    float t = q.t, w = px(); float n = floor(hit.w / 4); float2 p = q.p, lo = float2(-view.z, -1), hi = float2(view.z, 1); float edge = 9, id = 1;
    [unroll] for (int k = 0; k < 3; k++) { float4 h = hash4(float2(id * 7 + k, n)); float2 sz = hi - lo; bool wide_ = sz.x > sz.y * 1.15; float at_ = lerp(.34, .66, h.x), sl = (h.y - .5) * .42; if (wide_) { float x = lerp(lo.x, hi.x, at_) + sl * (p.y - (lo.y + hi.y) * .5), d = p.x - x; edge = min(edge, abs(d)); if (d > 0) { lo.x = x; id = id * 2 + 1; } else { hi.x = x; id = id * 2; } } else { float y = lerp(lo.y, hi.y, at_) + sl * .6 * (p.x - (lo.x + hi.x) * .5), d = p.y - y; edge = min(edge, abs(d)); if (d > 0) { lo.y = y; id = id * 2 + 1; } else { hi.y = y; id = id * 2; } } }
    float4 h = hash4(float2(id, n + 5)); float l = level((uint)(h.z * 24)), kind = fmod(id + n, 7); float2 c = (lo + hi) * .5 + (h.xy - .5) * .2, v = p - c; float r = length(v) + .001, a = atan2(v.y, v.x) / TAU + .5; float3 A = h.w < .3 ? MAIN : h.w < .55 ? SPARK : h.w < .8 ? PALE : SECOND, B = h.w < .3 ? SPARK : h.w < .55 ? SECOND : h.w < .8 ? MAIN : PALE; float3 col = A;
    [branch] if (kind < 1) { float x = a * 40, i = floor(x), f = abs(frac(x) - .5) * 2; float4 g = hash4(float2(i, floor(time.y * 10) % 31)); float d = (f - saturate((r - .12 - .20 * g.x + .12 * l) * 1.7)) * r * TAU / 80; col = lerp(B, A, saturate(.2 + r)); col = lerp(col, INK, fl(d, w)); }
    else if (kind < 2) { float2 g = turn(p, .55) * 15; float d = length(frac(g) - .5) - .60 * saturate(.15 + .55 * l + .6 * (v.y / max(hi.y - lo.y, .1) + .35)); col = lerp(A, B, fl(d, w * 15)); }
    else if (kind < 3) { float y = v.y * 4.5 + abs(frac(v.x * 2.2 + t * .3) - .5) * 2.4 - t * .8, k2 = floor(y); col = fmod(k2 + 200, 2) < 1 ? A : B; col = lerp(col, INK, smoothstep(.09 + w * 4, .06, min(frac(y), 1 - frac(y)))); }
    else if (kind < 4) { float f = abs(frac(a * 13 + t * .10) - .5) * 2, R = (.24 + .16 * l + .10 * hit.x) * (1 + .9 * f); col = lerp(A, lerp(A, INK, .25), step(.5, frac(a * 26 - t * .1))); col = lerp(col, INK, fl(r - R * 1.10 - .02, w)); col = lerp(col, B, fl(r - R, w)); col = lerp(col, PALE, fl(r - R * .62, w)); col = lerp(col, INK, ln_(r - R * .62, .006, w)); }
    else if (kind < 5) { float2 e = float2(v.x, v.y) / (.42 + .10 * l); float lid = .58 * (1 - e.x * e.x), open_ = lid * saturate(1.15 - pow(saturate(sin(t * .9 + h.x * 9)), 30)); float d = (abs(e.y) - open_) * .4; col = lerp(A, INK, smoothstep(.2, 1.6, r)); col = lerp(col, INK, fl(d - .03, w)); col = lerp(col, PALE, fl(d, w)); float2 o = e - float2(.16 * sin(t * .8 + h.y * 5), 0); float i2 = length(o) - .36; float in2 = fl(d, w); col = lerp(col, INK, fl(i2 - .05, w * 2.4) * in2); col = lerp(col, B, fl(i2, w * 2.4) * in2); col = lerp(col, INK, fl(length(o) - .16 - .08 * hit.x, w * 2.4) * in2); col = lerp(col, PALE, fl(length(o - float2(-.12, -.12)) - .075, w * 2.4) * in2); }
    else if (kind < 6) { float x = (v.x - v.y * .35) * 9, i = floor(x); float4 g = hash4(float2(i, id)); float run = frac(v.y * .7 - t * (1.0 + g.x) + g.y * 5); col = lerp(A, B, step(.5, frac(x * .5)) * .35); col = lerp(col, INK, fl((abs(frac(x) - .5) - .30 * run) * .11, w) * step(.3, g.z)); }
    else { float f = fbm(v * 2.4 + float2(0, t * .8)); float s = f + .55 - .9 * (v.y - lo.y + c.y) * .0 - .35 * (1 - l) + v.y * .45; float e = fwidth(s) + 1e-4; col = lerp(A, INK, smoothstep(.62 - e, .62 + e, s)); col = lerp(col, B, smoothstep(.70 - e, .70 + e, s)); col = lerp(col, PALE, smoothstep(.86 - e, .86 + e, s)); }
    col *= .92 + .30 * l * .6 + .14 * hit.x; edge -= .022; col = lerp(col, PALE, fl(edge, w)); col = lerp(col, INK, ln_(edge, .010, w)); return whole(q, col, id * .13);
}
// Deep in a wood at night. They glow, they drift, and with the high notes there are more of them.
float4 spirits(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float3 col = lerp(lerp(SECOND, MAIN, .40), GROUND, saturate(.10 + length(p - float2(.1, -.25)) * .62)) * (.80 + .30 * low.x); float a = p.x * .8 + p.y * .35; float shafts = noise(float2(a * 4 + 3, t * .06)) * noise(float2(a * 9 - 2, -t * .09)); col += lerp(PALE, SPARK, .3) * shafts * smoothstep(1.1, -.9, p.y) * .85; float3 light = 0;
    [unroll] for (int k = 0; k < 4; k++)
    {
        float S = 1.15 + .55 * (3 - k), X = p.x * S + t * (.020 + .014 * k) + k * 3.3, c = floor(X); float4 h = hash4(float2(c, k + 70)); float x = frac(X) - .5 - (h.x - .5) * .45, wd = (.050 + .075 * h.y) * (1 + .35 * smoothstep(.3, 1.2, p.y)) + .018 * noise(float2(p.y * 6, c)); float d = abs(x + .05 * sin(p.y * 2 + h.z * 9)) - wd; float3 b = lerp(lerp(SECOND, MAIN, .32), GROUND, .24 + .23 * k); col = lerp(col, b, fl(d, w * S) * (h.w < .85 ? 1 : 0)); float br = abs(p.y + .25 + .5 * h.y - abs(x) * .7 * (h.z - .2)) - .020 * saturate(1 - abs(x) * 2.2); col = lerp(col, b, fl(max(br, -d - .02), w * 2)); float leafs = fbm(float2(X * 2.6, p.y * 2.6 + k * 4 + .04 * sin(t))); col = lerp(col, b * 1.10, smoothstep(.02, -.02, p.y + .98 - .75 * leafs - .05 * k)); float g = 1 - (.16 - .02 * k) - .16 * noise(float2(X * 1.7, k)) - .05 * noise(float2(X * 25 + sin(t + X * 5) * .4, k)); col = lerp(col, b * .9, fl(g + .02 * k - p.y, w * 2)); col += lerp(MAIN, SPARK, .3) * exp(-abs(p.y - g) * 6) * .050 * (1 + low.x);
        // Between the trunks.
        float2 u = p * (2.1 + .7 * k) + float2(.30 * sin(t * .5 + k * 2 + p.y * 2), t * (.10 + .03 * k)) + k * 9; float4 r = hash4(floor(u) + k * 13); float on = level((uint)(r.w * 24)); float2 v = frac(u) - .5 - (r.xy - .5) * .45 - .10 * float2(sin(t * (.6 + r.x) + r.y * 9), cos(t * (.5 + r.y) + r.x * 9)); float R = .045 + .030 * r.w + .028 * on + .012 * hit.x, dd = length(v), here = step(.42, r.z); float3 tint_ = r.w < .5 ? SPARK : lerp(PALE, MAIN, .25); light += tint_ * here * (exp(-dd * 10) * (.35 + .85 * on + .25 * hit.x)); float2 tail = v; tail.x += .05 * sin(v.y * 16 - t * 4 + r.x * 9) * saturate(v.y * 5); float body = max(length(v) - R, -9); float tl = abs(tail.x) - R * saturate(1 - v.y / (R * 3.4)); body = v.y > 0 ? min(body, max(tl, -v.y) * .8) : body; if (v.y > R * 3.4) body = 9; light += lerp(tint_, PALE, .65) * fl(body, w * 3 + .008) * here * (.55 + .5 * on); float2 ey = abs(v - float2(.012 * sin(t * .7 + r.x * 9), -.004)) - float2(R * .38, 0); light *= 1 - .85 * fl(length(ey * float2(1, .62)) - R * .17, w * 3) * here;
    }
    float2 g = p * 8 + float2(sin(t * .4 + p.y * 3), -t * .4); float4 h = hash4(floor(g)); light += SPARK * step(.82, h.z) * exp(-length(frac(g) - .5 - (h.xy - .5) * .6) * 18) * (.3 + 1.5 * high.x) * sq(sin(time.y * (.7 + h.w) + h.x * 9)); return whole(q, col + light, p.x * .10 + p.y * .15);
}
// ---- What follows from a rule ----
// Every tile has two bows and only two ways to lie, and yet pipes come of it that run through the whole picture.
float4 truchet(At q)
{
    float t = q.t; float2 p = turn(q.p, .12 * sin(t * .13)) * 2.7 + float2(t * .16, t * .09); float w = px() * 2.7; float3 col = lerp(GROUND, SECOND, .35 + .25 * noise(q.p * 1.5 + t * .06)) * .8;
    [unroll] for (int j = 0; j < 2; j++)
    {
        float2 g = j ? p : p * .5 + 9.3, id = floor(g), v = frac(g) - .5; float ww = j ? w : w * .5; float h = hash(id + j * 31), way = fmod(abs(id.x + id.y), 2) < 1 ? 1 : -1, tw = floor(h * 2 + .5 * 0) , flip = h < .5 ? 1 : -1; v.x *= flip; float2 c = v.x + v.y > 0 ? .5 : -.5, u = v - c; float r = length(u), d = r - .5, a = atan2(u.y, u.x) / TAU * 4; float along = frac(a) * flip * way; float R = j ? .145 : .165, x = d / R, l = level((uint)(hash(floor(id / 2) + j) * 24)); float body = abs(d) - R - .012 * hit.x; float shade_ = sqrt(saturate(1 - x * x)); float3 tint_ = j ? lerp(MAIN, SPARK, .5 + .5 * sin(id.x * .7 + id.y * .5 + t * .3)) : lerp(SECOND, MAIN, .35);
        col *= 1 - .55 * fl(body - .06, .07); float3 b = tint_ * (.28 + .85 * shade_) * (j ? 1 : .62); b += PALE * pow(saturate(shade_ - .10 + .35 * x), 9) * .55; float run = frac(along - t * (.55 + .2 * j) + .25); float puls = exp(-sq((run - .5) * 6)); b += lerp(SPARK, PALE, .55) * puls * smoothstep(.75, .1, abs(x)) * (.35 + 1.2 * l + .5 * hit.x); float rings = smoothstep(.42, .47, abs(frac(a * 3) - .5)); b *= 1 - .22 * rings; b = lerp(b, lerp(tint_, PALE, .75), ln_(abs(x) - .84, .06, ww * 7) * .6); col = lerp(col, b, fl(body, ww));
    }
    col += SPARK * fronts(length(q.p), 8) * .28; return whole(q, col, length(q.p) * .22 + t * .02);
}
// Glass broken into cells, set in lead, with a light of its own behind each.
float4 mosaic(At q)
{
    float t = q.t; float2 p = q.p * 3.1 + float2(t * .10, -t * .07), id = floor(p), f = frac(p); float w = px() * 3.1, best = 9; float2 at_ = 0, who = 0; [unroll] for (int i = 0; i < 9; i++) { float2 o = float2(i % 3, i / 3) - 1; float4 h = hash4(id + o); float2 c = o + .5 + .40 * sin(t * (.35 + .4 * h.zw) + h.xy * TAU) - f; float d = dot(c, c); if (d < best) { best = d; at_ = c; who = id + o; } } float edge = 9; [unroll] for (int k = 0; k < 25; k++) { float2 o = float2(k % 5, k / 5) - 2; float4 h = hash4(id + o); float2 c = o + .5 + .40 * sin(t * (.35 + .4 * h.zw) + h.xy * TAU) - f, m = c - at_; if (dot(m, m) > .001) edge = min(edge, dot(.5 * (at_ + c), normalize(m))); }
    float4 h = hash4(who + 3); float l = level((uint)(h.x * 24)), r = length(q.p), run = level((uint)(frac(length(who / 3.1) * .5 - t * .07) * 24)); float3 tint_ = h.y < .30 ? MAIN : h.y < .52 ? SPARK : h.y < .72 ? lerp(MAIN, PALE, .45) : h.y < .9 ? lerp(SECOND, MAIN, .35) : PALE; float2 n = (h.zw - .5) * 2; float grain = .82 + .30 * noise(p * 5 + who * 3), lit = .42 + .55 * l + .45 * run + .28 * hit.x * step(.5, h.w); float facet = saturate(.5 + dot(at_, n) * 1.2); float3 col = tint_ * grain * lit * (.65 + .65 * facet); col += lerp(tint_, PALE, .6) * exp(-sqrt(best) * 4.2) * (.18 + .80 * sq(l) + .25 * hit.x); col += PALE * pow(saturate(1 - abs(dot(at_, normalize(n + .01)) - .10) * 5), 5) * .35 * facet; float lead = edge - .035; col = lerp(col, lerp(GROUND, INK, .5), fl(lead, w)); col += lerp(SPARK, PALE, .4) * exp(-edge * 16) * (.06 + .28 * run); col = lerp(col, lerp(MAIN, PALE, .5), ln_(edge - .012, .006, w) * .35); col += PALE * fronts(r, 9) * .28; return whole(q, col, h.y * .6 + r * .15);
}
// A floor of six-sided plates that turn over, wave after wave.
float4 flips(At q)
{
    float S = 4.3, t = q.t; float2 p = turn(q.p, .2 + .06 * sin(t * .17)) * S; const float2 s_ = float2(1, 1.7320508); float2 a = p - s_ * floor(p / s_) - s_ * .5, b = p - s_ * .5 - s_ * floor((p - s_ * .5) / s_) - s_ * .5, g = dot(a, a) < dot(b, b) ? a : b, id = p - g; float4 h = hash4(floor(id * 4 + .5)); float w = px() * S, r = length(id) / S, l = level((uint)(h.x * 24)), wave_ = r * 1.9 - t * .55 + .5 * noise(id * .22 + 3), k = floor(wave_), f = frac(wave_), turned = smoothstep(.0, .42, f) , c = cos(turned * 3.14159); bool new_ = turned > .5; float kk = new_ ? k : k + 1; 
    float2 ax = normalize(float2(.6, .8)), v = float2(dot(g, ax), dot(g, float2(-ax.y, ax.x))); float sq_ = max(abs(c), .03); v.x /= sq_; float2 u = abs(ax * v.x + float2(-ax.y, ax.x) * v.y); float hex = max(u.x, dot(u, float2(.5, .8660254))) - .465; float m = fmod(kk + 400, 4); float3 tint_ = m < 1 ? MAIN : m < 2 ? SPARK : m < 3 ? lerp(SECOND, MAIN, .25) : lerp(PALE, MAIN, .18); tint_ *= .72 + .20 * h.y + .55 * l * (.4 + .6 * h.z); float tilt = sin(turned * 3.14159); float3 face = tint_ * lerp(1, .45, tilt * (v.x > 0 ? 1 : .2)) + PALE * tilt * saturate(-v.x * 2) * .35; float in2 = max(u.x, dot(u, float2(.5, .8660254))) ; face = lerp(face, face * 1.35 + PALE * .06, smoothstep(.30, .29, in2) * .55); face = lerp(face, lerp(tint_, PALE, .7), smoothstep(.030, .012, abs(in2 - .30)) * (.25 + .75 * l)); face = lerp(face, PALE, ln_(hex + .02, .010, w) * .40);
    float3 col = lerp(GROUND, INK, .35) + lerp(SPARK, MAIN, .4) * tilt * (.55 + .7 * low.x) * exp(-length(g) * 2.2) ; col = lerp(col, face, fl(hex * max(sq_, .25), w)); col += SPARK * hit.x * sq(l) * .30 * fl(hex, w) + SPARK * fronts(length(q.p), 8) * .22; return whole(q, col, r * .25 + kk * .07);
}
// What a pen draws whose wheel rolls within a wheel.
float4 spiro(At q)
{
    float t = q.t; float2 p = q.p; float r = length(p) + 1e-4, a = atan2(p.y, p.x), w = px(); float3 col = lerp(lerp(SECOND, MAIN, .30 + .25 * sin(r * 2 - t * .3)), GROUND, saturate(.15 + .42 * r)) * (.62 + .32 * low.x), light = 0;
    [loop] for (int k = 0; k < 4; k++)
    {
        float m = 5 + 2 * k, n = k == 0 ? 7 : k == 1 ? 12 : k == 2 ? 16 : 25, R = .30 + .37 * k, A = (.17 + .035 * k) * (.75 + .55 * band((uint)k)) + .03 * hit.x, turn_ = t * (.10 + .03 * k) * (k & 1 ? -1 : 1), l = band((uint)k); float3 A1 = k % 3 == 0 ? SPARK : k % 3 == 1 ? PALE : lerp(MAIN, PALE, .35); [branch] if (abs(r - R) > A * 1.35 + .12) continue;
        [loop] for (int j = 0; j < (int)m; j++) { float th = a + TAU * j + turn_, ph = th * n / m + t * .35 * (k & 1 ? 1 : -1), s, c; sincos(ph, s, c); float c2 = cos(ph * 2 + t * .2); float rr = R + A * (c * .82 + .18 * c2), dr = -A * n / m * (s * .82 + .36 * sin(ph * 2 + t * .2)), d = abs(r - rr) / sqrt(1 + sq(dr / r)); float run = frac(th / (TAU * m) - time.y * .10 + k * .3), head = exp(-run * 5); light += A1 * (ln_(d, .0034 + .003 * l, w) * (.50 + .55 * l + 1.0 * head) + exp(-d * 60) * (.10 + .20 * l + .45 * head)); }
    }
    light += lerp(SPARK, PALE, .5) * exp(-r * 8) * (.5 + 1.2 * hit.x) + SPARK * fronts(r, 10) * .35; return whole(q, col + light * .85, r * .4 - t * .05);
}
// Sheet upon sheet of cut paper; the deeper, the brighter. The song moves the cuts.
float4 papercut(At q)
{
    float t = q.t * .5; float2 p = q.p; float2 g = p * .85 + float2(t * .06, -t * .04); float2 wv = float2(noise(g * 1.6 + t * .12), noise(g * 1.6 + 7.7 - t * .10)); float2 u = g + wv * .95, L = normalize(float2(-.6, -.8)); float w = px(); float3 col = lerp(SPARK, PALE, .55) * (1.0 + .35 * hit.x + .25 * low.x); 
    [loop] for (int k = 0; k < 7; k++) { float2 o = float2(k * 1.7, k * .9), sh = -L * (.020 + .006 * k); float F = 1.35 + .10 * k; float n = noise(u * F + o) * .72 + noise(u * F * 2.6 + o * 3) * .28, ns = noise((u + sh) * F + o) * .72 + noise((u + sh) * F * 2.6 + o * 3) * .28; float cut = .70 - .055 * k - .07 * (level((uint)(k * 3 + 1)) - .4) - .02 * hit.x; float e = fwidth(n) + 1e-4; float open_ = smoothstep(cut - e, cut + e, n), shs = smoothstep(cut - .06, cut + .05, ns); float x = k / 6.0; float3 b = x < .34 ? lerp(SPARK, MAIN, x * 3) : x < .67 ? lerp(MAIN, SECOND, x * 3 - 1) : lerp(SECOND, GROUND, (x * 3 - 2) * .55); b *= .94 + .12 * noise(p * 60 + k * 5); b *= 1 + .30 * (level((uint)(k * 3 + 1)) - .3); b += PALE * smoothstep(.022, .0, n - cut + .022) * step(n, cut) * .28; col *= lerp(.42, 1, shs); col = lerp(b, col, open_); }
    col += PALE * fronts(length(p), 10) * .16; return whole(q, col, wv.x * .5 + length(p) * .15);
}
// Two substances that eat each other leave a labyrinth. This one never comes to rest.
float4 coral(At q)
{
    float t = q.t; float2 p = q.p * 1.0; float2 b = float2(noise(p * 1.3 + t * .05), noise(p * 1.3 + 5 - t * .04)) - .5; float2 u = p + b * .75; float K = 30 - 7 * low.x * 0 + 6 * noise(p * .8 + 3), v = 0; float2 g = 0; float l = level((uint)(saturate(length(p) * .5) * 23)); [unroll] for (int k = 0; k < 9; k++) { float a = k * .3490659, s, c; sincos(a, s, c); float2 d = float2(c, s); float ph = dot(u, d) * K + 5.5 * noise(p * 1.1 + k * 3.1) + t * .28 * (k & 1 ? 1 : -1); v += cos(ph); g -= sin(ph) * d; } v = v / 9 * 2.6; g = g / 9 * 2.6; float bias = .30 * (l - .35) + .14 * hit.x * sin(length(p) * 8 - t * 3), h = v + bias, m = smoothstep(-.32, .32, h); float3 n = normalize(float3(-g * (1 - abs(m * 2 - 1)) * 1.5, .75)); float lit = saturate(dot(n, normalize(float3(-.5, -.7, .65)))), spec = pow(saturate(dot(reflect(float3(0, 0, -1), n), normalize(float3(-.5, -.7, .6)))), 14);
    float run = level((uint)(frac(length(p + b) * .6 - t * .08) * 24)); float3 deep = lerp(GROUND, SECOND, .45 + .30 * b.x) * (.55 + .4 * run), top = lerp(lerp(MAIN, SPARK, saturate(.5 + b.y * 2.2)), PALE, .12 + .30 * run); float3 col = lerp(deep, top, m) * (.42 + .80 * lit) + PALE * spec * (.45 + .5 * high.x); col += lerp(SPARK, PALE, .3) * exp(-sq(h * 3.4)) * (.10 + .75 * sq(run) + .25 * hit.x); col += SPARK * fronts(length(p), 8) * .22; return whole(q, col, length(p + b) * .3 + v * .08);
}
// Ribbons over and under each other, and each carries a sound.
float4 weave(At q)
{
    float t = q.t, S = 3.6; float2 p = turn(q.p, .7853982 + .05 * sin(t * .15)) * S + .16 * sin(q.p.yx * 2.4 + t * .4); float w = px() * S; float2 id = floor(p), v = frac(p) - .5; bool over_ = fmod(abs(id.x + id.y), 2) < 1; float3 col = GROUND * .5; 
    [unroll] for (int k = 0; k < 2; k++) { bool ver = (k == 1) == over_; float c = ver ? id.x : id.y, x = ver ? v.x : v.y, y = ver ? p.y : p.x, u = ver ? v.y : v.x; float4 h = hash4(float2(c, ver ? 3 : 8)); float l = level((uint)(h.x * 24)), wd = .38 + .035 * l; float3 b = h.y < .30 ? MAIN : h.y < .55 ? lerp(SECOND, MAIN, .25) : h.y < .80 ? SPARK : lerp(PALE, MAIN, .12); float hump = k == 1 ? cos(u * 3.14159) : .30 * (1 - cos(u * 3.14159)); b *= .45 + .62 * hump + .28 * l; float st = abs(x) / wd; float line_ = h.z < .33 ? smoothstep(.10, .05, abs(st - .62)) : h.z < .66 ? step(.55, frac(y * 3)) * step(st, .30) : smoothstep(.30, .22, length(float2(x * 2.6, frac(y * 2) - .5))); b = lerp(b, lerp(PALE, SPARK, h.w) * (.55 + .6 * hump), line_ * .7); float run = exp(-sq((frac(y * .11 - t * (.16 + .14 * h.w) * (h.y < .5 ? 1 : -1) + h.x) - .5) * 9)); b += lerp(SPARK, PALE, .6) * run * (.25 + .9 * l + .3 * hit.x) * smoothstep(1, .3, st); b += PALE * exp(-sq((x + .10) * 9)) * .16 * hump; col *= 1 - .60 * smoothstep(.13, 0, abs(x) - wd) * (k == 1 ? 1 : 0); col = lerp(col, b, fl(abs(x) - wd, w)); }
    col += SPARK * fronts(length(q.p), 8) * .20; return whole(q, col, (id.x + id.y) * .05 + length(q.p) * .1);
}
// Three mirrors and a handful of coloured glass.
float4 kaleido(At q)
{
    float t = q.t; float2 p = turn(q.p, t * .04) * (1.25 - .06 * hit.x); float w = px() * 1.25; const float2 n1 = float2(.8660254, .5); float flips_ = 0; [unroll] for (int k = 0; k < 7; k++) { if (p.y < 0) { p.y = -p.y; flips_++; } float d = dot(p, float2(.8660254, -.5)); if (d < 0) { p -= 2 * d * float2(.8660254, -.5); flips_++; } d = dot(p, n1) - .5196152; if (d > 0) { p -= 2 * d * n1; flips_++; } } float2 c = float2(.28, .16); float3 col = lerp(GROUND, SECOND, .5) * .8, light = 0;
    [loop] for (int i = 0; i < 8; i++) { float4 h = hash4(float2(i, 77)); float l = level((uint)(h.x * 24)); float2 at_ = c + .27 * float2(sin(t * (.17 + .13 * h.y) + h.z * 9), cos(t * (.14 + .15 * h.w) + h.x * 9)); float2 v = turn(p - at_, t * (.2 + .3 * h.x) * (i & 1 ? 1 : -1) + h.y * 6); float R = (.080 + .095 * h.z) * (.85 + .45 * l + .15 * hit.x); int kind = i % 4; float d = kind == 0 ? tri_(v, R * 1.5) : kind == 1 ? length(v) - R : kind == 2 ? max(abs(v.x), abs(v.y) * 2.1) - R : max(abs(v.x) * .866 + abs(v.y) * .5, abs(v.y)) - R; float3 b = i % 5 == 0 ? SPARK : i % 5 == 1 ? MAIN : i % 5 == 2 ? PALE : i % 5 == 3 ? lerp(SECOND, MAIN, .3) : lerp(MAIN, SPARK, .5); float in2 = fl(d, w); col = lerp(col, lerp(col * b * 1.6, b, .62) * (.70 + .55 * l) * (.75 + .45 * saturate(.5 - v.y / R * .5)), in2 * .88); light += b * exp(-max(d, 0) * 22) * (.05 + .28 * sq(l)); col = lerp(col, lerp(b, PALE, .7), ln_(d + .010, .004, w) * .85); }
    float seam = min(min(p.y, dot(p, float2(.8660254, -.5))), .5196152 - dot(p, n1)); light += lerp(SPARK, PALE, .5) * exp(-abs(seam) * 70) * (.14 + .45 * hit.x); col *= fmod(flips_, 2) < 1 ? 1.08 : .90; float r = length(q.p); return whole(q, col + light + PALE * fronts(r, 9) * .28, r * .35 - t * .04);
}
// Balls in balls in balls, for ever: turned inside out and folded, over and over.
float4 bubbles(At q)
{
    float t = q.t; float2 p = turn(q.p, .05 * t) * .62 + float2(.22 * sin(t * .11), .18 * cos(t * .13)); float s = 1.12 + .10 * sin(t * .17) + .05 * low.x, sc = 1, trap = 9, tr2 = 9, n = 0, w = px() * .62; [unroll] for (int k = 0; k < 8; k++) { p = -1 + 2 * frac(.5 * p + .5); float r2 = dot(p, p), kf = s / max(r2, .02); p *= kf; sc *= kf; float a = abs(r2 - .55 - .25 * sin(t * .2 + k)); if (a < trap) { trap = a; n = k; } tr2 = min(tr2, abs(p.x * p.y)); }
    float d = .25 * min(abs(p.y), abs(p.x)) / sc, l = level((uint)(n * 2.9)), line_ = smoothstep(w * 1.8, 0, d - .0004), r = length(q.p), fine = saturate(1.6 - log2(max(sc * w, .001)) * .35 - 1.2); float glow_ = exp(-d * 150); float x = frac(n * .27 + trap * .6 - t * .03); float3 b = x < .33 ? lerp(MAIN, SPARK, x * 3) : x < .66 ? lerp(SPARK, PALE, x * 3 - 1) : lerp(PALE, MAIN, x * 3 - 2); float3 col = lerp(lerp(GROUND, SECOND, .7), b, saturate(1.15 - trap * 2.0)) * (.45 + .75 * l + .25 * low.x); col *= .55 + .55 * saturate(d * 90); col += lerp(SPARK, PALE, .5) * (line_ * .85 + glow_ * .22) * (.45 + .7 * l + .45 * hit.x) * saturate(.35 + fine); col += lerp(MAIN, SPARK, .5) * exp(-tr2 * 9) * .22 * (1 + hit.x); col += SPARK * fronts(r, 8) * .25; return whole(q, col, x * .6 + r * .2);
}
// Tiles on a spiral that has no end; everything falls towards the middle, and the bass pulls.
float4 vortex(At q)
{
    float t = q.t; float2 p = q.p + .05 * float2(sin(t * .7), cos(t * .6)); float r = length(p) + 1e-4, a = atan2(p.y, p.x) / TAU, lr = log(r); float w = px() / r; const float N = 14; float2 g = float2(a * N + lr * 2.2, lr * 2.2 * 1.0 - a * 4) + float2(t * .22, t * .85); float2 id = floor(g), v = frac(g) - .5; float4 h = hash4(float2(fmod(id.x + id.y * 0 + 700, 7), fmod(id.y + 700, 11)));
    float l = level((uint)(h.x * 24)), aa = w * 2.7, di = abs(v.x) + abs(v.y), sqr = max(abs(v.x), abs(v.y)); float chk = fmod(abs(id.x + id.y), 2); float3 A = chk < 1 ? lerp(MAIN, SPARK, h.y * .8) : lerp(GROUND, SECOND, .65 + .3 * h.z); float3 col = A * (.60 + .75 * l + .22 * hit.x); col = lerp(col, chk < 1 ? PALE : lerp(MAIN, PALE, .3), smoothstep(aa, -aa, di - .30 - .14 * l) * (.55 + .5 * l)); col = lerp(col, chk < 1 ? SECOND : SPARK * (.8 + .7 * l), smoothstep(aa, -aa, di - .16 - .08 * l)); col = lerp(col, lerp(SPARK, PALE, .6), smoothstep(.5 - .035 - aa, .5 - .01, sqr) * .75); float dp = smoothstep(.0, .55, r); col *= .22 + .95 * dp; float arm = pow(.5 + .5 * cos((a * 3 + lr * .9 + t * .32) * TAU), 5); col += lerp(SPARK, PALE, .3) * arm * (.18 + .50 * low.x); col += lerp(SPARK, PALE, .65) * exp(-r * (7.5 - 3 * hit.x)) * (1.1 + 1.2 * hit.x) + PALE * fronts(r, 8) * .40; return whole(q, col, lr * .28 + t * .10);
}
// ---- More for the one artist: ink, and what it is good for ----
void inked(inout float3 c, float3 col, float d, float line_) { float w = px(); c = lerp(c, INK, fl(d - line_, w)); c = lerp(c, col, fl(d, w)); }
float3 paper(At q, float3 a, float3 b) { float n = fbm(q.p * 1.7 + float2(q.t * .05, -q.t * .04)); float3 c = lerp(a, b, smoothstep(.35, .72, n)); return c * (.90 + .14 * noise(q.p * 40) + .10 * low.x); }
// Skulls on skulls, and they all talk at once.
float4 skulls(At q)
{
    float t = q.t; float3 col = paper(q, lerp(MAIN, GROUND, .35), MAIN); float2 p = boil(q.p, .010); [unroll] for (int j = 0; j < 2; j++) { float S = j ? 1.55 : 2.6; float2 g = p * S + float2(t * (j ? .16 : -.09), j * 2.7 + .1); g.x += .5 * fmod(abs(floor(g.y)), 2); float2 id = floor(g), v = frac(g) - .5; float4 h = hash4(id + j * 37); float l = level((uint)(h.x * 24)), open_ = .030 + .15 * l + .06 * hit.x; v = turn(v - (h.yz - .5) * .08, (h.w - .5) * .5 + .08 * sin(t * 1.3 + h.x * 9)) / (1.02 + .10 * l); v.y += .05 + open_ * .25; float a = 1 / S; float3 bone = j ? lerp(PALE, SPARK, h.w * .35) : lerp(lerp(PALE, MAIN, .45), GROUND, .25), dark = j ? INK : lerp(INK, GROUND, .5);
        float jaw = max(oval(v - float2(0, .245 + open_), float2(.165, .125)), -(v.y - .215 - open_)); inked(col, bone * .92, jaw * a, .016 * a * 1.6); float x = abs(frac(v.x * 15) - .5); col = lerp(col, dark, fl((.10 - x) * a * .1 + .0, px()) * fl(max(abs(v.y - .245 - open_) - .030, abs(v.x) - .12) * a, px())); float head = min(oval(v + float2(0, .07), float2(.265, .245)), max(abs(v.x) - .145, abs(v.y - .13) - .095)); inked(col, bone, head * a, .016 * a * 1.6); float2 e = float2(abs(v.x) - .105, v.y + .02); float ey = oval(turn(e, -.25), float2(.078, .090)); col = lerp(col, dark, fl(ey * a, px())); col = lerp(col, SPARK * (.9 + .5 * hit.x), fl((length(e - float2(.0, .01)) - .012 - .034 * l) * a, px()) * j); float no = max(abs(v.x) * 1.7 + (.075 - v.y) * .9 - .055, v.y - .125); col = lerp(col, dark, fl(no * a, px())); float tx = abs(frac(v.x * 15 + .5) - .5); col = lerp(col, dark, step(tx, .09) * fl(max(abs(v.y - .195) - .032, abs(v.x) - .13) * a, px())); float cr = abs(v.x - .10 + .05 * sin(v.y * 40)) - .004; col = lerp(col, dark, fl(max(cr, abs(v.y + .23) - .07) * a, px()) * step(.6, h.z)); }
    return whole(q, col, q.p.x * .15 + t * .02);
}
// Spiders let themselves down, and pull themselves up when it gets loud.
float4 spiders(At q)
{
    float t = q.t, w = px(); float3 col = paper(q, lerp(SECOND, GROUND, .30), lerp(MAIN, SECOND, .35)); float2 m = q.p - float2(.5, -.35); inked(col, lerp(PALE, SPARK, .25), length(m) - .42 - .03 * low.x, .012); { float r = length(q.p - float2(-view.z, -1)), a = atan2(q.p.y + 1, q.p.x + view.z); float web_ = min(abs(frac(a * 6) - .5) * r * .30, abs(frac(r * 5.5 + .35 * abs(frac(a * 6) - .5)) - .5) * .18); col = lerp(col, PALE, fl(web_ - .0025, w) * .55 * smoothstep(1.7, .9, r)); }
    [loop] for (int k = 0; k < 9; k++) { float4 h = hash4(float2(k, 41)); float l = level((uint)(h.x * 24)), x = (h.y - .5) * 2 * view.z + .04 * sin(t * .7 + k), S = lerp(.055, .155, h.z), y = -1 + (.35 + 1.3 * h.w) * (1 - .22 * l) + .10 * sin(t * (.4 + .3 * h.x) + k * 2) - .10 * hit.x; float2 v = q.p - float2(x, y); float dw = v.y < 0 ? abs(v.x + .010 * sin(v.y * 9 + t * 2)) - .0022 : 9; col = lerp(col, PALE, fl(dw, w) * .9); [branch] if (dot(v, v) > S * S * 12) continue; v /= S; float2 e = float2(abs(v.x), v.y); float d = 9, i = 0; [unroll] for (int j = 0; j < 4; j++) { float a = -.9 + .55 * j, wig = .16 * sin(t * 3 + j * 1.9 + k + (v.x < 0 ? 2 : 0)) * (.5 + l); float2 kn = float2(1.25 + .12 * j, a * 1.05 - .55 + wig), ft = float2(1.75 + .25 * sin(j * 2), a * 1.5 + .55 + wig); d = min(d, min(seg(e, float2(.3, a * .3), kn) - .070, seg(e, kn, ft) - .050)); } float body = min(oval(v + float2(0, .25), float2(.62, .72)), oval(v - float2(0, .55), float2(.40, .36))); d = min(d, body); col = lerp(col, lerp(SPARK, PALE, .5), fl((d - .10) * S, w)); col = lerp(col, INK, fl(d * S, w)); float2 mk = float2(abs(v.x), v.y + .28); col = lerp(col, SPARK * (1 + .4 * hit.x), fl((max(abs(mk.y) * 1.0 - .34, mk.x - .05 - abs(mk.y) * .62)) * S, w)); float2 ey = float2(abs(v.x) - .16, v.y - .62); col = lerp(col, PALE, fl((length(ey) - .11) * S, w)); col = lerp(col, INK, fl((length(ey - float2(0, .02)) - .045) * S, w)); }
    return whole(q, col, q.p.y * .2 + .1);
}
// Paint that runs down, colour over colour, and never stops.
float4 drip(At q)
{
    float t = q.t, w = px(); float2 p = boil(q.p, .006); float3 col = paper(q, lerp(PALE, MAIN, .15), lerp(SPARK, PALE, .5)); { float2 g = p * 7; float d = length(frac(g) - .5) - .22 - .10 * low.y; col = lerp(col, MAIN, fl(d, w * 7) * .35); }
    [unroll] for (int k = 4; k >= 0; k--) { float N = 3.4 + 1.1 * k, x = p.x * N + k * 5.3, i = floor(x), f = frac(x) - .5; float4 h = hash4(float2(i, k + 3)); float l = level((uint)(h.x * 24)), len = -.92 + .30 * k + (.75 * h.y * (.55 + .45 * sin(t * (.25 + .3 * h.z) + h.w * 9)) + .42 * l + .08 * hit.x); float wd = .20 + .12 * h.z, s = abs(f), y = p.y; float neck = s - wd * (1 - .25 * smoothstep(len - .5, len, y)); float d = max(neck / N, y - len); d = min(d, length(float2(f / N, y - len)) - (wd + .06) / N); float top = -1.05 + .30 * k, web_ = y - top - .16 * (1 - pow(saturate(.5 - s) * 2, .5)) * 0 - .20 * pow(s * 2, 3); d = min(d, web_ * .7); float3 b = k == 0 ? SPARK : k == 1 ? MAIN : k == 2 ? lerp(SECOND, MAIN, .2) : k == 3 ? lerp(MAIN, PALE, .55) : lerp(GROUND, SECOND, .5); inked(col, b, d, .012); float gl = max(abs(f + wd * .45) / N - .006, max(y - len + .03, -y + len - .30)); col = lerp(col, PALE, fl(gl, w) * .8 * step(web_, 9)); float fall = frac(t * (.35 + .3 * h.w) + h.x * 7), yy = len + .06 + fall * fall * 1.8; float dr = length(float2(f / N, (y - yy) * .75)) - .030 * (1 - .4 * fall); inked(col, b, dr + step(h.y, .45) * 9, .010); }
    return whole(q, col, q.p.y * .25 + q.p.x * .08);
}
// Moths around the one lamp that is still on.
float4 moths(At q)
{
    float t = q.t, w = px(); float2 p = q.p, c = float2(.05 * sin(t * .4), -.18); float r = length(p - c); float3 col = lerp(lerp(SPARK, PALE, .35), lerp(MAIN, SECOND, .55), saturate(r * 1.0)); col = lerp(col, lerp(SECOND, GROUND, .65), saturate(r * .95 - .55)); float rg = abs(frac(r * 5 - t * .35) - .5); col = lerp(col, lerp(col, PALE, .35), smoothstep(.30, .27, rg) * exp(-r * 1.4)); { float a = atan2(p.y - c.y, p.x - c.x) / TAU * 20 + t * .15; float s = abs(frac(a) - .5) * 2; col = lerp(col, PALE, fl((s - .35) * r * .15, w) * .22 * smoothstep(.2, .3, r)); } float bulb0 = min(length(p - c) - .16 - .015 * hit.x, max(abs(p.x - c.x) - .075, abs(p.y - c.y + .19) - .06)); float cord = max(abs(p.x - c.x) - .008, p.y - c.y + .20); inked(col, INK, cord, .001); inked(col, lerp(PALE, SPARK, .25), bulb0, .014); { float2 v = p - c; float fil = seg(float2(abs(v.x), v.y), float2(.03, -.10), float2(.045, .02 + .015 * sin(t * 20))) - .005; col = lerp(col, MAIN, fl(fil, w)); }
    [loop] for (int k = 0; k < 13; k++) { float4 h = hash4(float2(k, 19)); float l = level((uint)(h.x * 24)), T = t * (.45 + .5 * h.y) * (k & 1 ? 1 : -1) + h.z * 20; float R = .34 + 1.15 * h.w + .10 * sin(T * 2.3) - .10 * hit.x; float2 at_ = c + R * float2(cos(T) * 1.15, sin(T * 1.0 + .5 * sin(T * .7)) * .78), v = p - at_; float S = .062 + .060 * h.y + .02 * l; [branch] if (dot(v, v) > S * S * 5) continue; v = turn(v, -(T + 1.57) * 1 + .3 * sin(t * 5 + k)) / S; float flap = .42 + .58 * abs(sin(t * (7 + 3 * h.x) + k * 2)); float2 e = float2(abs(v.x) / flap, v.y); float up_ = oval(turn(e - float2(.72, -.25), .55), float2(.78, .46)), lo = oval(turn(e - float2(.48, .48), -.6), float2(.52, .36)), d = min(up_, lo) * flap; float3 b = lerp(lerp(PALE, MAIN, .25 + .5 * h.z), SPARK, h.w * .4); inked(col, b, d * S, .009); float sp = length(e - float2(.80, -.28)); col = lerp(col, INK, fl((sp - .20) * S * flap, w)); col = lerp(col, SPARK, fl((sp - .10) * S * flap, w)); float body = oval(v, float2(.13, .55)); inked(col, lerp(PALE, SECOND, .5), body * S, .007); float an = seg(float2(abs(v.x), v.y), float2(.04, -.5), float2(.30, -.95)) - .03; col = lerp(col, INK, fl(an * S, w)); }
    return whole(q, col, r * .3);
}
// Everything crawls.
float4 worms(At q)
{
    float t = q.t, w = px(); float3 col = paper(q, lerp(GROUND, SECOND, .5), GROUND); [unroll] for (int k = 0; k < 7; k++) { float4 h = hash4(float2(k, 15)); float l = level((uint)(k * 3 + 2)); float2 p = turn(q.p, h.x * 3.14159 + .10 * sin(t * .2 + k)); float off = (h.y - .5) * 2.0, y = p.y - off - .20 * sin(p.x * (1.9 + h.z) - t * (1.2 + h.w) + k) - .09 * sin(p.x * 5.3 + t * 1.7 + k * 2) * (1 + l), slope = sqrt(1 + sq(.40 * cos(p.x * 2.4 - t * 1.4 + k) + .3 * cos(p.x * 5.3 + t * 1.7 + k * 2))); float R = .095 + .055 * l + .02 * hit.x + .012 * sin(p.x * 26 - t * 5), d = abs(y) / slope - R; float3 b = k % 4 == 0 ? MAIN : k % 4 == 1 ? lerp(PALE, MAIN, .35) : k % 4 == 2 ? SPARK : lerp(SECOND, MAIN, .4); col *= 1 - .35 * fl(d - .03, .04); inked(col, b, d, .013); float s = abs(frac(p.x * 6.5 - t * 1.1) - .5), seg_ = s + abs(y / R) * .12; col = lerp(col, lerp(b, INK, .55), smoothstep(.055, .035, s + .02 * abs(y / R)) * fl(d + .008, w)); col = lerp(col, PALE, fl(abs(y + R * .45) - R * .13, w) * fl(d + .02, w) * step(.12, s) * .75);
        float hx = fmod(t * .35 * (.6 + h.w) + h.z * 9, 5.2) - 2.6; float2 v = float2(p.x - hx, y); float hd = length(v) - R * 1.35; inked(col, b, hd, .013); float2 e = v - float2(R * .4, 0); e.y = abs(e.y) - R * .55; inked(col, PALE, length(e) - R * .46, .007); col = lerp(col, INK, fl(length(e - float2(R * .16, 0)) - R * .20, w)); float mo = oval(v - float2(R * 1.05, 0), float2(R * .22, R * (.25 + .7 * l))); col = lerp(col, INK, fl(mo, w)); }
    return whole(q, col, length(q.p) * .25);
}
// Crows on the wires; when the bass comes, they all fly up.
float crow(float2 v, float flap, float sits) { float d = oval(v, float2(.62, .24)); d = min(d, length(v - float2(.55, -.17)) - .19); d = min(d, max(abs(v.y + .16 - (v.x - .92) * .10) - .075 * saturate(1.15 - v.x) * 2.4, .6 - v.x)); d = min(d, max(max(-v.x - 1.15, v.x + .3), abs(v.y - .05 + v.x * .12) - .06 - .10 * saturate(-v.x - .5))); if (sits < .5) { float2 u = v - float2(-.05, -.05); u = float2(u.x + .25 * abs(u.y), u.y); float tip = -1.05 * flap; float y = u.y / (tip + (tip < 0 ? -.05 : .05)); d = min(d, max(abs(u.x + .12) - .40 * saturate(1 - y), max(-y * .5, (y - 1) * .6)) * .7); } else d = min(d, seg(v, float2(.0, .2), float2(.02, .46)) - .035); return d; }
float4 crows(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float3 col = lerp(lerp(SPARK, PALE, .3), MAIN, saturate(.62 - p.y * .55)); float2 s = p - float2(-.45, .30); inked(col, lerp(PALE, SPARK, .15), length(s) - .46 - .03 * low.x, .0); float rr = abs(frac(length(s) * 4.5 - t * .18) - .5); col = lerp(col, lerp(SPARK, MAIN, .3), smoothstep(.26, .23, rr) * step(.46, length(s)) * .28); float br = noise(float2(p.x * 1.6 - t * .06, p.y * 9)); col = lerp(col, lerp(MAIN, INK, .4), smoothstep(.62, .66, br) * .55); float ht = .72 - .20 * noise(float2(floor(p.x * 7), 3)) - .06 * step(.5, frac(p.x * 7) ) * hash(float2(floor(p.x * 7), 6)); col = lerp(col, lerp(INK, SECOND, .22), fl(ht - p.y, w)); col = lerp(col, lerp(SPARK, PALE, .4), step(.55, hash(floor(float2(p.x * 42, p.y * 22)))) * step(ht + .04, p.y) * step(abs(frac(p.x * 42) - .5), .25) * step(abs(frac(p.y * 22) - .5), .25) * .8);
    [unroll] for (int k = 0; k < 3; k++) { float y0 = -.52 + .34 * k + .10 * sq(frac(p.x * .28 + k * .37) * 2 - 1) - .05 + .012 * sin(t * 2 + p.x * 5) * low.x; col = lerp(col, INK, fl(abs(p.y - y0) - .005, w)); float N = 2.6 + .6 * k, x = p.x * N + k * 3.1, i = floor(x); float4 h = hash4(float2(i, k + 25)); float l = level((uint)(h.x * 24)), up = saturate(smoothstep(.45, .80, l) + hit.y); float X = (i + .5 + (h.y - .5) * .4 - k * 3.1) / N, yw = -.52 + .34 * k + .10 * sq(frac(X * .28 + k * .37) * 2 - 1) - .05; float2 v = p - float2(X, yw - .055 - .22 * up); float S = .105; v /= S; v.x *= h.z < .5 ? 1 : -1; float d = crow(v, sin(t * 9 + i), step(up, .10)) * S; col = lerp(col, INK, fl(d, w) * step(.28, h.w)); col = lerp(col, SPARK, fl(length(v - float2(.60, -.22)) * S - .0060, w) * step(.28, h.w)); }
    [unroll] for (int j = 0; j < 2; j++) { float2 g = p * (1.7 + j) + float2(-t * (.42 + .1 * j), .12 * sin(t + p.x * 2) + j * 3); float4 h = hash4(floor(g) + j * 71); float2 v = (frac(g) - .5 - (h.xy - .5) * .4) / .20; float d = crow(v, sin(t * (7 + 3 * h.z) + h.w * 9), 0) * .2 / (1.7 + j); col = lerp(col, INK, fl(d, w) * step(.45, h.z)); } return whole(q, col, p.y * .25);
}
// Candles that have burned for a long time.
float4 candles(At q)
{
    float t = q.t, w = px(); float2 p = boil(q.p, .005); float3 col = lerp(lerp(MAIN, SECOND, .55), GROUND, saturate(.25 + .5 * length(q.p - float2(0, .1)))) * (.80 + .35 * low.x); float3 light = 0; [unroll] for (int k = 0; k < 3; k++) { float N = 2.0 + 1.0 * (2 - k), x = p.x * N + k * 4.1, i = floor(x); float4 h = hash4(float2(i, k + 9)); float l = level((uint)(h.x * 24)), f = (frac(x) - .5 - (h.y - .5) * .25) / N, wd = .105 + .055 * h.z + .02 * k - .03, top = .55 - .75 * h.w + .16 * k + .03 * sin(t * .1 + i); float s = f / wd, run = .10 * sin(s * 7 + i * 3) + .06 * sin(s * 15 + i), d = max(abs(f) - wd, top + .025 * s * s - p.y); float pool = p.y - top - .16 - run * 1.2 - .10 * h.x; float3 wax = lerp(lerp(PALE, MAIN, .10 + .5 * h.y * (2 - k) * .5), SPARK, .15), side = lerp(wax, SECOND, .35 + .15 * (2 - k)); side = lerp(side, INK, smoothstep(.30, .9, s) * .35); inked(col, lerp(wax, side, fl(-pool, w)), d, .013); col = lerp(col, INK, fl(abs(pool) - .005, w) * fl(d, w) * .7); inked(col, lerp(wax, SPARK, .4), oval(float2(f, p.y - top), float2(wd * .96, .026)), .009); float tall = .13 + .15 * l + .04 * hit.x; float2 v = float2(f + .02 * sin(t * 6 + i * 3 - p.y * 9) * saturate((top - p.y) * 4), top - .035 - p.y); col = lerp(col, INK, fl(max(abs(v.x) - .006, abs(v.y + .015) - .03), w)); float u = v.y / tall, fd = max(abs(v.x) - .052 * pow(saturate(1 - u), .75) * pow(saturate(u + .10), .4) * 1.6, max(-v.y, v.y - tall)); inked(col, lerp(SPARK, MAIN, .25), fd, .008); col = lerp(col, PALE, fl(fd + .018, w)); light += lerp(SPARK, MAIN, .35) * exp(-length(float2(v.x, v.y - tall * .4)) * 4.6) * (.20 + .45 * l + .15 * hit.x); }
    col += light; return whole(q, col, p.x * .12 + p.y * .1);
}
// A wall of old television sets, and nothing good is on.
float4 sets(At q)
{
    float t = q.t, w = px(); float2 p = q.p * 2.15 + float2(t * .06, .2); p.y += .30 * fmod(abs(floor(p.x / 1.12)), 2); float2 g = float2(p.x / 1.12, p.y / .92), id = floor(g), v = (frac(g) - .5) * float2(1.12, .92); float4 h = hash4(id + 5); float l = level((uint)(h.x * 24)), a = w * 2.15; v += .010 * hit.x * float2(sin(t * 40 + h.y * 9), cos(t * 37)); float3 col = INK; float2 e = abs(v); float d = length(max(e - float2(.46, .36), 0)) - .06; float3 body = lerp(lerp(SECOND, MAIN, h.y * .8), GROUND, .15); col = lerp(col, lerp(PALE, body, .55), fl(d - .0, a)); col = lerp(col, body, fl(d + .014, a)); float2 u = (v - float2(-.09, 0)) / float2(.355, .315); u *= 1 + .10 * dot(u.yx, u.yx); float sc = (length(max(abs(u) - .80, 0)) - .20) * .31; float kind = fmod(floor(h.z * 6 + floor(t * .16 + h.w * 5)), 6); float2 k = u; float n = hash(floor(u * 34) + floor(time.y * 22) % 91); float3 s = lerp(INK, PALE, n) ; float r = length(u);
    if (kind < 1) s = lerp(lerp(GROUND, SPARK, .35), PALE, step(.55, n) * (.4 + .6 * l)); else if (kind < 2) { float x = floor((u.x + 1) * 3.5); s = x < 1 ? PALE : x < 2 ? SPARK : x < 3 ? MAIN : x < 4 ? lerp(MAIN, PALE, .5) : x < 5 ? SECOND : x < 6 ? lerp(SPARK, MAIN, .5) : GROUND; } else if (kind < 3) { s = MAIN; float ey = (abs(u.y) - .60 * (1 - u.x * u.x)); s = lerp(s, PALE, fl(ey, a * 3)); s = lerp(s, SPARK, fl(length(u - float2(.3 * sin(t), 0)) - .36, a * 3) * fl(ey, a * 3)); s = lerp(s, INK, fl(length(u - float2(.3 * sin(t), 0)) - .16 - .10 * l, a * 3)); } else if (kind < 4) { s = lerp(SPARK, MAIN, .1); float2 m = float2(abs(u.x), u.y); s = lerp(s, INK, fl(length((m - float2(.38, -.28)) * float2(1.5, 1)) - .20, a * 3)); float mo = max(abs(length(u - float2(0, -.05)) - .62) - .075 - .10 * l, .15 - u.y); s = lerp(s, INK, fl(mo, a * 3)); } else if (kind < 5) { float sp = frac(r * 2.6 - t * 1.1 + atan2(u.y, u.x) / TAU); s = lerp(MAIN, PALE, smoothstep(.45, .55, abs(sp - .5) * 2)); } else { float y = u.y - .5 * (l + .2) * sin(u.x * 9 + t * 7) * exp(-u.x * u.x * 2); s = lerp(GROUND, SPARK, .15); s += SPARK * exp(-abs(y) * 10) * .5; s = lerp(s, PALE, fl(abs(y) - .04, a * 3)); }
    s *= .80 + .20 * sin(u.y * 60) + .35 * hit.x * l; s *= 1 - .35 * smoothstep(.5, 1.3, r); col = lerp(col, INK, fl(sc - .018, a)); col = lerp(col, s, fl(sc, a)); col = lerp(col, PALE, fl(max(abs(dot(u - float2(-.62, -.62), normalize(float2(1, 1)))) - .05, length(u - float2(-.6, -.6)) - .20), a * 3) * .7); float2 kn = v - float2(.385, -.20); inked(col, PALE, (length(kn) - .050) / 2.15, .006); col = lerp(col, INK, fl(seg(kn, 0, .045 * float2(cos(t + h.x * 9), sin(t + h.x * 9))) - .008, a)); kn.y -= .15; inked(col, SPARK, (length(kn) - .038) / 2.15, .006); float gr = max(abs(frac(v.y * 26) - .5) - .22, max(abs(v.x - .385) - .05, abs(v.y - .14) - .10) * 26); col = lerp(col, INK, fl(gr, a * 26)); return whole(q, col, h.y * .5);
}
// Thorns, wire, and hearts that got caught in it.
float4 barbed(At q)
{
    float t = q.t, w = px(); float3 col = paper(q, MAIN, lerp(MAIN, GROUND, .45)); { float a = atan2(q.p.y, q.p.x) / TAU * 16 + t * .08; col = lerp(col, lerp(MAIN, SPARK, .55), step(.5, frac(a)) * .30); } [loop] for (int k = 0; k < 4; k++) { float4 h = hash4(float2(k, 29)); float2 c = float2((k - 1.5) * .92 + .10 * sin(t * .5 + k), .30 * sin(k * 2.4 + t * .33)); float l = band((uint)k), S = .27 * (1 + .22 * l + .14 * hit.x); float2 v = turn(q.p - c, .22 * sin(t * .6 + k * 2)) / S; v.y += .10; float2 e = float2(abs(v.x), -v.y); float d = e.x + e.y > .9 ? length(e - float2(.42, .48)) - .60 : max(length(e - float2(.42, .48)) - .60, -9); { float2 z = e - .5 * max(e.x + e.y, 0); float hd = e.y + e.x > 1.0 ? length(e - float2(.25, .75)) - .35355 : min(length(e - float2(0, 1)), length(z)) * sign(e.x - e.y); d = hd; } d = d - .10; inked(col, lerp(MAIN, SPARK, .15 + .5 * (k & 1)), d * S, .017); col = lerp(col, PALE, fl((oval(turn(e - float2(.42, .72), .7), float2(.18, .08))) * S, w)); float cr = abs(v.x + .10 * (abs(frac(v.y * 2.4) - .5) * 4 - 1)) - .035; col = lerp(col, INK, fl(max(cr * S, d * S + .02), w) * (.2 + .8 * step(.55, l + hit.x * .4))); }
    [unroll] for (int j = 0; j < 6; j++) { float4 h = hash4(float2(j, 55)); float2 p = turn(q.p, (h.x - .5) * 1.5 + (j & 1 ? .5 : -.5)); float shake = .018 * hit.x * sin(p.x * 30 + t * 40), y = p.y - (h.y - .5) * 1.9 - .06 * sin(p.x * 2 + j + t * .4) - shake; float tw = .013 * sin(p.x * 46), d = min(abs(y - tw), abs(y + tw)) - .0065; float x = p.x * 3.2 + h.z * 5, f = (frac(x) - .5) / 3.2; float b = 9; [unroll] for (int s = 0; s < 2; s++) { float2 u = turn(float2(f, y), s ? .95 : -.95); b = min(b, max(abs(u.x) - .0085 * saturate(1.2 - abs(u.y) / .075), abs(u.y) - .075)); } b = min(b, max(abs(y) - .024, abs(f) - .022)); d = min(d, b); col = lerp(col, lerp(PALE, SPARK, .2), fl(d - .008, w)); col = lerp(col, INK, fl(d, w)); }
    return whole(q, col, q.p.x * .2 + .1);
}
// Loudspeakers as high as a house, and every one of them is at its limit.
float4 stacks(At q)
{
    float t = q.t, w = px(); float2 sh = .012 * hit.x * float2(sin(t * 53), cos(t * 47)); float2 p = q.p * 1.55 + sh; float2 g = p / float2(.95, 1.0) + .5, id = floor(g), v = (frac(g) - .5) * float2(.95, 1.0); float4 h = hash4(id + 81); float a = w * 1.55; float3 col = INK; float2 e = abs(v); float box_ = max(e.x - .455, e.y - .48); float3 wood = lerp(lerp(GROUND, SECOND, .55 + .4 * h.x), MAIN, .15); wood *= .85 + .2 * noise(float2(v.x * 6 + h.y * 9, v.y * 60)); col = lerp(col, wood, fl(box_, a)); col = lerp(col, lerp(MAIN, PALE, .3), ln_(box_ + .022, .005, a)); bool two = h.z < .45; float l1 = level((uint)(h.w * 9)), l2 = level((uint)(12 + h.x * 11));
    [unroll] for (int k = 0; k < 2; k++) { float2 c = two ? float2(0, k ? .235 : -.235) : float2(0, k ? -.36 : .075); float R = two ? .205 : (k ? .085 : .345); float l = saturate((two ? (k ? l1 : l2) : (k ? l2 : l1)) * .85 + .45 * hit.x); float2 u = v - c; float r = length(u) / R; [branch] if (r > 1.35) continue; float an = atan2(u.y, u.x) / TAU; inked(col, lerp(SECOND, PALE, .35), (r - 1) * R / 1.55, .012); float bolts = length(float2((frac(an * 8) - .5) * TAU * R / 8, (r - .92) * R)) - .013; col = lerp(col, INK, fl(bolts, a)); float push = 1 - .16 * l; float in2 = r / push; col = lerp(col, INK, fl((r - .84) * R, a)); float rings = abs(frac(in2 * 7 - l * 1.5) - .5); float3 cone = lerp(lerp(MAIN, SPARK, l), INK, .30 + .45 * step(.28, rings)) * (.75 + .5 * l); cone = lerp(cone, INK, .55 * smoothstep(.25, .8, in2) * step(.5, frac(an * 2 + .12))) ; col = lerp(col, cone, fl((r - .80) * R, a)); float cap = in2 - .30 - .10 * l; inked(col, lerp(SPARK, PALE, .25 + .6 * l), cap * R * push / 1.55, .010); col = lerp(col, PALE, fl(length(u + R * .10) - R * .06, a)); }
    [unroll] for (int j = 0; j < 4; j++) { float age = ring[j].z; float d = abs(length(q.p) - age * 1.5) - .012 * ring[j].w; float z = .03 * (abs(frac(atan2(q.p.y, q.p.x) / TAU * 40) - .5) * 4 - 1); d = abs(length(q.p) + z - age * 1.5) - .014; col = lerp(col, PALE, fl(d, w) * saturate(1.1 - age) * step(.01, ring[j].w) * .9); } return whole(q, col, id.x * .12 + id.y * .17);
}
// A head laid open. What goes on in there can be seen.
float4 brain(At q)
{
    float t = q.t, w = px(); float2 p = boil(q.p, .006); p.x = abs(p.x) - .02; float2 b = float2(noise(p * 1.9 + t * .05), noise(p * 1.9 + 7)) - .5; float2 u = p + b * .55; float v = 0; [unroll] for (int k = 0; k < 7; k++) { float s, c; sincos(k * .4487990, s, c); v += cos(dot(u, float2(c, s)) * 23 + 6 * noise(p * 1.3 + k * 4.7) + .5 * sin(t * .5 + k)); } v /= 7; float l = level((uint)(frac(length(p) * .55 - t * .10) * 24)), h = v * 2.6 + .25 * hit.x; float e = fwidth(h) + 1e-4; float3 col = lerp(lerp(MAIN, PALE, .28), lerp(MAIN, PALE, .55), smoothstep(.1, .9, h)); col = lerp(col, lerp(MAIN, SECOND, .5), smoothstep(-.05, -.45, h)); col = lerp(col, INK, smoothstep(.30 + e, .30, abs(h + .42)) * .92); col = lerp(col, SPARK, smoothstep(.45, .8, h) * sq(l) * .9); col = lerp(col, PALE, smoothstep(.06 + e, .06, abs(h - .75)) * .5); float mid = p.x - .012 - .020 * sin(p.y * 13 + t); col = lerp(col, INK, fl(mid, w));
    float bt = floor(time.y * 9) % 71; [unroll] for (int j = 0; j < 3; j++) { float4 r = hash4(float2(j, floor(bt / 2) + 9)); float2 z = turn(q.p - (r.xy - .5) * float2(2.8, 1.5), r.z * 6); float jg = z.y - .13 * (noise(float2(z.x * 5, bt + j)) - .5) * 2 - .05 * (noise(float2(z.x * 19, bt)) - .5) * 2, on = step(.5 - .45 * hit.x, r.w) * smoothstep(.62, .3, abs(z.x)); col = lerp(col, INK, saturate(ln_(jg, .022, w) * on)); col = lerp(col, SPARK, saturate(ln_(jg, .011, w) * on * 1.4)); } return whole(q, col, h * .12 + length(q.p) * .2);
}
// Small ghosts, none of them unhappy.
float4 ghosts(At q)
{
    float t = q.t, w = px(); float3 col = lerp(lerp(SECOND, MAIN, .35), GROUND, saturate(.15 + .45 * length(q.p - float2(.4, -.3)))) * (.85 + .25 * low.x); float2 m = q.p - float2(.72, -.48); inked(col, lerp(PALE, SPARK, .3), max(length(m) - .30, -(length(m - float2(.13, -.07)) - .25)), .012); { float2 g = q.p * 4; float4 r = hash4(floor(g) + 3); col = lerp(col, PALE, fl(star(turn(frac(g) - .5 - (r.xy - .5) * .5, r.z * 6), .06 + .04 * r.w) / 4, w) * step(.62, r.z)); }
    [unroll] for (int j = 0; j < 3; j++) { float S = 1.95 - .42 * j; float2 g = q.p * S + float2(t * (.12 + .05 * j) * (j & 1 ? -1 : 1), t * .11) + j * 4.3, id = floor(g); float4 h = hash4(id + j * 43); float l = level((uint)(h.x * 24)); float2 v = frac(g) - .5 - (h.yz - .5) * .24; v.y += .05 * sin(t * 1.4 + h.w * 9) - .06 * hit.x * step(.5, h.x); v = turn(v, .16 * sin(t * .8 + h.z * 9)); float2 sq0 = float2(1 + .10 * l, 1 - .06 * l); v /= sq0; float hem = .22 + .030 * sin(v.x * 38 + t * 4 + h.x * 9), wd = .17 + .035 * smoothstep(.0, .22, v.y); float d = v.y < 0 ? length(v * float2(1, .92)) - .17 : max(abs(v.x + .02 * sin(v.y * 12 - t * 3)) - wd, v.y - hem); float on = step(.24, h.w); float2 arm = float2(abs(v.x) - .19, v.y - .045 + .03 * sin(t * 2 + h.x * 9)); d = min(d, oval(turn(arm, -.5), float2(.065, .032))); float a = 1 / S; float3 b = lerp(PALE, h.y < .5 ? MAIN : SPARK, .10 + .16 * (2 - j)); float3 was = col; inked(col, b, d * a, .013 * (.6 + .4 * a)); col = lerp(col, lerp(b, SECOND, .35), fl(max(d + .004, -(length(v * float2(1, .75) + float2(.05, .02)) - .19)) * a, w)); float2 e = float2(abs(v.x - .01) - .062, v.y + .035); col = lerp(col, INK, fl(oval(e, float2(.026, .040)) * a, w)); col = lerp(col, PALE, fl((length(e - float2(-.006, -.014)) - .010) * a, w)); col = lerp(col, INK, fl(oval(v - float2(.01, .040), float2(.022 + .012 * l, .010 + .040 * l)) * a, w)); col = lerp(col, MAIN, fl((length(float2(abs(v.x - .01) - .105, v.y - .015)) - .020) * a, w) * .75); col = lerp(was, col, on); }
    return whole(q, col, q.p.x * .15 + q.p.y * .1);
}
// A hill with crooked stones under a moon that is too large, and hands that want out.
float4 graves(At q)
{
    float t = q.t, w = px(); float2 p = boil(q.p, .005); float3 col = lerp(lerp(GROUND, SECOND, .75), lerp(MAIN, SECOND, .35), saturate(p.y * .6 + .55)); float2 m = p - float2(-.25, -.10); inked(col, lerp(PALE, SPARK, .22), length(m) - .62 - .03 * low.x, .0); float2 cr = m * 3.4; float4 ch = hash4(floor(cr)); col = lerp(col, lerp(PALE, MAIN, .35), fl((length(frac(cr) - .5 - (ch.xy - .5) * .4) - .10 - .16 * ch.z) / 3.4, w) * step(.45, ch.w) * fl(length(m) - .55, .05)); float cl = fbm(float2(p.x * 1.1 - t * .10, p.y * 5)); col = lerp(col, lerp(SECOND, GROUND, .4), smoothstep(.56, .58, cl) * .85);
    [unroll] for (int k = 0; k < 3; k++) { float hy = .22 + .27 * k - .16 * cos(p.x * (.9 + .3 * k) + k * 2.2) - .02 * sin(p.x * 7 + k), N = 2.4 - .45 * k, x = p.x * N + k * 2.7 + t * .03 * (k + 1), i = floor(x); float4 h = hash4(float2(i, k + 63)); float l = level((uint)(h.x * 24)); float X = (i + .5 - k * 2.7 - t * .03 * (k + 1)) / N, base = .22 + .27 * k - .16 * cos(X * (.9 + .3 * k) + k * 2.2), Z = .30 + .07 * k; float2 v = turn(p - float2(X, base + .04), (h.y - .5) * .5) / Z; float3 st = lerp(lerp(SECOND, PALE, .35), MAIN, .12 + .2 * h.z); float d; if (h.w < .5) d = max(abs(v.x) - .30, max(v.y, min(-(v.y + .55), 9) - 0)), d = v.y < -.55 ? length(v + float2(0, .55)) - .30 : max(abs(v.x) - .30, v.y - .2); else d = min(max(abs(v.x) - .085, abs(v.y + .35) - .55), max(abs(v.x) - .32, abs(v.y + .55) - .085)); inked(col, st, d * Z, .013); col = lerp(col, lerp(st, INK, .45), fl(max(d + .02, .10 - v.x) * Z, w) * .8); col = lerp(col, INK, fl(max(min(abs(v.y + .52), abs(v.y + .38)) - .016, abs(v.x) - .16) * Z, w) * step(h.w, .5));
        float2 u = p - float2(X + .5 / N, base + .16 - (.20 * l + .10 * hit.x)); u.x += .02 * sin(t * 3 + i); u /= Z; float hd = max(abs(u.x) - .070, -u.y); hd = min(hd, oval(u, float2(.13, .12))); [unroll] for (int f = 0; f < 4; f++) hd = min(hd, seg(u, float2(-.08 + .053 * f, -.05), float2(-.14 + .093 * f, -.27 + .05 * abs(f - 1.5) + .05 * sin(t * 4 + f + i))) - .034); hd = min(hd, seg(u, float2(.08, .02), float2(.20, -.09)) - .034); inked(col, lerp(SPARK, MAIN, .3), hd * Z + step(h.z, .55) * 9, .011);
        float gr = hy + .035 * (abs(frac(p.x * 23 + k * .4) - .5) * 2) * (.5 + low.y) - p.y; col = lerp(col, INK, fl(gr - .012, w)); col = lerp(col, lerp(lerp(MAIN, SECOND, .55 + .12 * k), GROUND, .12 + .16 * k), fl(gr, w)); }
    [unroll] for (int j = 0; j < 2; j++) { float2 g = p * (2.2 + j) + float2(-t * .35, .2 * sin(t + p.x * 3) + j * 3); float4 h = hash4(floor(g) + j * 31); float2 v = (frac(g) - .5 - (h.xy - .5) * .4) * 7; float2 e = float2(abs(v.x), v.y - .25 * abs(v.x) * sin(t * 9 + h.z * 9)); float d = max(oval(e, float2(1, .28)), -(length(e - float2(.55, .30)) - .30)); col = lerp(col, INK, fl(d / 7 / (2.2 + j), w) * step(.66, h.w) * step(p.y, .1)); } return whole(q, col, p.y * .2 + p.x * .05);
}
// Masks that laugh, masks that weep, and they change with the beat.
float4 masks(At q)
{
    float t = q.t; float3 col = paper(q, lerp(SECOND, GROUND, .3), lerp(SECOND, MAIN, .4)); { float a = atan2(q.p.y, q.p.x) / TAU * 14 - t * .1; col = lerp(col, lerp(MAIN, SPARK, .4), step(.5, frac(a)) * .4); } [unroll] for (int j = 0; j < 2; j++) { float S = j ? 1.18 : 2.05; float2 g = boil(q.p, .006) * S + float2(t * (j ? -.13 : .10), j * .5 + .5); g.x += .5 * fmod(abs(floor(g.y)), 2); float2 id = floor(g), v = frac(g) - .5; float4 h = hash4(id + j * 17); float l = level((uint)(h.x * 24)), a = 1 / S; v = turn(v, (h.y - .5) * .6 + .10 * sin(t * 1.1 + h.z * 9)) / (1.0 + .10 * l + .05 * hit.x); bool glad = frac(h.w + floor(hit.w / 4) * .37) < .55; float3 b = h.z < .40 ? PALE : h.z < .70 ? SPARK : MAIN; float2 e = float2(abs(v.x), v.y); float d = v.y < 0 ? max(abs(v.x) - .30, -v.y - .26 - .05 * cos(v.x * 9)) : oval(v, float2(.30, .40)); inked(col, b, (d - .015) * a, .018); col = lerp(col, lerp(b, SECOND, .45), fl(max(d, .10 - v.x) * a, px()) * .55);
        float2 ey = e - float2(.135, -.085); float cv = glad ? .55 : -.45; float el = max(abs(ey.y + cv * (ey.x * ey.x * 9 - .035)) - .040 * saturate(1.1 - sq(ey.x / .085)), abs(ey.x) - .085); col = lerp(col, INK, fl((el - .008) * a, px())); float br = max(abs(ey.y + .085 + (glad ? 1 : -1) * ey.x * .45) - .016, abs(ey.x) - .085); col = lerp(col, INK, fl(br * a, px())); float2 mo = v - float2(0, .16); float bow = (glad ? 1 : -1) * mo.x * mo.x * 3.6 - (glad ? .05 : -.05), op = .030 + .085 * l; float md = max(abs(mo.y + bow) - op * saturate(1.05 - sq(mo.x / .20)), abs(mo.x) - .20); col = lerp(col, INK, fl((md - .012) * a, px())); col = lerp(col, lerp(MAIN, SPARK, .2) * (h.z >= .70 ? .55 : 1), fl(md * a, px())); col = lerp(col, PALE, fl(max(md, abs(mo.y + bow + op * .7) - op * .35) * a, px()) * step(.12, abs(frac(mo.x * 17) - .5))); col = lerp(col, MAIN, fl((length(e - float2(.215, .07)) - .040) * a, px()) * step(h.z, .7)); if (!glad) { float tr = length((v - float2(-.135, .02 + .20 * frac(t * .4 + h.x))) * float2(1.6, 1)) - .028; inked(col, lerp(MAIN, PALE, .5), tr * a, .006); } } return whole(q, col, q.p.x * .12 + q.p.y * .12);
}
// The mountain has had enough.
float4 eruption(At q)
{
    float t = q.t * 1.1, w = px(); float2 p = boil(q.p, .005); float2 c = float2(0, .12); float3 col = lerp(lerp(MAIN, SPARK, .25), lerp(SECOND, GROUND, .5), saturate(.55 - p.y * .55)); float2 v = p - c; float a = atan2(v.x, -v.y), r = length(v); float ry = abs(frac(a / TAU * 22 + .02 * sin(t)) - .5) * 2; col = lerp(col, lerp(MAIN, SPARK, .6), fl((ry - .5) * r * .14, w) * .40 * smoothstep(.1, .5, r)); [unroll] for (int k = 0; k < 9; k++) { float4 h = hash4(float2(k, 47)); float up = frac(t * .10 + h.x), R = .16 + .42 * up; float2 u = p - c - float2((h.y - .5) * (.5 + 2.6 * up), -.25 - 1.05 * up); float an = atan2(u.y, u.x); float d = length(u) - R - .035 * abs(sin(an * 4 + h.z * 9 + t * .5)); float3 sm = lerp(lerp(SECOND, GROUND, .55), MAIN, .30 * (1 - up)); inked(col, sm, d, .012); col = lerp(col, lerp(sm, SPARK, .55), fl(max(d + .02, .02 + .05 - (length(u - float2(0, R * .35)) - R * .72) - .07 + 0), w) * (1 - up) * .55); }
    [unroll] for (int j = 0; j < 16; j++) { float4 h = hash4(float2(j, 13 + floor(t * .5 + j * .37) )); float age = frac(t * .5 + j * .37), l = band((uint)j % 5); float2 at_ = c + float2((h.x - .5) * 3.4 * age, -.05 - (1.9 + .9 * h.y + .3 * l) * age + 2.5 * age * age); float2 u = turn(p - at_, age * 9 * (h.z - .5)); float S = .030 + .055 * h.w; float d = max(max(abs(u.x), abs(u.y)), abs(u.x + u.y) * .75) - S; float2 dv = normalize(float2((h.x - .5) * 3.4, -(1.9 + .9 * h.y) + 5.0 * age)); float2 tr = p - at_; float al = -dot(tr, dv), of_ = abs(dot(tr, float2(-dv.y, dv.x))); float tl = max(of_ - S * .8 * saturate(1 - al / .34), max(-al, al - .34)); inked(col, SPARK, tl, .007); inked(col, lerp(INK, MAIN, .35), d, .008); }
    float foun = abs(v.x + .02 * sin(v.y * 20 + t * 9)) - (.055 + .07 * low.x + .05 * hit.x) * (1 + 1.4 * saturate(-v.y)); foun = max(foun, max(-v.y - .55 - .55 * low.x - .25 * hit.x, v.y)); foun += .03 * (noise(float2(v.x * 14, v.y * 9 + t * 7)) - .5) * 2; inked(col, SPARK, foun, .012); col = lerp(col, PALE, fl(foun + .045, w)); float side = .17 + 1.05 * pow(saturate(v.y * 1.15), .82) + .025 * noise(v * 14), mt = max(abs(v.x) - side, -v.y - .02 * sin(v.x * 30)); inked(col, lerp(GROUND, SECOND, .55), mt, .014); col = lerp(col, lerp(GROUND, SECOND, .95), fl(max(mt, v.x + .05 * sin(v.y * 17)), w)); [unroll] for (int n = 0; n < 5; n++) { float X = (n - 2) * (.055 + .42 * saturate(v.y)) + .05 * sin(v.y * 11 + n * 2) * saturate(v.y * 4), lng = .30 + .55 * level((uint)(n * 5 + 1)); float rv = max(abs(v.x - X) - .026 - .02 * band((uint)n) * (.5 + .5 * sin(v.y * 22 - t * 5)), max(-v.y - .01, v.y - lng)); inked(col, lerp(MAIN, SPARK, .45), rv, .010); col = lerp(col, PALE, fl(rv + .018, w)); } return whole(q, col, r * .25);
}
// Do not look into the middle.
float4 hypno(At q)
{
    float t = q.t, w = px(); float2 p = boil(q.p, .006); float r = length(p) + 1e-4, a = atan2(p.y, p.x) / TAU, wob = .05 * sin(a * TAU * 5 + t) + .06 * hit.x * sin(r * 9 - t * 6), s = a * 2 + pow(r, .62) * 3.6 * (1 + wob * .4) - t * .55, f = frac(s), k = floor(s); float e = (2.3 / pow(r, .38) + .4 / r) * w; float3 A = lerp(MAIN, SPARK, .5 + .5 * sin(r * 3 - t * .7)), col = lerp(PALE, A, .10); float d = abs(f - .5) - .25 - .05 * (level((uint)(saturate(r * .6) * 23)) - .4); col = lerp(col, INK, smoothstep(e, -e, d)); float d2 = abs(f - .5) - .12; col = lerp(col, A, smoothstep(e, -e, d2)); float dots = length(float2((frac(a * 36 + r * 5) - .5) * r * TAU / 36, (f - .0 < .5 ? f : f - 1) / (2.3 / pow(r, .38)))) - .018 - .012 * low.z; col = lerp(col, lerp(SECOND, MAIN, .4), fl(dots, w) * smoothstep(.35, .5, r)); 
    float R = .235 + .05 * low.x + .06 * hit.x; float lid = R * 1.55, ey = max(length(p - float2(0, lid * .62)) - lid * 1.14, length(p + float2(0, lid * .62)) - lid * 1.14); inked(col, PALE, ey, .020); float in2 = fl(ey, w); float2 lk = p - .05 * float2(sin(t * .9), cos(t * .7)); float ir = length(lk) - R * .60; col = lerp(col, INK, fl(ir - .012, w) * in2); float iris = abs(frac(atan2(lk.y, lk.x) / TAU * 18) - .5); col = lerp(col, lerp(SPARK, MAIN, smoothstep(.15, .3, iris)), fl(ir, w) * in2); col = lerp(col, INK, fl(length(lk) - R * (.22 + .16 * hit.x), w) * in2); col = lerp(col, PALE, fl(length(lk + R * float2(.18, .2)) - R * .10, w) * in2); float ls = abs(frac(atan2(p.y, p.x) / TAU * 28) - .5) * TAU * r / 28; col = lerp(col, INK, fl(max(ls - .008, max(-ey + .01, ey - .10)), w)); return whole(q, col, r * .35 - t * .06 + k * .1);
}
// Something large lives under the edge of the picture.
float4 tentacles(At q)
{
    float t = q.t, w = px(); float3 col = lerp(lerp(MAIN, PALE, .30), lerp(SECOND, MAIN, .3), saturate(length(q.p) * .62)); { float2 g = q.p * float2(3, 3) + float2(0, t * .4); float4 r = hash4(floor(g)); float d = abs(length(frac(g) - .5 - (r.xy - .5) * .5) - .08 - .10 * r.w) - .012; col = lerp(col, PALE, fl(d / 3, w) * step(.55, r.z) * .7); float ry = abs(frac(length(q.p) * 4 - t * .25) - .5); col = lerp(col, lerp(col, PALE, .3), smoothstep(.2, .17, ry) * .5); }
    [loop] for (int k = 0; k < 10; k++) { float4 h = hash4(float2(k, 67)); float l = level((uint)(h.x * 24)), side = k * .628 + .3 * h.y; float2 out_ = float2(sin(side), cos(side)); float2 base = out_ * float2(view.z + .12, 1.14); float2 v = turn(q.p - base, atan2(out_.x, out_.y)); float y = -v.y, L = (.85 + .45 * h.z) * (.80 + .32 * l + .12 * hit.x), u = saturate(y / L); float X = .16 * sin(y * 4.2 - t * (1.1 + .5 * h.w) + k) * (.2 + u * 1.3) + .30 * sin(t * .5 + k * 2) * u * u + (k & 1 ? .25 : -.25) * u * u * u; float wd = .135 * pow(1 - u, .75) + .010, x = v.x - X, d = max((abs(x) - wd) * .82, y - L); d = max(d, -y - .3); float3 b = k % 3 == 0 ? SPARK : k % 3 == 1 ? lerp(MAIN, SECOND, .55) : lerp(SECOND, MAIN, .2); col *= 1 - .3 * fl(d - .035, .04); inked(col, b, d, .014); col = lerp(col, lerp(b, INK, .40), fl(max(d + .004, wd * .35 - x * (k & 1 ? 1 : -1)), w) * .8); float yy = y * 11, ci = frac(yy) - .5, sz = wd * .36; float2 su = float2(x + wd * .42 * (k & 1 ? -1 : 1) * -1, ci / 11); su.x = x * (k & 1 ? 1 : -1) - wd * .50; float sd = length(su) - min(sz, .040); col = lerp(col, INK, fl(max(sd - .006, d + .002), w)); col = lerp(col, PALE, fl(max(sd, d + .004), w)); col = lerp(col, lerp(b, INK, .35), fl(max(length(su) - min(sz, .040) * .45, d + .006), w)); }
    return whole(q, col, length(q.p) * .25);
}
// Bang.
float4 boom(At q)
{
    float t = q.t, w = px(); float3 col = lerp(SPARK, PALE, .12); { float a = atan2(q.p.y, q.p.x) / TAU * 18 + t * .12; col = lerp(col, MAIN, fl((abs(frac(a) - .5) - .25) * length(q.p) * .34, w)); float2 g = turn(q.p, .5) * 22; col = lerp(col, lerp(col, SECOND, .6), fl((length(frac(g) - .5) - .12 - .26 * saturate(length(q.p) * .55)) / 22, w)); }
    [loop] for (int k = 0; k < 6; k++) { float n = hit.w - (5 - k); float4 h = hash4(float2(fmod(n + 4096, 4096), 53)), h2 = hash4(float2(fmod(n + 4096, 4096), 54)); float age = 5 - k; float grow = age < .5 ? .62 + .55 * hit.x : .95 - .10 * age; float2 c = (h.xy - .5) * float2(2.9, 1.5); if (age < .5) c *= .6; float2 v = turn(q.p - c, (h.z - .5) * .8); float S = (.40 + .22 * h.w) * grow * (age < .5 ? 1.25 : 1); float a = atan2(v.y, v.x), r = length(v); float N = 9 + floor(h2.x * 5), z = abs(frac(a / TAU * N) - .5) * 2, sp = lerp(.62, 1.10 + .25 * sin(floor(a / TAU * N + .5) * 7 + h2.y * 9), z); float d = (r - S * sp) * .62; float3 A = h2.z < .4 ? MAIN : h2.z < .7 ? SECOND : SPARK; inked(col, A, d, .024); float d2 = (r - S * sp * .74) * .62; inked(col, h2.z < .4 ? SPARK : PALE, d2, .010); float d3 = (r - S * sp * .47) * .62; inked(col, h2.z < .7 ? PALE : MAIN, d3, .010); [unroll] for (int j = 0; j < 5; j++) { float b = (j + h2.w) * 1.2566; float2 u = v - S * (1.28 + .30 * (1 - hit.x) * (age < .5)) * float2(cos(b), sin(b)); float dd = age < .5 ? star(turn(u, b * 3), S * .16) : length(u) - S * .055; inked(col, PALE, dd, .010); } }
    col = lerp(col, PALE, .28 * hit.y); return whole(q, col, length(q.p) * .25);
}
// One heart, as large as the screen, and it does what the bass does.
float heart_(float2 p) { float2 e = float2(abs(p.x), -p.y + .28); return e.y + e.x > 1.0 ? length(e - float2(.25, .75)) - .35355 : min(length(e - float2(0, 1)), length(e - .5 * max(e.x + e.y, 0))) * (e.x > e.y ? 1 : -1); }
float4 hearts(At q)
{
    float t = q.t, w = px(); float2 p = boil(q.p, .007); float3 col = lerp(PALE, MAIN, .12); float d = heart_(p * .62 - float2(0, -.10)) / .62; float bt = low.x * .10 + hit.x * .10; float k = floor((d - bt) * 5.2 - t * .42), f = frac((d - bt) * 5.2 - t * .42), m = fmod(k + 400, 4); col = m < 1 ? MAIN : m < 2 ? lerp(PALE, MAIN, .08) : m < 3 ? SPARK : lerp(SECOND, MAIN, .25); col *= .86 + .32 * level((uint)(clamp(k + t * .42, 0, 11) * 2)); float e = 5.2 * w; col = lerp(col, INK, smoothstep(.055 + e, .055, min(f, 1 - f))); { float2 g = p * 9; float2 u = frac(g) - .5; col = lerp(col, lerp(col, PALE, .55), fl((length(u) - .13) / 9, w) * step(m, .5)); }
    float S = .52 * (1 + .16 * low.x + .16 * hit.x); float2 v = (p - float2(0, -.02)) / S; float sq0 = 1 + .06 * sin(t * 2.1); v *= float2(sq0, 1 / sq0); float h = (heart_(v * .80 - float2(0, -.06)) / .80 - .06) * S; inked(col, lerp(MAIN, SPARK, .10), h, .026); col = lerp(col, lerp(MAIN, INK, .38), fl(max(h + .02, (.30 - length(v - float2(.25, -.45))) * -1 * S > 0 ? h + .02 : 9), w) * step(length(v - float2(-.15, -.20)) - .62, 0) * 0); col = lerp(col, lerp(MAIN, SECOND, .65), fl(max(h + .022, (.86 - length(v + float2(.22, .30))) * S), w) * .85); col = lerp(col, PALE, fl(oval(turn(v - float2(-.42, -.50), -.7), float2(.17, .085)) * S, w)); col = lerp(col, PALE, fl((length(v - float2(-.60, -.26)) - .05) * S, w));
    [unroll] for (int j = 0; j < 4; j++) { float X = (j - 1.5) * .23, lg = .10 + .42 * level((uint)(j * 5 + 3)) + .06 * hit.x, y0 = .50 - abs(X) * .95; float2 u = float2(v.x - X, v.y - y0); float dr = max(abs(u.x) - .042, max(-u.y, u.y - lg)); dr = min(dr, length(u - float2(0, lg)) - .060); inked(col, lerp(MAIN, SPARK, .10), max(dr * S, -h - .01), .014); } { float2 c = v - float2(.06, -.05); float cr = abs(c.x + .09 * (abs(frac(c.y * 2.6 + .2) - .5) * 4 - 1)) - .016 - .030 * hit.x; col = lerp(col, INK, fl(max(cr, abs(c.y) - .42) * S, w)); } return whole(q, col, d * .35 - t * .05);
}
// They have come for the cows.
float4 saucers(At q)
{
    float t = q.t, w = px(); float2 p = boil(q.p, .004); float3 col = lerp(lerp(GROUND, SECOND, .60), lerp(SECOND, MAIN, .65), saturate(p.y * .6 + .5)); { float2 g = p * 5; float4 r = hash4(floor(g) + 4); float2 u = frac(g) - .5 - (r.xy - .5) * .6; col = lerp(col, PALE, fl((r.w < .4 ? star(u, .09) : length(u) - .025) / 5, w) * step(.55, r.z) * step(p.y, .5)); float2 m = p - float2(-1.05, -.58); inked(col, lerp(PALE, SPARK, .4), length(m) - .19, .010); float2 b = turn(m, .4); inked(col, lerp(SPARK, MAIN, .3), max(abs(length(b * float2(1, 3.6)) - .33) - .035, (b.y > 0 ? 0 : -(length(m) - .20))), .007); }
    float hy = .64 - .13 * cos(p.x * 1.3 + .5) - .03 * sin(p.x * 4); [unroll] for (int k = 0; k < 4; k++) { float4 h = hash4(float2(k, 37)); float l = level((uint)(k * 5 + 2)), S = k == 0 ? .40 : .15 + .09 * h.x; float2 c = k == 0 ? float2(.18 + .30 * sin(t * .31), -.30 + .05 * sin(t * .8)) : float2(sin(t * (.23 + .1 * h.y) + h.z * 9) * 1.4, -.52 + .40 * h.w + .07 * sin(t * .9 + k)); c.y -= .03 * hit.x; float2 v = turn(p - c, .16 * sin(t * .7 + k * 2)) / S; float bw = .30 + .42 * saturate(v.y * .5), beam = max(abs(v.x) - bw * (1 + .20 * l) - .03, max(.10 - v.y, (p.y - hy - .10) / S)); float str = step(.5, frac(v.y * 2.4 - t * 1.4)); float on = k == 0 ? 1 : step(.45, l); col = lerp(col, lerp(col, lerp(SPARK, PALE, .45), .50 + .22 * str + .15 * hit.x), fl(beam * S, w) * on); if (k == 0) { float2 u = (p - c - float2(.02 * sin(t * 2), .30 + .36 * (hy - c.y - .3) * (1 + sin(t * .5)))) ; u = turn(u, .9 * sin(t * .7)) / .115; u.x *= -1; float cow = oval(u, float2(.80, .46)); cow = min(cow, oval(u - float2(.92, -.30), float2(.34, .26))); [unroll] for (int j = 0; j < 4; j++) { float X = (j < 2 ? -.52 : .48) + (j & 1 ? .16 : 0); cow = min(cow, seg(u, float2(X, .3), float2(X + .10 * sin(t * 4 + j * 2), .86)) - .085); } cow = min(cow, seg(u, float2(-.78, -.1), float2(-1.10, .25 + .1 * sin(t * 5))) - .04); inked(col, PALE, cow * .115, .009); float sp = min(length(u - float2(-.25, -.12)) - .20, min(length(u - float2(.32, .10)) - .17, length(u - float2(-.55, .20)) - .11)); col = lerp(col, INK, fl(max(sp, cow + .02) * .115, w)); col = lerp(col, INK, fl((length(u - float2(.98, -.36)) - .055) * .115, w)); col = lerp(col, MAIN, fl(max(length(u - float2(1.18, -.24)) - .16, cow + .02) * .115, w)); }
        float dome = max(length(v - float2(0, -.08)) - .46, v.y + .08); inked(col, lerp(PALE, MAIN, .30), dome * S, .012); col = lerp(col, PALE, fl(oval(turn(v - float2(-.18, -.32), -.6), float2(.12, .05)) * S, w)); float2 al = v - float2(0, -.17); inked(col, lerp(SPARK, SECOND, .25), max(oval(al, float2(.17, .20)), v.y + .08) * S, .007); col = lerp(col, INK, fl(oval(turn(float2(abs(al.x) - .07, al.y + .02), .6), float2(.055, .035)) * S, w)); float hull = oval(v, float2(1, .24)); inked(col, lerp(MAIN, SECOND, .15), hull * S, .014); col = lerp(col, lerp(MAIN, INK, .45), fl(max(hull + .015, .05 - v.y) * S, w)); float X = v.x * 3.4 + t * .8, i = floor(X); float lt = length(float2((frac(X) - .5) / 3.4, v.y - .01)) - .062; float on2 = level((uint)(frac(i * .37) * 24)); inked(col, lerp(SECOND, lerp(SPARK, PALE, .4), saturate(on2 * 1.5 + .3 * hit.x)), max(lt, hull + .06) * S, .006); }
    float gr = hy + .030 * (abs(frac(p.x * 26) - .5) * 2) * (.6 + .7 * low.y) - p.y; col = lerp(col, INK, fl(gr - .014, w)); col = lerp(col, lerp(lerp(MAIN, SPARK, .2), SECOND, saturate((p.y - hy) * 2.4)), fl(gr, w)); float fx = abs(frac(p.x * 3.1 + .2) - .5) / 3.1, fen = min(max(fx - .014, abs(p.y - hy - .02) - .09), abs(abs(p.y - hy - .015 - .012 * sin(p.x * 9)) - .035) - .008); inked(col, lerp(PALE, MAIN, .35), fen, .007); return whole(q, col, p.x * .1 + p.y * .15);
}
// ---- More that burns, turns and drives ----
float3 night(At q, float x) { return lerp(lerp(SECOND, MAIN, .35), GROUND, saturate(x)) * (.72 + .38 * low.x); }
float gear(float2 v, float R, float n, float by) { float a = atan2(v.y, v.x) + by, r = length(v), t = abs(frac(a / TAU * n) - .5) * 2; return r - R - .11 * R * smoothstep(.36, .64, t) * 1.0; }
// A rear wheel that spins on the spot until nothing but smoke is left.
float4 burnout(At q)
{
    float t = q.t, w = px(); float2 p = q.p, c = float2(-.42, .16); float3 col = night(q, .2 + .4 * length(p - float2(.8, -.2))); col += lerp(MAIN, SPARK, .4) * exp(-sq((p.y - .62) * 2.2)) * .30; float y0 = c.y + .60; float3 gr = lerp(SECOND, GROUND, .55) * (.6 + .5 * noise(float2(p.x * 12 / max(p.y - y0 + .25, .1), 40 * (p.y - y0)))); col = lerp(col, gr, fl(y0 - p.y, w)); col += SPARK * step(y0, p.y) * exp(-abs(p.x - c.x) * 1.3) * (.18 + .55 * hit.x) * exp(-(p.y - y0) * 5);
    float2 v = p - c; v.y += .008 * sin(time.y * 43); float R = .60, r = length(v), a = atan2(v.y, v.x), spin = a - t * 7; float d = r - R; col = lerp(col, INK, fl(d, w)); float tread = step(.5, frac(spin / TAU * 46 + .4 * step(.955, r / R))); col = lerp(col, lerp(INK, SECOND, .55), fl(max(d + .008, .53 - r), w) * tread * .8); col = lerp(col, lerp(PALE, SPARK, .4), ln_(r - .47, .009, w) * (.55 + .5 * step(.35, frac(spin / TAU * 3)))); float rim0 = r - .415; col = lerp(col, lerp(SECOND, PALE, .30 + .40 * saturate(-v.y / r * .5 + .5)), fl(rim0, w)); col = lerp(col, INK, fl(r - .375, w)); { float id; float blur_ = .35; float2 s = spoke(v, 7, -t * 7 / TAU * 7, id); float sp = max(abs(s.x) - .030 - .055 * (1 - s.y / .38), r - .378); col = lerp(col, lerp(MAIN, PALE, .30 + .45 * saturate(.5 - v.y)), fl(sp, w)); sp = max(abs(s.x + .01) - .008, r - .36); col = lerp(col, PALE, fl(sp, w) * .7); float disc = max(r - .25, .10 - r); col += SPARK * fl(disc, w) * (.25 + 1.0 * low.x) * (1 - fl(max(abs(s.x) - .05, r - .38), w)); } col = lerp(col, SPARK, fl(r - .075, w)); col = lerp(col, PALE, fl(r - .035, w)); float ar = max(abs(length(v - float2(0, -.02)) - .72) - .035, v.y - .30); col = lerp(col, lerp(MAIN, SECOND, .3), fl(max(-(length(v - float2(0, -.02)) - .70), max(v.y - .22, -v.y - .98 + .10 * sin(v.x * 1.4 + 1))), w)); col = lerp(col, lerp(PALE, MAIN, .25), fl(ar, w));
    // Smoke, lit from the wheel.
    [unroll] for (int k = 0; k < 13; k++) { float4 h = hash4(float2(k, 91)); float age = frac(t * (.20 + .12 * h.x) + h.y); float2 at_ = c + float2(.30 + 2.6 * age * (.55 + .5 * h.z) * (k < 10 ? 1 : -.55), .56 - (1.05 * h.w + .12) * age * age - .05); float S = .10 + .62 * age; float2 u = p - at_; [branch] if (dot(u, u) > 3.1 * S * S) continue; float n = fbm(u * 2.6 / S * .45 + h.xy * 9 + float2(-t * .8, t * .3)); float m = saturate(1.05 - length(u) / S + (n - .5) * 1.5); m = smoothstep(.05, .75, m) * saturate(1.15 - age) * saturate(age * 9); float lit = saturate(.55 + (n - .5) * 1.6 - u.y / S * .5); col = lerp(col, lerp(lerp(SECOND, MAIN, .55), lerp(PALE, SPARK, .25), lit) * (.72 + .40 * low.x), m * .62); }
    [unroll] for (int j = 0; j < 22; j++) { float4 h = hash4(float2(j, 17)); float age = frac(time.y * (.9 + .7 * h.x) + h.y); float2 vel = float2(1.2 + 2.2 * h.z, -.35 - 1.3 * h.w), at_ = c + float2(.10, .58) + vel * age + float2(0, 1.5 * age * age); float2 dv = normalize(vel + float2(0, 3 * age)), u = p - at_; float al = dot(u, dv), of_ = abs(dot(u, float2(-dv.y, dv.x))); col += lerp(PALE, SPARK, age) * exp(-of_ * 150) * step(-.09, al) * step(al, 0) * (1 - age) * (.25 + 1.6 * hit.x); }
    return whole(q, col, p.x * .2 + t * .03);
}
// Bottles under pressure, and what is in them.
float4 bottles(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float3 col = night(q, .10 + .45 * length(p)); { float s = p.x * .8 + p.y; col += MAIN * smoothstep(.30, .0, abs(frac(s * 1.4 - t * .1) - .5)) * .22; } [unroll] for (int k = 0; k < 2; k++) { float N = k ? 1.75 : 2.6, x = p.x * N + t * (k ? .12 : -.06) * N * .4 + k * .5, i = floor(x); float4 h = hash4(float2(i, k + 83)); float l = level((uint)(h.x * 24)), S = k ? .92 : .62; float2 v = float2((frac(x) - .5) / N, p.y - (k ? .06 : -.02) + .02 * hit.x * l) / S; v = turn(v, .05 * sin(t * .5 + h.y * 9)); float bod = length(max(abs(v - float2(0, .18)) - float2(.13, .50), 0)) - .10; float neck = max(abs(v.x) - .055, abs(v.y + .50) - .12), valve = max(abs(v.x) - .10, abs(v.y + .66) - .055), kn = max(abs(v.x) - .15, abs(v.y + .77) - .028), noz = max(abs(v.y + .66) - .022, abs(v.x - .15) - .06); float d = min(min(bod, neck), min(min(valve, kn), noz)); float shade_ = sqrt(saturate(1 - sq(v.x / .235))); float3 paint = h.z < .5 ? MAIN : lerp(SECOND, MAIN, .45); float3 b = paint * (.30 + .75 * shade_) + PALE * exp(-sq((v.x + .12) * 22)) * .60 + SPARK * exp(-sq((v.x - .20) * 30)) * .35; bool metal = v.y < -.40; if (metal) b = lerp(SECOND, PALE, .15 + .70 * saturate(.5 + .5 * sin(v.x * 30 + 1)));
        // A window, in which the gas boils.
        float win = length(max(abs(v - float2(0, .16)) - float2(.055, .34), 0)) - .06; float2 g = float2(v.x * 5, v.y * 3.2); float gas = fbm(g + float2(.4 * sin(t + v.y * 5), t * (.7 + l)) + h.xy * 7), fill_ = .50 - .95 * (.25 + .7 * l) ; float3 in2 = lerp(GROUND, SECOND, .5) + lerp(MAIN, SPARK, gas) * smoothstep(.25, .75, gas) * (.8 + .9 * l + .7 * hit.x) * smoothstep(-.02, .10, v.y - fill_ + .05 * sin(v.x * 20 + t * 3)); in2 += PALE * pow(gas, 5) * 2.2 * (.4 + l); { float2 b2 = float2(v.x * 13, v.y * 9 + t * 1.6); float4 r = hash4(floor(b2) + i); in2 += PALE * fl(abs(length(frac(b2) - .5) - .18 * r.x) - .03, w * 9) * step(.6, r.y) * .6; } in2 += PALE * exp(-sq((v.x + .06) * 40)) * .35; b = lerp(b, lerp(SECOND, PALE, .6), fl((win - .016) * S, w)); b = lerp(b, in2, fl(win * S, w)); float bandr = abs(v.y + .30) - .020; if (!metal) b = lerp(b, SPARK * (.4 + .8 * shade_), fl(max(bandr, -win) * S, w)); col = lerp(col, lerp(b, col, k ? 0 : .35), fl(d * S, w)); col += lerp(MAIN, SPARK, .4) * exp(-max(d, 0) * 9) * (.08 + .30 * l) * (1 - fl(d * S, w));
        float2 j = v - float2(.20, -.66); float jet = exp(-sq(j.y / (.012 + .16 * max(j.x, 0)))) * step(0, j.x) * exp(-j.x * (6 - 3 * hit.x)); col += lerp(PALE, SPARK, .3) * jet * (.10 + 1.1 * hit.x * step(.4, h.w)) * (.6 + .7 * noise(float2(j.x * 9 - t * 9, j.y * 22))); }
    float f = fbm(p * float2(1.4, 2.6) + float2(-t * .3, t * .05)); col += lerp(PALE, MAIN, .4) * smoothstep(.45, .85, f) * smoothstep(.1, 1.1, p.y) * (.35 + .4 * low.x); return whole(q, col, p.x * .18);
}
// The tree of lamps before the start: with every beat one lower, and then it goes.
float4 staging(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float n = fmod(hit.w, 4), go = step(2.5, n) * (.35 + .65 * hit.x); float hz = -.06; float3 col = lerp(night(q, .25 + abs(p.y - hz) * .7), lerp(SPARK, PALE, .3), exp(-abs(p.y - hz) * 7) * (.30 + .25 * low.x)); col = lerp(col, lerp(GROUND, SECOND, .35) * .7, fl(hz - p.y, w)); float z = 1 / max(p.y - hz, .012); [branch] if (p.y > hz) { float X = p.x * z * .5, st = frac(z * .55 + t * (1.4 + 1.6 * go)); col = lerp(col, lerp(PALE, SPARK, .25), fl(abs(abs(X) - .92) - .020, w * z * .5) * saturate(1.3 - z * .035)); col = lerp(col, PALE, fl(abs(X) - .016, w * z * .5) * step(.45, st) * saturate(1.2 - z * .05)); float rub = exp(-sq((abs(X) - .32) * 7)) + exp(-sq((abs(X) - .60) * 7)); col *= 1 - .45 * rub * noise(float2(X * 14, z * .4 + t * 2)); col += lerp(n < 2.5 ? SPARK : PALE, MAIN, .4) * exp(-abs(p.x) * 2.2) * (.10 + .5 * hit.x) * noise(float2(X * 5, z * 3 + t * 5)); }
    { float2 e = float2(abs(p.x), hz - p.y); float s = streaks(p - float2(0, hz), 0, t * (.18 + .5 * go), 40); col += lerp(SPARK, PALE, .4) * s * (.25 + .9 * go); float st = max(-(e.x - .75 - 2.2 * e.y) * .4, e.y - .22 * (e.x - .5) - .02); st = max(e.y - .05 - .30 * (e.x - .55), .55 - e.x); col = lerp(col, lerp(GROUND, SECOND, .5), fl(max(st, -e.y), w)); float2 g = float2(p.x * 30 / (e.x + .2), p.y * 40); float4 h = hash4(floor(g)); col += lerp(PALE, SPARK, h.x) * step(.72, h.y) * fl(max(st + .02, -e.y), .02) * exp(-length(frac(g) - .5) * 5) * (.3 + 1.4 * level((uint)(h.z * 24))); }
    // The tree itself.
    float2 v = p * lerp(1.15, 1, q.full); float post = max(abs(v.x) - .045, -.92 - v.y); col = lerp(col, INK, fl(max(post, v.y - .95), w)); float plate = length(max(abs(v - float2(0, -.13)) - float2(.30, .72), 0)) - .05; col = lerp(col, lerp(SECOND, PALE, .30), fl(plate, w)); col = lerp(col, lerp(INK, GROUND, .6), fl(plate + .014, w)); float3 light = 0; [unroll] for (int k = 0; k < 5; k++) { float y = -.74 + .305 * k; float2 u = float2(abs(v.x) - .175, v.y - y); float R = k == 0 ? .075 : .125; float d = length(u) - R; bool on = k == 0 || (k <= 3 ? abs(k - 1 - n) < .5 : n > 2.5); if (k == 3) on = abs(n - 2) < .5; float3 c = k == 0 ? PALE : k == 4 ? lerp(SPARK, PALE, .35) : lerp(MAIN, SPARK, .15 * k); float l = on ? .55 + .75 * hit.x : .05 + .20 * band((uint)k); col = lerp(col, lerp(SECOND, INK, .4), fl(d - .022, w)); float2 g = frac(u / R * 4.5) - .5; float led = smoothstep(.45, .15, length(g)); float3 lamp = lerp(GROUND, c, saturate(.18 + l)) * (.45 + .75 * led * (.3 + l)) + PALE * l * exp(-length(u) / R * 1.8) * .75; col = lerp(col, lamp, fl(d, w)); light += c * l * (exp(-max(d, 0) * 5.5) * .38 + exp(-abs(u.y) * 22) * exp(-abs(u.x) * 1.8) * .22) * (on ? 1 : .3); }
    col += light; [branch] if (n > 2.5) col += lerp(SPARK, PALE, .5) * hit.x * .22; return whole(q, col, p.y * .22 + n * .06);
}
// Looked at from the front: belts run, pulleys turn, and all of it shakes.
float4 motor(At q)
{
    float t = q.t * 1.6, w = px(); float2 p = q.p + .006 * float2(sin(time.y * 41), cos(time.y * 37)) * (.4 + low.x + hit.x); float3 col = night(q, .15 + .5 * length(p)); float2 v = float2(abs(p.x), p.y); 
    [unroll] for (int k = 0; k < 2; k++) { float2 u = turn(v - float2(.20, .10), k ? .72 : .72); float x = k ? .0 : 0; float2 e = u - float2(0, -.52); float blk = max(abs(e.x) - .27, abs(e.y) - .42); if (k == 0) { col = lerp(col, lerp(SECOND, MAIN, .25) * (.55 + .5 * noise(u * 9)), fl(blk, w)); float fin = abs(frac(e.y * 11) - .5) - .22; col = lerp(col, GROUND, fl(max(blk + .03, fin * .09), w) * .8); } else { float cov = length(max(abs(e - float2(0, -.44)) - float2(.27, .09), 0)) - .05; float3 pt = MAIN * (.75 + .5 * saturate(-e.y - .3)); col = lerp(col, pt, fl(cov, w)); col = lerp(col, PALE, ln_(cov + .025, .006, w) * .8); float l = level((uint)(p.x > 0 ? 6 : 14)); col += SPARK * fl(max(abs(e.y + .44) - .018, abs(e.x) - .20), w) * (.5 + 1.0 * l + .6 * hit.x); [unroll] for (int j = 0; j < 4; j++) { float2 b = e - float2((j - 1.5) * .15, -.33); float fl0 = level((uint)(j * 5 + (p.x > 0 ? 0 : 3))); col += lerp(SPARK, PALE, fl0) * exp(-length(b) * 24) * (.15 + 1.2 * sq(fl0)); } } }
    { float2 u = p - float2(0, -.62); float scoop = max(abs(u.x) - .34 - .10 * saturate(u.y + .2), abs(u.y) - .17); col = lerp(col, lerp(SECOND, PALE, .22 + .45 * saturate(.5 - u.y * 2)), fl(scoop, w)); [unroll] for (int j = -1; j < 2; j++) { float2 h = u - float2(j * .21, -.03); float o = length(h) - .083; col = lerp(col, lerp(SPARK, PALE, .3), fl(o - .012, w)); col = lerp(col, INK, fl(o, w)); float fp = abs(turn(h, .3 + 1.2 * hit.x + .5 * low.x).y) - .010; col = lerp(col, lerp(MAIN, PALE, .4), fl(max(fp, o + .01), w)); col += SPARK * exp(-length(h) * 22) * (.2 + 1.3 * hit.x); } }
    static const float3 W[5] = { float3(0, .52, .25), float3(-.46, .30, .15), float3(.46, .30, .15), float3(0, -.05, .19), float3(-.64, -.22, .115) };
    // The belt goes round them all.
    float belt = 9; { belt = min(belt, seg(p, float2(-.21, .66), float2(-.58, .385))); belt = min(belt, seg(p, float2(.21, .66), float2(.58, .385))); belt = min(belt, seg(p, float2(-.60, .24), float2(-.735, -.16))); belt = min(belt, seg(p, float2(-.60, -.33), float2(-.10, -.215))); belt = min(belt, seg(p, float2(.11, -.205), float2(.55, .18))); } float along = p.x * 1.0 + p.y * 1.3; col = lerp(col, INK, fl(belt - .030, w)); col = lerp(col, lerp(SECOND, PALE, .35), fl(belt - .018, w) * step(.5, frac(along * 9 - t * 3)) * .85);
    [unroll] for (int i = 0; i < 5; i++) { float2 u = p - W[i].xy; float R = W[i].z, r = length(u); [branch] if (r > R + .05) continue; float l = band((uint)i), by = t * (.25 / R) * 2.6; col = lerp(col, INK, fl(r - R - .028, w)); float a = atan2(u.y, u.x); float mir = .5 + .5 * sin(a * 2 + 1.1) * .8 + .25 * sin(a * 5 - .6); col = lerp(col, lerp(lerp(SECOND, MAIN, .3), PALE, saturate(mir)) * .95, fl(r - R, w)); col = lerp(col, INK, ln_(r - R * .86, .006, w)); float id; float2 s = spoke(u, i == 0 ? 6 : 5, by, id); float hole = oval(s - float2(0, R * .55), float2(R * .20, R * .19)); col = lerp(col, lerp(GROUND, SPARK, .15 + .85 * saturate(l + .5 * hit.x)), fl(hole, w)); col = lerp(col, lerp(MAIN, SPARK, l), fl(r - R * .24, w)); col = lerp(col, INK, fl(length(spoke(u, 3, by, id) - float2(0, R * .13)) - R * .045, w)); col += SPARK * exp(-abs(r - R) * 30) * .16 * (.4 + l); }
    col += SPARK * fronts(length(p), 9) * .18; return whole(q, col, length(p) * .25);
}
// A disc against steel, and a fan of sparks as wide as the room.
float4 grinder(At q)
{
    float t = q.t, w = px(); float2 p = q.p, c = float2(-view.z * .62, .30), o = c + float2(.42, .06); float3 col = night(q, .1 + .35 * length(p - o)); float haze_ = fbm(p * 1.8 + float2(-t * .3, t * .1)); col += lerp(SPARK, MAIN, .5) * exp(-length(p - o) * 1.3) * (.35 + .6 * hit.x) * (.4 + haze_); float table = p.y - .60; col = lerp(col, lerp(SECOND, GROUND, .5) * (.6 + .5 * noise(float2(p.x * 3, p.y * 70))), fl(-table, w)); float3 light = 0; float power = .55 + .45 * low.x + .75 * hit.x;
    [unroll] for (int k = 0; k < 4; k++) { [unroll] for (int m = 0; m < 2; m++) { float2 g = p - o; if (m) { if (table > 0) { g = float2(p.x, 1.2 - p.y) - o; } else continue; } float r = length(g), a = atan2(g.y - .20 * r * r * (.5 + .22 * k), g.x) + .16; float N = 34 + 19 * k, x = a / 1.25 * N, i = floor(x); float4 h = hash4(float2(i, k * 5 + 3)); float reach = (.7 + 1.9 * h.x) * power, run = frac(time.y * (1.6 + 1.2 * h.y) + h.z), z = r / reach; float head = z - run * 1.25, tail = step(head, 0) * exp(head * (4.5 + 5 * h.w)); float wide = .22 / N * 1.25 * r + .0009; float dd = abs(frac(x) - .5 - (h.w - .5) * .6) * 1.25 / N * r; float s = tail * exp(-dd / max(.0032, w)) * step(abs(a), .62 + .20 * h.y) * saturate(1.15 - z) * step(.30, h.z + .4 * hit.x); light += lerp(PALE, lerp(SPARK, MAIN, .35), saturate(z * 1.3)) * s * (m ? .30 : 1.15); float2 f = float2(dd, (z - run * 1.25) * reach); light += lerp(PALE, SPARK, .4) * exp(-length(f) * 75) * step(abs(a), .7) * step(.8, h.w) * step(z, 1.1) * (m ? .2 : 1.1); } }
    light += lerp(PALE, SPARK, .3) * exp(-length(p - o) * 9) * (1.0 + 1.6 * hit.x); col += light; float2 v = p - c; float r = length(v); float d = r - .43; col = lerp(col, INK, fl(d - .010, w)); float a = atan2(v.y, v.x), mir = .5 + .5 * sin(a * 3 - t * 9) ; float3 disc = lerp(lerp(SECOND, GROUND, .3), PALE, .15 + .35 * mir) * (.8 + .25 * noise(float2(r * 90, 3))); disc = lerp(disc, SPARK, smoothstep(.09, 0, -d) * (.35 + .6 * hit.x)); col = lerp(col, disc, fl(d, w)); col = lerp(col, MAIN, fl(r - .19, w)); col = lerp(col, PALE, ln_(r - .19, .006, w)); float id; col = lerp(col, INK, fl(length(spoke(v, 5, -t * 6, id) - float2(0, .115)) - .020, w)); col = lerp(col, lerp(SECOND, PALE, .6), fl(r - .055, w)); float2 u = p - float2(o.x + .55, .52); float bar_ = max(abs(u.y) - .085, -.58 - u.x); col = lerp(col, lerp(lerp(SECOND, PALE, .35), PALE, saturate(.5 - u.y * 6) * .5) * (.55 + .3 * noise(float2(p.x * 2, p.y * 140))) + SPARK * exp(-max(u.x + .58, 0) * 5) * (.45 + .8 * hit.x), fl(bar_, w)); return whole(q, col, length(p - o) * .3);
}
// Nothing but wheels, polished until the whole sky is in them.
float4 rims(At q)
{
    float t = q.t, w = px(); float S = 1.22; float2 p = q.p * S + float2(t * .10, .5); float row = floor(p.y); p.x += row * .5; float2 id = floor(p), v = frac(p) - .5; float4 h = hash4(id + 5); float l = level((uint)(h.x * 24)), a = w * S, r = length(v), way = h.y < .5 ? 1 : -1, by = t * way * (.35 + .5 * h.z) + .25 * own.x; float3 col = lerp(GROUND, SECOND, .4 + .3 * noise(q.p * 2)) * .7; col += MAIN * exp(-abs(r - .47) * 9) * (.12 + .45 * l); float d = r - .475; col = lerp(col, INK, fl(d, a)); col = lerp(col, lerp(MAIN, SPARK, l), ln_(r - .425, .006 + .008 * l, a) * (.5 + .7 * l)); float th = atan2(v.y, v.x); float lip = r - .385; float3 chrome_ = sky(normalize(float3(cos(th) * 1.1, -sin(th) * 1.1, -.55))); col = lerp(col, chrome_, fl(lip, a)); col = lerp(col, lerp(INK, SPARK, .12 + .5 * sq(l)), fl(r - .345, a)); float disc = r - .25; col = lerp(col, lerp(SECOND, PALE, .25) * (.6 + .3 * sin(th * 2)), fl(disc, a)); col += SPARK * exp(-abs(r - .22) * 26) * (.15 + 1.1 * low.x) * step(r, .33);
    float kind = floor(h.w * 4), N = kind < 1 ? 5 : kind < 2 ? 10 : kind < 3 ? 6 : 14, sid; float2 s = spoke(v, N, by * N / TAU, sid); float wd = kind < 1 ? .052 - .050 * s.y : kind < 2 ? .017 : kind < 3 ? .030 + .055 * abs(s.y - .2) : .011; float sp = kind < 1 ? min(abs(abs(s.x) - .028 - .10 * s.y) - .017, 9) : kind < 3 ? abs(s.x) - wd : abs(s.x - .22 * (s.y - .1)) - wd; sp = max(sp, r - .36); float side = s.x / max(wd, .01); float ang = th; float3 n = normalize(float3(cos(ang) * .35 + side * .5 * cos(ang + 1.57), -sin(ang) * .35 - side * .5 * sin(ang + 1.57), -.75)); float3 m = sky(reflect(normalize(float3(v.x, -v.y, 1.4)), n)); col = lerp(col, INK, fl(sp - .012, a) * step(r, .36) * .7); col = lerp(col, m * (.75 + .35 * l), fl(sp, a)); col = lerp(col, chrome_, fl(r - .085, a)); col = lerp(col, h.y < .5 ? MAIN : SPARK, fl(r - .055, a)); float2 nut = spoke(v, 5, by * 5 / TAU + .5, sid) - float2(0, .070); col = lerp(col, INK, fl(length(nut) - .009, a)); float gl = pow(saturate(1 - length(v - float2(-.24, -.26)) * 6), 3); col += PALE * gl * (.5 + 1.2 * hit.x); col += SPARK * fronts(length(q.p), 9) * .16; return whole(q, col, h.z * .4 + length(q.p) * .15);
}
// What it is made of: balls and sticks, drifting in something thick.
float4 molecule(At q)
{
    float t = q.t; float3 bg = lerp(lerp(MAIN, SECOND, .45), GROUND, saturate(length(q.p) * .62)) * (.72 + .35 * low.x); { float2 g = q.p * 3.2; const float2 s_ = float2(1, 1.7320508); float2 a = g - s_ * floor(g / s_) - s_ * .5, b = g - s_ * .5 - s_ * floor((g - s_ * .5) / s_) - s_ * .5; float2 e = abs(dot(a, a) < dot(b, b) ? a : b); float hx = max(e.x, dot(e, float2(.5, .8660254))); bg += lerp(MAIN, SPARK, .4) * smoothstep(.03, .0, abs(hx - .47)) * .22 * (.4 + low.y); } float f = fbm(q.p * 1.6 + float2(t * .1, -t * .07)); bg += MAIN * sq(f) * .35; float3 col = bg;
    [unroll] for (int j = 0; j < 3; j++) { float S = .62 + .24 * j; float2 c = float2(sin(t * (.13 + .05 * j) + j * 2.4) * (.95 - .1 * j), cos(t * (.11 + .04 * j) + j * 1.7) * .42); if (j == 2) c *= .35; float2 v = (q.p - c) / S; float ya = t * (.30 + .08 * j) + j, pi_ = .5 * sin(t * .21 + j); float w = px() / S; float best = -9; float3 sh = 0; float on = 0; float3 A[7]; [unroll] for (int n = 0; n < 7; n++) { float a = n * 1.0472; float3 o = n < 6 ? float3(cos(a), sin(a), 0) * .46 : float3(cos(1.0472 * 1) * .92, sin(1.0472) * .92, .16); o.xz = turn(o.xz, ya); o.yz = turn(o.yz, pi_); A[n] = o; }
        [unroll] for (int m = 0; m < 8; m++) { int i0 = m < 6 ? m : m == 6 ? 1 : 4, i1 = m < 6 ? (m + 1) % 6 : m == 6 ? 6 : 4; if (m == 7) continue; float2 a = A[i0].xy, b = A[i1].xy - a, u = v - a; float x = saturate(dot(u, b) / max(dot(b, b), .001)); float dd = length(u - b * x), z = lerp(A[i0].z, A[i1].z, x) - .02; float R = .032; float in2 = smoothstep(w, -w, dd - R); [branch] if (in2 > 0 && z + 0 > best) { float sh_ = sqrt(saturate(1 - sq(dd / R))); best = z; sh = lerp(lerp(SECOND, PALE, .45), PALE, sh_ * .6) * (.35 + .65 * sh_) * (.75 + .4 * z); on = max(on, in2); } }
        [unroll] for (int k = 0; k < 7; k++) { float l = level((uint)(k * 3 + j)), R = (k % 2 ? .125 : .165) * (1 + .22 * l + .15 * hit.x); if (k == 6) R *= 1.2; float2 u = v - A[k].xy; float r = length(u) / R; float in2 = smoothstep(w / R, -w / R, r - 1); float z = A[k].z + R * sqrt(saturate(1 - r * r)); [branch] if (in2 > 0 && z > best) { best = z; float3 n = float3(u / R, -sqrt(saturate(1 - r * r))); float3 tint_ = k == 6 ? SPARK : k % 2 ? lerp(SECOND, PALE, .30) : MAIN; float lit = saturate(dot(n, normalize(float3(-.5, -.65, -.6)))); sh = tint_ * (.28 + .80 * lit) * (.8 + .35 * A[k].z) + sky(reflect(float3(0, 0, 1), float3(n.x, -n.y, n.z))) * .20 + tint_ * l * .45; sh += PALE * pow(lit, 22) * .9 + lerp(tint_, PALE, .5) * pow(r, 5) * .35; on = max(on, in2); } col += (k == 6 ? SPARK : MAIN) * exp(-max(r - 1, 0) * 3.4) * (.03 + .14 * sq(l)); }
        col = lerp(col, sh, on); }
    float2 g = q.p * 5 + float2(sin(t + q.p.y * 3) * .2, t * .35); float4 h = hash4(floor(g)); float r = length(frac(g) - .5 - (h.xy - .5) * .5), R = .06 + .10 * h.w; col += lerp(PALE, SPARK, .4) * step(.60, h.z) * (smoothstep(.02, 0, abs(r - R)) * .35 + smoothstep(R, 0, r) * .10); return whole(q, col, length(q.p) * .3);
}
// Glass, pipes, and something that should not boil so hard.
float4 labor(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float3 col = night(q, .15 + .45 * length(p - float2(0, .1))); { float2 g = float2(p.x * 1.4, p.y * 1.4); float sh = abs(frac(p.y * 1.15 + .22) - .5) / 1.15; col = lerp(col, lerp(SECOND, GROUND, .3) * .7, fl(sh - .012, w) * step(p.y, .3)); float4 h = hash4(float2(floor(p.x * 8), floor(p.y * 1.15 + .22))); float2 u = float2(abs(frac(p.x * 8) - .5) / 8, 0); float fy = (frac(p.y * 1.15 + .22 + .5)) / 1.15; float bt = max(u.x - .035 - .015 * h.x, abs(fy - .86 + .10 + .05 * h.y) - .09 - .05 * h.y); col = lerp(col, lerp(MAIN, SECOND, h.z) * (.25 + .5 * level((uint)(h.w * 24))), fl(bt, w * 2) * .55 * step(p.y, .1)); } float bench = .66 - p.y; col = lerp(col, lerp(SECOND, GROUND, .45) * (.7 + .3 * noise(float2(p.x * 5, p.y * 50))), fl(bench, w)); col += SPARK * exp(-abs(bench) * 40) * .3; float3 light = 0;
    [unroll] for (int k = 0; k < 5; k++) { float4 h = hash4(float2(k, 73)); float l = band((uint)k), x = (k - 2) * .66, l2 = level((uint)(k * 4 + 2)); float2 v = p - float2(x, .64); v.y = -v.y; bool round0 = k % 2 == 0; float R = .25, bod = round0 ? length(v - float2(0, R + .02)) - R : max((abs(v.x) - lerp(.25, .055, saturate(v.y / .46))) * .88, max(-v.y, v.y - .47)); float neck = max(abs(v.x) - .058, abs(v.y - .60) - .16), lipd = max(abs(v.x) - .080, abs(v.y - .765) - .016), g = min(min(bod, neck), lipd); float lv = .13 + .26 * l + .06 * l2 + .012 * sin(v.x * 26 + t * 4) * (1 + 2 * hit.x) + .01 * sin(v.x * 47 - t * 6); float liq = max(g + .020, v.y - lv); float3 c = k % 3 == 0 ? SPARK : k % 3 == 1 ? MAIN : lerp(MAIN, PALE, .45); float in2 = fl(g, w); float ed = saturate(1 + g * 9); col = lerp(col, col * .75 + lerp(SECOND, PALE, .5) * .10, in2); float swirl = .5; [branch] if (liq < w * 2) swirl = fbm(v * 6 + float2(t * .4, -t * .9)); float3 lc = c * (.45 + .75 * swirl + .45 * l + .3 * hit.x) + PALE * exp(-abs(v.y - lv) * 60) * .5; col = lerp(col, lc, fl(liq, w)); float2 b = float2(v.x * 11, v.y * 9 - t * (1.6 + l)); float4 r = hash4(floor(b) + k); float bd = length(frac(b) - .5 - (r.xy - .5) * .5) - .10 - .16 * r.z; col = lerp(col, lerp(c, PALE, .75), (fl(abs(bd) - .03, w * 11) * .8 + fl(bd, w * 11) * .2) * step(.35, r.w) * fl(liq + .01, w)); col += PALE * (ln_(g + .008, .005, w) * .45 + in2 * exp(-sq((v.x + .13) * 28)) * exp(-sq((v.y - .3) * 5)) * .55); light += c * exp(-max(bod, 0) * 6) * (.10 + .32 * l + .15 * hit.x); float2 s = float2(v.x + .05 * sin(v.y * 7 - t * 2 + k), v.y - .78); float st = 0; [branch] if (s.y > 0 && abs(s.x) < .10 + s.y * .35) st = fbm(float2(s.x * 6, s.y * 3 - t * 1.0) + k * 5); light += lerp(PALE, c, .5) * step(0, s.y) * smoothstep(.10 + s.y * .35, 0, abs(s.x)) * smoothstep(.35, .8, st) * exp(-s.y * 1.6) * (.45 + 1.0 * l);
        if (k < 4) { float2 a = float2(v.x - .33, v.y - .69); float X = v.x / .66; float hy = .72 + .20 * sin(saturate(X) * 3.14159); float pd = (X > -.05 && X < 1.05) ? abs(v.y - hy) / sqrt(1 + sq(.95 * cos(saturate(X) * 3.14159))) - .020 : 9; col = lerp(col, lerp(SECOND, PALE, .55), fl(pd, w) * .75); float run = frac(X * 1.6 - t * .8 + k * .3); col = lerp(col, lerp(c, PALE, .3) * (.8 + .5 * l), fl(pd + .009, w) * step(run, .30 + .45 * l2)); } }
    // The flame under each.
    { float X = p.x / .66 + .5, i = floor(X); float2 u = float2((frac(X) - .5) * .66, .92 - p.y); float l = band((uint)clamp(i + 2, 0, 4)); float tall = .17 + .07 * l, x = u.x + .012 * sin(u.y * 30 - t * 14); float fd = max(abs(x) - .050 * pow(saturate(1 - u.y / tall), .7), -u.y); if (u.y > tall) fd = 9; light += lerp(MAIN, SPARK, .6) * exp(-max(fd, 0) * 24) * (.25 + .3 * l) * step(-.02, u.y); col = lerp(col, lerp(PALE, SPARK, saturate(u.y / tall)), fl(fd, w * 2)); }
    return whole(q, col + light, p.x * .2);
}
// Two columns, and between them the air gives up.
float bolt(float2 v, float s, float len) { float x = v.y / len, env = saturate(x * 8) * saturate((1 - x) * 8); return abs(v.x + ((noise(float2(v.y * 5, s)) - .5) * .42 + (noise(float2(v.y * 14, s + 7)) - .5) * .16 + (noise(float2(v.y * 40, s + 3)) - .5) * .05) * env); }
float4 coils(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float bt = floor(time.y * 13) % 211; float3 col = night(q, .05 + .42 * length(p)); float f = fbm(p * 2 + float2(t * .1, -t * .2)); col += MAIN * sq(f) * .35; float3 light = 0; float X = 1.02; [unroll] for (int k = 0; k < 2; k++) { float s = k ? 1 : -1; float2 v = p - float2(s * X, 0); float l = k ? low.x : low.y; float base = max(abs(v.x) - .34 - .05 * step(.86, p.y), .72 - p.y); col = lerp(col, lerp(SECOND, GROUND, .3), fl(base, w)); col = lerp(col, SPARK * (.6 + .8 * l), fl(max(abs(p.y - .80) - .012, abs(v.x) - .30), w)); float col0 = max(abs(v.x) - .15 - .05 * saturate(p.y), max(-.28 - p.y, p.y - .73)); float wind = .5 + .5 * sin(p.y * 150 + v.x * 8); float shade_ = sqrt(saturate(1 - sq(v.x / .19))); col = lerp(col, lerp(MAIN, SPARK, .35) * (.30 + .75 * shade_) * (.55 + .5 * wind) + PALE * exp(-sq((v.x + .06) * 30)) * .4, fl(col0, w)); float run = exp(-sq((frac(p.y * .6 + t * .8) - .5) * 7)); light += SPARK * fl(col0, w) * run * (.25 + .8 * l); [unroll] for (int j = 0; j < 2; j++) { float2 e = float2(v.x, p.y + .38 + .12 * j); float to = length(float2(max(abs(e.x) - .24 + .09 * j, 0), e.y)) - .075; float n = saturate(.5 - e.y / .15); col = lerp(col, lerp(lerp(SECOND, GROUND, .2), PALE, smoothstep(.25, .85, n)) * (.8 + .3 * sin(e.x * 9 + 1)), fl(to, w)); light += SPARK * exp(-max(to, 0) * 11) * (.18 + .4 * l + .4 * hit.x); } }
    [unroll] for (int m = 0; m < 6; m++) { float4 h = hash4(float2(m, floor(bt / 2) + 11)); float2 a = float2(-X + .22 * (h.x - .2), -.42 + .10 * h.y), b = m < 3 ? float2(X - .22 * (h.z - .2), -.42 + .10 * h.w) : float2((h.z - .5) * 3.2, m == 3 ? -1.05 : .95); if (m > 3) a.x = -a.x; float2 dir = b - a; float len = length(dir); dir /= len; float2 v = float2(dot(p - a, float2(-dir.y, dir.x)), dot(p - a, dir)); float on = m < 3 ? step(.55 - .5 * low.x - .55 * hit.x, h.y) : step(.62 - .55 * hit.x, h.w); float in2 = step(0, v.y) * step(v.y, len); float d = bolt(v, bt + m * 13, len); float I = on * in2 * (m < 3 ? 1 : .7) * (.45 + .35 * low.x + .9 * hit.x); light += lerp(SPARK, PALE, .75) * exp(-d / max(.005, w)) * I * 1.5 + lerp(SPARK, MAIN, .4) * (exp(-d * 17) * .55 + exp(-d * 4.5) * .20) * I; }
    { float r = length(p - float2(0, -.30)); light += lerp(SPARK, MAIN, .5) * exp(-r * 1.8) * (.10 + .6 * hit.x); } light += SPARK * fronts(length(p), 9) * .22; return whole(q, col + light, p.x * .15 + p.y * .1);
}
// A globe full of thin gas; the threads feel for the glass.
float4 globe(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float R = lerp(.70, .82, q.full) + .02 * low.x, r = length(p) + 1e-4, a = atan2(p.y, p.x); float3 col = night(q, .10 + .40 * r); float f = fbm(p * 1.5 + float2(t * .08, -t * .06)); col += lerp(MAIN, SPARK, .3) * (sq(f) * .35 + exp(-max(r - R, 0) * 3.0) * (.30 + .45 * low.x)); float3 light = 0; float x = r / R; float in2 = fl(r - R, w); float3 g = lerp(GROUND, SECOND, .55) * .55; col = lerp(col, g, in2 * .86);
    [loop] for (int k = 0; k < 11; k++) { float4 h = hash4(float2(k, 57)); float l = level((uint)(h.x * 24)); float th = k * .5712 + .8 * sin(t * (.21 + .2 * h.y) + h.z * 9) + t * .06, reach = lerp(.62, 1, saturate(.35 + l + .6 * hit.x)); float bend0 = (noise(float2(x * 3.0 - t * 1.4, k * 7)) - .5) * 1.1 * x + (noise(float2(x * 8 - t * 3.2, k * 3 + 5)) - .5) * .34 * x + (noise(float2(x * 21 - t * 6, k)) - .5) * .09; float da = a - th - bend0; da -= TAU * floor(da / TAU + .5); float d = abs(da) * r, I = (.40 + .95 * l + .45 * hit.x) * saturate((reach - x) * 7) * smoothstep(.13, .20, x); float3 tint_ = k % 3 == 0 ? SPARK : k % 3 == 1 ? lerp(MAIN, PALE, .2) : lerp(MAIN, SPARK, .5); light += lerp(tint_, PALE, .65) * exp(-d / max(.0045, w)) * I * 1.15 + tint_ * exp(-d * (30 - 9 * l)) * I * .50 + tint_ * exp(-d * 8) * I * .08; float2 e = p - R * .985 * float2(cos(th + (noise(float2(3.0 - t * 1.4, k * 7)) - .5) * 1.1), sin(th + (noise(float2(3.0 - t * 1.4, k * 7)) - .5) * 1.1)); light += lerp(SPARK, PALE, .5) * exp(-length(e) * 15) * saturate(l * 1.2 + hit.x) * .75 * step(.98, reach + .1); }
    float core0 = r - .135 - .02 * hit.x; light += lerp(SPARK, PALE, .35) * exp(-max(core0, 0) * 8) * (.45 + .7 * hit.x); col += light * lerp(.35, 1, in2); col = lerp(col, lerp(MAIN, PALE, .35 + .5 * saturate(-p.y * 4 + .3)) * 1.05, fl(core0, w)); col += lerp(MAIN, PALE, .55) * in2 * pow(x, 9) * .75; float2 v = turn(p, .75) / R; float gl = smoothstep(.07, .0, abs(length(v - float2(0, .03)) - .86)) * smoothstep(.34, .0, abs(v.x)) * step(v.y, 0); col += PALE * gl * .55; col += PALE * exp(-length((p - R * float2(.38, .50)) * float2(1, 1.6)) * 16) * .3; float2 b = p - float2(0, R + .10); float ft = max(abs(b.x) - .30 - .35 * saturate(b.y * 2.2), -b.y - .06 + .25 * b.x * b.x); col = lerp(col, lerp(lerp(SECOND, GROUND, .4), PALE, .25 * exp(-abs(b.x + .2) * 6)), fl(ft, w)); return whole(q, col, a / TAU + r * .2);
}
// Rods under water, and the light that such water has.
float4 reactor(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float2 rp = p + .010 * float2(sin(p.y * 17 + t * 2.1), sin(p.x * 15 - t * 1.7)) * (1 + 1.5 * low.x); float r = length(rp) + 1e-4; float3 col = lerp(lerp(MAIN, PALE, .25), lerp(SECOND, GROUND, .55), saturate(r * .95)) * (.60 + .45 * low.x + .25 * hit.x), light = 0; float ca = 0; { float2 u = rp * 3.4; float2 s = u + float2(sin(u.y * 1.3 + t * .8), cos(u.x * 1.5 - t * .7)); ca = pow(1 - abs(noise(s) * 2 - 1), 4) * pow(1 - abs(noise(s * 1.7 + 4) * 2 - 1), 2); } [loop] for (int k = 0; k < 4; k++) { float n = k == 0 ? 1 : 6 * k, R = .215 * k, id; if (k == 0) { id = 0; } float2 s = k == 0 ? rp : spoke(rp, n, t * .012 * n * (k & 1 ? 1 : -1), id) - float2(0, R); float l = level((uint)(hash(float2(id, k + 2)) * 24)), wave_ = level((uint)(k * 6)), S = .088; float2 e = abs(s); float hx = max(e.x * .866 + e.y * .5, e.y) - S; float up = saturate(.15 + .8 * l + .5 * hit.x); light += lerp(SPARK, MAIN, .35) * exp(-max(hx, 0) * 15) * (.05 + .33 * up); col = lerp(col, lerp(GROUND, SECOND, .6), fl(hx, w)); col = lerp(col, lerp(SECOND, PALE, .45), ln_(hx + .006, .005, w)); float2 c = frac(s / .042 + .5) - .5; float rod = length(c) * .042 - .0145; float in2 = fl(hx + .020, w); col = lerp(col, lerp(lerp(MAIN, SECOND, .4), lerp(SPARK, PALE, .55), up) * (.55 + .95 * up), fl(rod, w) * in2); light += SPARK * in2 * exp(-length(c) * 3) * up * .35; }
    float ring0 = r - .80; col = lerp(col, lerp(SECOND, GROUND, .3), fl(abs(ring0) - .040, w)); { float id; float2 s = spoke(rp, 36, 0, id); float l = level((uint)(hash(float2(id, 77)) * 24)); col = lerp(col, lerp(MAIN, SPARK, l) * (.4 + 1.0 * l), fl(max(abs(s.x) - .030, abs(s.y - .80) - .018), w)); float2 s2 = spoke(rp, 12, 0, id); float arm = max(abs(s2.x) - .022, .84 - s2.y); col = lerp(col, lerp(SECOND, GROUND, .45) * (.9 + .3 * s2.x * 20), fl(arm, w)); col += SPARK * fl(max(abs(s2.x) - .005, .86 - s2.y), w) * (.3 + .9 * exp(-sq((frac(s2.y * 1.2 - t * .6) - .5) * 6))); }
    float2 b = rp * 6 + float2(0, t * .9); float4 h = hash4(floor(b)); float bd = abs(length(frac(b) - .5 - (h.xy - .5) * .5) - .08 - .12 * h.w) - .015; col += lerp(PALE, SPARK, .4) * fl(bd, w * 6) * step(.55, h.z) * .35; col += lerp(SPARK, PALE, .4) * ca * (.38 + .45 * low.x) * smoothstep(1.7, .3, r) + lerp(SPARK, MAIN, .3) * exp(-r * 1.9) * (.18 + .55 * hit.x) + PALE * fronts(r, 9) * .28; return whole(q, col + light, r * .35 - t * .04);
}
// Arrows on the ground that make you faster, and there is always another one.
float4 boost(At q)
{
    float t = q.t, w = px(), hz = -.24 - .04 * sin(t * .3); float2 p = turn(q.p, .13 * sin(t * .37)); float3 col = night(q, .10 + .5 * abs(p.y - hz)); col += lerp(SPARK, PALE, .3) * exp(-abs(p.y - hz) * 5.5) * (.35 + .45 * low.x + .3 * hit.x); float s = streaks(p - float2(0, hz), 0, t * (.38 + .25 * hit.x), 58); col += lerp(PALE, SPARK, .35) * s * .75; bool up = p.y < hz; float y = abs(p.y - hz), z = .34 / max(y, .004); float bend0 = .30 * sin(t * .43) * sq(1 / (y * 3 + .55)) * .30; float X = (p.x - bend0) * z * (up ? .62 : 1) / .34 * .42, Z = z + t * (3.4 + .0 * hit.x); float a = w * z * 1.4, far = saturate(1.25 - z * .085); float3 gr = lerp(GROUND, SECOND, .45) * .75; float lane = X / .62, li = floor(lane + .5), lx = lane - li; float row = floor(Z * .55), fz = frac(Z * .55); float4 h = hash4(float2(li + 20, fmod(row, 97))); float l = level((uint)(h.x * 24)); 
    // A pad: three arrows on a lit plate.
    float on = step(up ? .66 : .42, h.y); float2 v = float2(lx, fz - .5); float plate = max(abs(v.x) - .40, abs(v.y) - .44); float ch = frac((v.y - abs(v.x) * .55) * 3 + time.y * 1.6 * 0 + t * .8) ; float arr = abs(ch - .5) - .20; float az = w * z * z * 1.8 + .02; float3 c = h.z < .5 ? MAIN : lerp(MAIN, SPARK, .65); gr = lerp(gr, lerp(gr, c, .45), smoothstep(.02, -.02, plate) * on); gr += lerp(c, PALE, .35 + .3 * hit.x) * smoothstep(az, -az, arr) * smoothstep(.0, -.05, plate) * on * (.55 + .9 * l + .7 * hit.x); gr += c * exp(-max(plate, 0) * 9) * on * (.10 + .35 * l); gr += lerp(PALE, SPARK, .3) * smoothstep(.020 + a * 2, .012, abs(abs(lx) - .5)) * .55; gr += SPARK * smoothstep(az * 1.4 + .02, .0, abs(fz - .5) - .485) * 0; float wave_ = exp(-sq((frac(Z * .11 - time.y * .55) - .5) * 9)); gr += lerp(SPARK, PALE, .3) * wave_ * (.10 + .35 * hit.x); col = lerp(col, gr, far * (up ? .72 : 1) * step(.01, y));
    float2 e = p - float2(0, hz); float gate = 0; [unroll] for (int k = 0; k < 4; k++) { float zz = frac(k / 4.0 - t * .30), D = 1 / (zz * 3.2 + .12), R = .42 * D; float2 u = abs(e - float2(.10 * sin(t * .43) * D * .3, -.02 * D)); float d = max(u.x * .85, u.y) - R * .72; d = max(d, (u.x + u.y) - R * 1.05); float I = saturate(zz * 5) * saturate((1 - zz) * 1.4); float th = .012 * D; col += (k & 1 ? SPARK : lerp(MAIN, PALE, .2)) * (smoothstep(th + w, th - w, abs(d)) * 1.0 + exp(-abs(d) * 16 / D) * .32) * I * (.45 + .8 * level((uint)(k * 5 + 2)) + .4 * hit.x); }
    return whole(q, col, z * .03 + p.x * .1);
}
// A junction seen from above by night, and the lamps leave their lines on the film.
float4 traffic(At q)
{
    float t = q.t, w = px(); float2 p = turn(q.p, .25) * 1.15; float3 col = lerp(GROUND, SECOND, .30) * .65; { float2 g = p * 4.2; float2 id = floor(g), v = abs(frac(g) - .5); float4 h = hash4(id); float b = max(v.x, v.y) - .40 + .10 * h.x; col = lerp(col, lerp(SECOND, GROUND, .35 + .3 * h.y) * (.6 + .4 * h.z), fl(b, w * 5)); float2 g2 = g * 5; float4 h2 = hash4(floor(g2)); float2 e = abs(frac(g2) - .5); col += lerp(SPARK, PALE, h2.x) * step(.60, h2.y) * smoothstep(.34, .22, max(e.x, e.y)) * step(b, -.03) * (.12 + .8 * level((uint)(h2.z * 24))); } float3 light = 0;
    [unroll] for (int k = 0; k < 6; k++) { float4 h = hash4(float2(k, 87)); float d, s; if (k < 3) { float2 c = float2((k - 1) * 1.35, (k == 1 ? .15 : -.25)); float R = .52 + .22 * k; float2 v = p - c; float r = length(v); d = r - R; s = atan2(v.y, v.x) * R * (k & 1 ? 1 : -1); } else { float2 v = turn(p, k * 1.05 + .3); d = v.y - (h.x - .5) * .8 - .28 * sin(v.x * (1.1 + .5 * h.y) + k); d /= sqrt(1 + sq(.30 * cos(v.x * 1.3 + k))); s = v.x; } float W = .125; float in2 = fl(abs(d) - W, w); col *= 1 - .45 * fl(abs(d) - W - .05, .06); col = lerp(col, lerp(GROUND, SECOND, .30) * .75, in2); col = lerp(col, lerp(SECOND, PALE, .30), ln_(abs(d) - W, .004, w) * .7); col += PALE * fl(abs(d) - .003, w) * step(.5, frac(s * 9)) * .25; [unroll] for (int j = 0; j < 6; j++) { float off = (j - 2.5) * .040, way = j < 3 ? 1 : -1; float4 r = hash4(float2(k * 7 + j, 3)); float l = level((uint)(r.x * 24)); float x = frac(s * (.30 + .10 * r.y) - way * time.y * (.16 + .16 * r.z) * 1.0 - way * t * .22 + r.w * 5); if (way < 0) x = 1 - x; float tail = pow(x, 3.2) * smoothstep(1, .985, x); float dd = abs(d - off); float3 c = way > 0 ? lerp(PALE, SPARK, .20) : lerp(MAIN, SPARK, .25); light += c * tail * (exp(-dd / max(.0045, w)) * 1.05 + exp(-dd * 34) * .22) * (.35 + 1.0 * l + .5 * hit.x); } }
    col += light; float r = length(q.p); col += SPARK * fronts(r, 8) * .20; return whole(q, col, r * .2 + p.x * .1);
}
// Somebody waits in a garage under a ceiling of light, with the engine running.
float4 garage(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float hz = .02; float3 col = night(q, .35 + .3 * abs(p.x)); 
    [branch] if (p.y < hz) { float z = .55 / max(hz - p.y, .02); float2 g = float2(p.x * z * 1.6, z * 1.9 - t * .15); const float2 s_ = float2(1, 1.7320508); float2 a = g - s_ * floor(g / s_) - s_ * .5, b = g - s_ * .5 - s_ * floor((g - s_ * .5) / s_) - s_ * .5; float2 c = dot(a, a) < dot(b, b) ? a : b, id = g - c, e = abs(c); float hx = max(e.x, dot(e, float2(.5, .8660254))); float l = level((uint)(hash(floor(id * 4 + .5)) * 24)); float az = w * z * 3; float tube = smoothstep(.035 + az, .035 - az * .5, abs(hx - .455)); float far = exp(-z * .16) * smoothstep(0, .3, hz - p.y); col += (lerp(SPARK, PALE, .5) * tube * (.35 + .85 * l + .5 * hit.x) + MAIN * exp(-abs(hx - .455) * 9) * (.16 + .30 * l)) * far; }
    else { float z = .55 / max(p.y - hz, .02); float2 g = float2(p.x * z * 1.6, z * 1.9); float sh = noise(g * 3) * .5 + .5; col = lerp(lerp(GROUND, SECOND, .5) * .7, col, .2); float mir = exp(-abs(p.x) * .7) * exp(-(p.y - hz) * 1.6); col += lerp(MAIN, SPARK, .5) * mir * sh * (.45 + .5 * low.x); float ln = abs(frac(g.x * .5) - .5); col += lerp(PALE, SPARK, .4) * smoothstep(.02 + w * z, .0, ln) * .16 * exp(-z * .2); }
    col += lerp(SPARK, MAIN, .5) * exp(-abs(p.y - hz) * 9) * .22; [unroll] for (int s = -1; s < 2; s += 2) { float2 v = float2(p.x * s, p.y); float pil = max(abs(v.x - 1.42) - .10, -.62 - v.y + .0); col = lerp(col, lerp(GROUND, SECOND, .5) * .8, fl(max(pil, v.y - .52), w)); col += MAIN * fl(max(abs(v.x - 1.42) - .012, max(-.55 - v.y, v.y - .42)), w) * (.7 + .8 * band(s > 0 ? 1u : 2u)); col += MAIN * exp(-abs(v.x - 1.42) * 9) * .22 * band(s > 0 ? 1u : 2u); }
    // The car, seen from the front, low and wide.
    float shake = .004 * sin(time.y * 47) * (.5 + low.x + hit.x); float2 v = p - float2(0, .30 + shake); float x = abs(v.x); float k0 = lerp(.80, 1, q.full); v /= k0; x /= k0; float sh = length((p - float2(0, .66)) / float2(1.0, .10)); col = lerp(col, INK, smoothstep(1.15, .6, sh) * .85); float tyre = max(abs(x - .64) - .105, abs(v.y - .22) - .135); col = lerp(col, INK, fl(tyre - .01, w)); float roof = max(x - lerp(.34, .56, saturate((v.y + .42) / .36)) , max(-.42 - v.y + .30 * x * x, v.y + .02)); col = lerp(col, lerp(MAIN, SECOND, .45), fl(roof, w)); float gl = max(x - lerp(.29, .50, saturate((v.y + .38) / .32)), max(-.375 - v.y + .30 * x * x, v.y + .055)); col = lerp(col, lerp(INK, sky(normalize(float3(v.x * 1.5, .7 - v.y * 2.0 - .4 * x, -.5))), .50 + .3 * smoothstep(.0, .5, frac(v.x * .8 + v.y + t * .1))), fl(gl, w)); float bodyw = .74 - .10 * sq(saturate((-v.y + .05) * 5)) - .05 * saturate((v.y - .18) * 6), bod = max(x - bodyw, max(-.06 - v.y + .06 * x * x, v.y - .27 - .02 * step(x, .5))); float cv = (v.y + .06) / .33; float3 paint = lerp(sky(normalize(float3(v.x * .9, 1.0 - cv * 2.6, -.6))), MAIN, .55) * (1.05 - .45 * cv); col = lerp(col, paint, fl(bod, w)); float hood = abs(v.y - .055 - .05 * x) - .004; col = lerp(col, INK, fl(max(hood, x - .62), w) * .7); float gr = length(max(abs(v - float2(0, .165)) - float2(.30, .050), 0)) - .020; col = lerp(col, INK, fl(gr, w)); col = lerp(col, lerp(SECOND, PALE, .3), fl(max(gr + .01, abs(frac(v.x * 26 + v.y * 9) - .5) * .038 - .006), w) * .55); float2 lp = turn(float2(x - .545, v.y - .070), -.16); float lamp = length(max(abs(lp) - float2(.095, .018), 0)) - .016; float L = .45 + .35 * low.y + .9 * hit.x; col = lerp(col, INK, fl(lamp - .010, w)); col = lerp(col, lerp(SPARK, PALE, .75) * (.7 + L), fl(lamp, w)); float ro = length(float2(x - .66, (v.y - .05) * 1.0)); col += lerp(PALE, SPARK, .35) * (exp(-max(lamp, 0) * 9) * .55 + exp(-abs(lp.y) * 42) * exp(-abs(lp.x) * 1.5) * .55) * L; float sp = max(abs(v.y - .275) - .010, x - .66); col = lerp(col, SPARK, fl(sp, w)); 
    float beam = smoothstep(.10 + .5 * saturate(p.y - .35), 0, abs(abs(p.x) - .55 * k0 - .28 * saturate(p.y - .35))) * smoothstep(.36, .60, p.y); col += lerp(PALE, SPARK, .3) * beam * L * .40; float f = fbm(float2(p.x * 1.4 - t * .15, p.y * 3 + t * .05)); col += lerp(MAIN, PALE, .35) * smoothstep(.40, .85, f) * smoothstep(.15, .9, p.y) * (.25 + .35 * L * .6); return whole(q, col, p.x * .15 + p.y * .1);
}
// Black lines on pale ground, and whoever drew them is not done.
float4 skid(At q)
{
    float t = q.t * .55, w = px(); float2 p = q.p; float gr = noise(p * 60) * .5 + noise(p * 23) * .5; float3 col = lerp(lerp(MAIN, PALE, .30), MAIN, fbm(p * 1.3 + 3)) * (.80 + .22 * gr) * (.86 + .22 * low.x); { float2 v = turn(p, .35); float st = max(abs(v.y - .55) - .11, -9); col = lerp(col, step(.5, frac(v.x * 2.2 + .5 * step(.55, v.y))) > .5 ? PALE : lerp(SECOND, GROUND, .6), fl(st, w) * .75); } float2 c0 = 0, d0 = 0;
    // Where the car was, back along its way; the tyres follow with a slide.
    float2 best = 9; float mark = 9; float2 last = 0; [loop] for (int k = 0; k <= 30; k++) { float s = t - k * .10; float2 c = float2(1.18 * sin(s) + .22 * sin(s * 2.7 + 1), .56 * sin(s * 1.63 + .7) + .10 * sin(s * 3.9)); if (k == 0) { c0 = c; d0 = normalize(float2(1.18 * cos(s) + .594 * cos(s * 2.7 + 1), .9128 * cos(s * 1.63 + .7) + .39 * cos(s * 3.9))); } else { float2 a = last, b = c - last; float u = saturate(dot(p - a, b) / max(dot(b, b), 1e-5)); float side = length(p - a - b * u); if (side < mark) { mark = side; best.x = k - 1 + u; } } last = c; }
    { float m = abs(mark - .070) - .017 - .008 * noise(float2((t * 10 - best.x) * 1.6, 3)); col = lerp(col, lerp(INK, SECOND, .12), fl(m, w) * (.20 + .72 * (1 - best.x / 30)) * (.75 + .35 * gr)); }
    [unroll] for (int j = 1; j < 8; j++) { float s = t - j * .07; float2 c = float2(1.18 * sin(s) + .22 * sin(s * 2.7 + 1), .56 * sin(s * 1.63 + .7) + .10 * sin(s * 3.9)); float S = .12 + .046 * j; float2 u = p - c - .04 * j * float2(sin(j * 3), cos(j * 5)); [branch] if (dot(u, u) > 2.7 * S * S) continue; float n = fbm(u * 5 + j * 3 + t); float m = smoothstep(.1, .8, 1.0 - length(u) / S + (n - .5) * 1.3) * (1 - j / 8.0); col = lerp(col, lerp(lerp(PALE, SPARK, .25), SECOND, saturate(.7 - n + u.y / S * .3)), m * .55 * (.7 + .5 * low.x)); }
    float slip = .75 * sin(t * 1.7 + .4) + .25 * hit.x; float2 f = turn(d0, slip), v = float2(dot(p - c0, f), dot(p - c0, float2(-f.y, f.x))) / .30; float sh = length(max(abs(v - float2(.08, .10)) - float2(.36, .14), 0)) - .10; col = lerp(col, col * .35, smoothstep(.12, -.05, sh)); [unroll] for (int m = 0; m < 4; m++) { float2 u = v - float2(m < 2 ? .32 : -.32, m & 1 ? .225 : -.225); if (m < 2) u = turn(u, slip * .8); col = lerp(col, INK, fl((max(abs(u.x) - .085, abs(u.y) - .040)) * .3, w)); } float bd = length(max(abs(v) - float2(.40 - .10 * sq(v.y / .2), .125), 0)) - .10; float3 pt = lerp(MAIN, SPARK, .75); inked(col, lerp(pt, PALE, .25 * saturate(-v.y * 3 + .2)), bd * .30, .008); float cab = length(max(abs(v - float2(-.07, 0)) - float2(.13, .085), 0)) - .05; col = lerp(col, INK, fl(cab * .3, w)); col = lerp(col, lerp(pt, PALE, .15), fl((length(max(abs(v - float2(-.08, 0)) - float2(.055, .075), 0)) - .04) * .3, w)); col = lerp(col, PALE, fl(max(abs(abs(v.y) - .03) - .014, bd + .01) * .3, w) * (1 - fl(cab * .3, w))); col = lerp(col, INK, fl(max(abs(v.x + .47) - .030, abs(v.y) - .22) * .3, w)); float2 lg = v - float2(.48, 0); lg.y = abs(lg.y) - .15; col += PALE * step(0, lg.x) * exp(-sq(lg.y / (.05 + lg.x * .5))) * exp(-lg.x * 2.2) * (.35 + .6 * hit.x); col += SPARK * fronts(length(p - c0), 9) * .30; return whole(q, col, length(p) * .2);
}
// Behind an engine that was meant for the sky: diamonds stand in its flame.
float4 burner(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float power = .70 + .45 * low.x + .35 * hit.x; float2 c = float2(-view.z * .60, 0), v = p - c; v.y += .010 * sin(v.x * 13 - t * 22) * saturate(v.x); float3 col = night(q, .05 + .45 * abs(p.y)); { float row = floor(p.y * 26); float4 h = hash4(float2(row, 5)); float x = frac(p.x * (.14 + .2 * h.x) - t * (.9 + 1.4 * h.y) + h.z * 7); col += lerp(PALE, SPARK, h.w) * smoothstep(.5, .1, abs(frac(p.y * 26) - .5)) * smoothstep(.0, .3, x) * smoothstep(1, .9, x) * step(.62, h.w) * .35; } float x = max(v.x, 0), L = 2.6 * power; float R0 = .34; float wide = R0 * (1 + .10 * sin(x * 7.2 / (.8 + .2 * power))) * (1 - .55 * saturate(x / L)); float n = fbm(float2(x * 2.6 - t * 5, p.y * 6)) - .5; float y = abs(v.y) / (wide * (1 + n * .35 * saturate(x))); float fade = saturate(1.1 - x / L); float3 light = lerp(MAIN, SECOND, saturate(x / L)) * exp(-sq(y * 1.05)) * fade * 1.0 + lerp(SPARK, MAIN, saturate(x / L * 1.3)) * exp(-sq(y * 1.9)) * fade * 1.1 + MAIN * exp(-abs(v.y) * 2.1) * exp(-x * .6) * (.22 + .3 * low.x); 
    [unroll] for (int k = 0; k < 6; k++) { float X = .22 + k * .385 * (.88 + .16 * power); float2 u = float2(v.x - X, v.y); float s = 1 - k * .11; float d = abs(u.x) * .80 + abs(u.y) * 1.25; float I = (1 - k * .13) * (.55 + .55 * level((uint)(k * 4 + 1)) + .6 * hit.x); light += lerp(PALE, SPARK, .12 * k) * (smoothstep(.17 * s, .03, d) * 1.1 + exp(-d * 9) * .40) * I * step(X, L * 1.05); float cone = abs(abs(u.y) - R0 * .62 * s * saturate(1 - (abs(u.x)) / .20)); light += lerp(SPARK, PALE, .4) * exp(-cone * 45) * step(abs(u.x), .20) * I * .35; } light *= smoothstep(-.02, .02, v.x); light += lerp(PALE, SPARK, .3) * exp(-length(v * float2(1.2, 1)) * 5) * (.4 + .7 * hit.x); col += light;
    // The nozzle, petal beside petal.
    float2 e = p - c; float X = -e.x; float H = .40 + .20 * smoothstep(0, .75, X); float noz = max(abs(e.y) - H, -X); float a = asin(clamp(e.y / H, -1, 1)) / 3.14159 * 14; float pet = abs(frac(a) - .5); float sh = sqrt(saturate(1 - sq(e.y / H))); float3 m = lerp(lerp(SECOND, GROUND, .35), lerp(MAIN, PALE, .55), pow(saturate(sh * .8 + .25 * sin(e.y * 7 + 1)), 2)) * (.5 + .55 * sh); m *= 1 - .55 * smoothstep(.40, .47, pet); m = lerp(m, INK, smoothstep(.012, .004, abs(frac(X * 3.3) - .5) / 3.3 - .004) * .8); m += lerp(SPARK, PALE, .3) * exp(-X * 7) * (.55 + .8 * hit.x + .5 * low.x); col = lerp(col, m, fl(noz, w)); col = lerp(col, PALE, fl(max(abs(X - .008) - .010, abs(e.y) - .40), w)); return whole(q, col, x * .15 + abs(p.y) * .2);
}
// Wheels in wheels: every tooth finds its gap, and the beat gives the push.
float4 gears(At q)
{
    float t = q.t * .8 + .10 * own.x, w = px(); float2 p = q.p; float3 col = night(q, .15 + .4 * length(p)); { float2 g = p * 1.6 + 3; float2 c = (floor(g) + .5); float d = gear((g - c) / 1.0, .40, 14, (fmod(c.x + c.y, 2) < 1 ? 1 : -1) * t * .4) / 1.6; col = lerp(col, lerp(SECOND, GROUND, .35) * .85, fl(d, w * 2) * .8); col = lerp(col, night(q, .4), fl(length(g - c) / 1.6 - .15, w * 2)); }
    static const float4 W[6] = { float4(0, .06, .44, 24), float4(-.695, -.225, .275, 15), float4(.62, -.375, .275, 15), float4(1.255, .19, .513, 28), float4(-1.245, .345, .476, 26), float4(-.02, -.78, .33, 18) };
    [loop] for (int k = 0; k < 6; k++) { float2 v = p - W[k].xy; float R = W[k].z, n = W[k].w, r = length(v); [branch] if (r > R * 1.35 + .12) continue; float way = k == 1 || k == 2 || k == 5 ? -1 : 1, by = way * t * 9.0 / n + (way < 0 ? 3.14159 / n : 0), l = level((uint)(k * 4 + 1)); float d = gear(v, R * .93, n, by); float3 b = k % 3 == 0 ? MAIN : k % 3 == 1 ? lerp(SECOND, PALE, .50) : lerp(MAIN, SPARK, .75); col *= 1 - .50 * smoothstep(.07, -.01, gear(v - float2(.02, .035), R * .93, n, by)); float a = atan2(v.y, v.x); float an = .5 + .5 * sin(a * 2 + .9), br = noise(float2(r * 90, 2)) * .16; float3 m = b * (.48 + .55 * an + br); m += PALE * pow(an, 6) * .30; float e = saturate((d + .016) / .016); m = lerp(m, lerp(b, PALE, .6), smoothstep(.018, .008, abs(d + .010))); col = lerp(col, m, fl(d, w)); float id; float N = k % 2 ? 5 : 6; float2 s = spoke(v, N, -by * N / TAU, id); float hole = max(max(R * .34 - r, r - R * .74), (.060 * R / .44 + .0) - (abs(abs(s.x) - s.y * tan(3.14159 / N)) * cos(3.14159 / N))); hole = max(max(R * .34 - r, r - R * .74), abs(s.x) - s.y * tan(3.14159 / N) + .055); float on = level((uint)(id * 4 + k)); col = lerp(col, lerp(INK, SPARK, .06 + .55 * sq(on) + .35 * hit.x * on), fl(hole, w)); col = lerp(col, lerp(b, PALE, .55), ln_(hole, .005, w) * .7); col = lerp(col, lerp(SECOND, PALE, .25 + .5 * an), fl(r - R * .22, w)); col = lerp(col, INK, fl(r - R * .09, w)); col += SPARK * exp(-abs(d) * 26) * (.05 + .30 * l + .15 * hit.x); }
    // Where they meet, sparks.
    [unroll] for (int j = 0; j < 4; j++) { float2 c = j == 0 ? float2(-.42, -.11) : j == 1 ? float2(.38, -.20) : j == 2 ? float2(.81, -.14) : float2(-.93, .02); float2 v = p - c; float I = saturate(hit.x * 1.3 - .15) * (.6 + .5 * level((uint)(j * 6))); col += lerp(PALE, SPARK, .4) * exp(-length(v) * 15) * I; float a = atan2(v.y, v.x) / TAU * 26, f = abs(frac(a) - .5); float h = hash(float2(floor(a), j + floor(hit.w) % 50)); col += lerp(PALE, SPARK, .3) * smoothstep(.10, 0, f) * smoothstep(.10 + .32 * h, .0, length(v)) * step(.5, h) * I * 1.3; } return whole(q, col, length(p) * .25 + t * .03);
}
// Flames as they are painted on doors, tongue over tongue, and these ones move.
float4 hotrod(At q)
{
    float t = q.t, w = px(); float2 p = q.p; float3 back = lerp(lerp(SECOND, GROUND, .55), SECOND, saturate(.5 - p.y * .5)); float gls = exp(-sq((p.y + .55 - .10 * sin(p.x * 1.2 + t * .2)) * 5)); float3 col = back * (.62 + .35 * low.x) + lerp(MAIN, PALE, .5) * gls * .30; { float2 f = p * 240; col += lerp(PALE, MAIN, .4) * step(.988, hash(floor(f * .5))) * .35; }
    [loop] for (int k = 5; k >= 0; k--) { float N = 1.9 + .28 * k, y = p.y * N + k * 1.37 + .10 * sin(t * .6 + k), i = floor(y), f = frac(y) - .5; float4 h = hash4(float2(i, k + 31)); float l = level((uint)(h.x * 24)); float X = (p.x + view.z) / (2 * view.z); float len = (.34 + .42 * h.y) * (.78 + .50 * l + .18 * hit.x) + .10 * (5 - k) * 0 + .06 * k; float u = X / len; float wv = .30 * sin(u * 4.2 + h.z * 6.28 - t * 1.7) * u + .10 * sin(u * 9 - t * 3.1 + k); float wd = .50 * pow(saturate(1 - u), .62) * (.90 + .35 * sin(u * 5.2 + h.w * 6 + t * .8)); wd = min(wd, .485 + .06 * saturate(1 - u * 5) - abs(wv) * .55); float d = (abs(f - wv * .55) - wd) / N * .8; if (u > 1) d = max(d, (u - 1) * len * 2); float2 hk = float2(X - len * .55, (f - wv * .55 - wd * .9 * (h.w > .5 ? 1 : -1)) / N); float x = k / 5.0; float3 A = k % 2 ? SPARK : MAIN, B = k % 2 ? lerp(PALE, SPARK, .25) : lerp(MAIN, SPARK, .8); float3 b = lerp(B, A, saturate(u * 1.15)); b *= lerp(.95, .80 + .30 * l, saturate(u * 2.5 - .2)); col *= 1 - .45 * smoothstep(.045, -.01, d - .010); col = lerp(col, lerp(PALE, MAIN, .15), fl(d - .013, w)); col = lerp(col, INK, fl(d - .005, w)); col = lerp(col, b, fl(d, w)); float sh = saturate(.5 - f / max(wd, .05) * .5); col += PALE * fl(d + .010, w) * pow(sh, 7) * .38; }
    col += lerp(SPARK, PALE, .3) * exp(-(p.x + view.z) * 1.6) * (.18 + .55 * hit.x); col += PALE * exp(-abs(p.x + p.y * .5 - (frac(t * .11) * 6 - 3)) * 9) * .22; return whole(q, col, p.x * .18 + t * .02);
}
// Through the halls of a palace, arch after arch, with lamps between them and a floor that mirrors it all.
float4 palace(At q)
{
    FLAT_OUT float t = q.t * .62, at_ = frac(t), n0 = floor(t); float2 p = q.p; float floor_ = .52, mir = 0; float w = px(); [branch] if (p.y > floor_) { mir = 1; float s = p.y - floor_; p.y = floor_ - s * .92; p.x += .010 * sin(s * 60 + q.t * 2) * (1 + 2 * low.x); } p.x += .08 * sin(q.t * .17);
    float3 col = lerp(SPARK, PALE, .45) * (1.15 + .5 * hit.x), glow_ = 0; float far = 1;
    // From the far end to here, each one laid over what is behind it.
    [loop] for (int i = 11; i >= 0; i--)
    {
        float z = (i + 1 - at_) * .62 + .16, n = n0 + i, l = level((uint)fmod(n * 5, 24)), fog = exp(-z * .30), near = smoothstep(.16, .50, z); float2 v = float2(p.x + .10 * sin((t + z) * .5) / z * 0, p.y - .10) * z; float a = w * z, top = -.42, id;
        // The opening: a round top made of small bows, on two pillars.
        float2 c = v - float2(0, top); float ang = atan2(c.x, -c.y), R = .62 + .055 * abs(cos(ang * 4.5)) + .16 * exp(-abs(ang) * 5); float open_ = v.y < top ? length(c) - R : max(abs(v.x) - .62, -9); float wall = -open_;
        float3 tint_ = lerp(lerp(SECOND, MAIN, .35 + .30 * fmod(n, 2)), GROUND, .25); float3 st = tint_ * (.40 + .55 * l + .25 * low.x); float2 g = v * 7; float2 gi = abs(frac(g) - .5); float orn = min(abs(gi.x + gi.y - .36), abs(length(gi) - .17)); st = lerp(st, lerp(SPARK, MAIN, .4) * (.55 + .6 * l), smoothstep(.055 + a * 7, .02, orn) * smoothstep(.10, .16, open_) * .75 * saturate(1.4 - a * 40)); st += lerp(SPARK, PALE, .4) * (ln_(open_ - .028, .010, a) + ln_(open_ - .070, .005, a) * .8) * (.60 + .9 * l + .5 * hit.x); st += SPARK * exp(-max(open_, 0) * 9) * (.16 + .30 * low.x); st *= lerp(1, .55, saturate(open_ * .9)); st = lerp(lerp(SPARK, MAIN, .45) * .9, st, fog);
        col = lerp(col, st, fl(wall, a) * near);
        // A lamp hangs in every arch.
        float2 b = v - float2(.04 * sin(q.t * .9 + n), -.60); float lamp = oval(b, float2(.050, .070)); col = lerp(col, lerp(SPARK, PALE, .6) * 1.25, fl(lamp, a) * near); col = lerp(col, lerp(GROUND, SPARK, .4), ln_(b.x, .004, a) * step(b.y, -.06) * step(open_, 0) * near); col += lerp(SPARK, PALE, .25) * exp(-length(b) * 6.5) * (.30 + .95 * l + .5 * hit.x) * near * fog;
    }
    [branch] if (mir > .5) { float s = q.p.y - floor_, z = .5 / (s + .06); float2 g = float2(q.p.x * z * 1.6, z * 3.0 + t * 1.9); float2 c = floor(g); float chk = fmod(abs(c.x + c.y), 2); float sharp_ = saturate(1.3 - z * .22); col = lerp(col * lerp(1, .62 + .30 * chk, sharp_), lerp(GROUND, SECOND, .5), .30) + SPARK * .10 * low.x; }
    return float4(any_(tame(col), length(q.p) * .25 - t * .05), 1) * q.full;
}
// Down there it is dark, the walls are made of large dots, and the torches flare with the bass.
float4 dungeon(At q)
{
    FLAT_OUT float P = 118, t = q.t * .85; float2 p = (floor(q.p * P) + .5) / P; float3 o = float3(.5 + .16 * sin(t * .5), 1.05 + .035 * abs(sin(t * 3.0)), t * 1.25), d = look_(p, .035 * sin(t * .5), .42 * sin(t * .27) + .12 * sin(t * .61)); float2 cell = floor(o.xz), s = d.xz >= 0 ? 1 : -1, inv = 1 / (abs(d.xz) + 1e-5), next = (d.xz >= 0 ? cell + 1 - o.xz : o.xz - cell) * inv; float z = 0; bool side_ = false, on = false;
    // Straight on it is always open; what is beside it may be a wall or a room.
    [loop] for (int i = 0; i < 26; i++) { if (next.x < next.y) { z = next.x; cell.x += s.x; next.x += inv.x; side_ = true; } else { z = next.y; cell.y += s.y; next.y += inv.y; side_ = false; } if (abs(cell.x) > .5 && (hash(cell + 40) < .60 || abs(cell.x) > 3.5)) { on = true; break; } }
    float H = 2.1, flat_ = d.y > 0 ? (H - o.y) / d.y : o.y / max(-d.y, 1e-4); float3 n; float2 uv; bool wall = on && z < flat_; float zz = wall ? z : flat_; float3 at_ = o + d * zz; if (wall) { n = side_ ? float3(-s.x, 0, 0) : float3(0, 0, -s.y); uv = float2(side_ ? at_.z : at_.x, at_.y); } else { n = float3(0, d.y > 0 ? -1 : 1, 0); uv = at_.xz; }
    float2 g = floor(uv * 16) / 16 + 1.0 / 32; float2 b = g * float2(2, 4); b.x += .5 * fmod(abs(floor(b.y)), 2); float2 f = frac(b), bi = floor(b); float4 r = hash4(bi + (wall ? cell * 3 : 5)); float grain = hash(floor(uv * 16) + 3); float3 tex = lerp(lerp(GROUND, SECOND, .75), MAIN, .18 + .25 * r.x) * (.72 + .35 * grain); float joint_ = step(f.x, .10) + step(f.y, .16); if (!wall) { float2 k = floor(uv * 2); joint_ = step(frac(uv.x * 2), .08) + step(frac(uv.y * 2), .08); tex = lerp(GROUND, SECOND, d.y > 0 ? .45 : .70) * (.65 + .30 * grain + .2 * hash(k)); } tex *= joint_ > .5 ? .42 : 1; tex = lerp(tex, lerp(SECOND, SPARK, .3), step(.90, hash(floor(uv * 8) + 9)) * step(uv.y, .5) * (wall ? .6 : 0));
    // Torches on both sides, every third step.
    float3 light = lerp(MAIN, SECOND, .5) * .16; [unroll] for (int k = 0; k < 6; k++) { float zi = (floor(o.z / 3) + k) * 3 + .5; float sd = fmod(abs(floor(o.z / 3) + k), 2) < 1 ? -.02 : 1.02; float3 L = float3(sd, 1.32, zi); float l = level((uint)(hash(float2(zi, 1)) * 24)), flick = .8 + .2 * sin(q.t * 9 + zi * 5), on_ = flick * (.55 + .9 * l + .55 * hit.x + .35 * low.x); float3 v = L - at_; float dd = dot(v, v); light += lerp(SPARK, PALE, .25) * on_ * (.25 + .75 * saturate(dot(n, v) / sqrt(dd + .01) + .25)) / (1 + dd * 1.35) * 2.1; }
    float3 col = tex * light * 1.75; col = lerp(lerp(GROUND, SECOND, .15) * .35, col, exp(-zz * .11));
    [unroll] for (int j = 5; j >= 0; j--) { float zi = (floor(o.z / 3) + j) * 3 + .5, sd = fmod(abs(floor(o.z / 3) + j), 2) < 1 ? .05 : .95; float3 v = float3(sd, 1.32, zi) - o; float along = dot(v, d); [branch] if (along < .25 || along > zz + .15) continue; float2 m = float2(dot(v - d * along, normalize(cross(float3(0, 1, 0), d))), (o + d * along).y - 1.32); m = floor(m * 26) / 26; float l = level((uint)(hash(float2(zi, 1)) * 24)), tall = .16 + .16 * l + .06 * hit.x, fy = saturate(m.y / tall + .1), wd = .075 * (1 - fy) * (.8 + .5 * hash(float2(floor(q.t * 9), floor(m.y * 26)))); col = lerp(col, lerp(GROUND, SECOND, .3), step(abs(m.x), .022) * step(-.22, m.y) * step(m.y, 0)); col = lerp(col, abs(m.x) < wd * .5 ? PALE : lerp(SPARK, MAIN, .2), step(abs(m.x), wd) * step(-.02, m.y) * step(m.y, tall)); col += lerp(SPARK, MAIN, .3) * exp(-length(m - float2(0, .06)) * 3.2) * (.10 + .30 * l + .22 * hit.x); }
    return float4(any_(tame(col), zz * .04 + uv.y * .12), 1) * q.full;
}
// Over a land of cubes, with trees, lakes and snow, that rises where the song is loud.
float land_(float2 c, out float l) { float n = noise(c * .055) * .62 + noise(c * .13 + 9) * .28 + noise(c * .31 + 4) * .10; l = level((uint)(hash(floor(c / 5)) * 24)); return floor(pow(n, 1.6) * 17 + l * 1.7 * step(.42, n)); }
float4 voxels(At q)
{
    FLAT_OUT float t = q.t * .85; float3 o = float3(5 * sin(t * .13), 10.5 + 1.0 * sin(t * .21), t * 5.2), d = look_(q.p, .10 * sin(t * .23), .28 * sin(t * .17)); d.yz = turn(d.yz, .40); float up_ = saturate(d.y * 2.2 + .25); float3 bg = lerp(lerp(PALE, MAIN, .30), lerp(MAIN, SECOND, .6), up_); { float2 s = d.xy / max(d.z, .05) - float2(.35, .10); float m = max(abs(s.x), abs(s.y)); bg = lerp(bg, lerp(SPARK, PALE, .55), fl(m - .11, .004)); bg += SPARK * exp(-max(m - .11, 0) * 5) * (.18 + .30 * low.x); } float3 col = bg;
    const float most = 10.4, sea = 2; float skip_ = d.y < 0 ? max((o.y - most) / -d.y, 0) : 0; [branch] if (d.y < -.02)
    {
        float3 a0 = o + d * skip_; float2 cell = floor(a0.xz), s = d.xz >= 0 ? 1 : -1, inv = 1 / (abs(d.xz) + 1e-5), next = (d.xz >= 0 ? cell + 1 - a0.xz : a0.xz - cell) * inv + skip_; float z = skip_, end = (o.y - sea) / -d.y, h = 0, l = 0; float3 n = float3(0, 1, 0); bool on = false; float tree = 0;
        [loop] for (int i = 0; i < 74; i++)
        {
            h = land_(cell, l); float4 r = hash4(cell + 13); tree = step(.94, r.x) * step(3, h) * step(h, 8); float top = h + tree * (2 + floor(r.y * 1.5)); float y_in = o.y + d.y * z; float out_ = min(next.x, next.y), y_out = o.y + d.y * out_; if (y_in < top) { on = true; break; } if (y_out < top) { z = (o.y - top) / -d.y; n = float3(0, 1, 0); on = true; break; } if (out_ > end || out_ > 62) break; if (next.x < next.y) { z = next.x; cell.x += s.x; next.x += inv.x; n = float3(-s.x, 0, 0); } else { z = next.y; cell.y += s.y; next.y += inv.y; n = float3(0, 0, -s.y); }
        }
        float zz = on ? z : end; float3 p = o + d * zz;
        [branch] if (on) { float grain = hash(floor(p.xz * 4 + p.y * 3) + floor(p.y * 4)); bool leaf_s = tree > .5 && p.y > h + .9; float3 b = leaf_s ? lerp(SPARK, MAIN, .35) : tree > .5 && p.y > h ? lerp(GROUND, SECOND, .7) : h > 8 ? PALE : h > 5 ? lerp(SECOND, PALE, .25) : h < 3 ? lerp(SPARK, PALE, .45) : lerp(MAIN, SPARK, .22); if (n.y < .5 && !leaf_s && tree < .5) b = lerp(b, lerp(SECOND, GROUND, .35), step(p.y, h - .25) * .75); b *= .84 + .24 * grain; b *= n.y > .5 ? 1.04 : abs(n.x) > .5 ? .70 : .52; float2 u = n.y > .5 ? abs(frac(p.xz) - .5) : abs(frac(float2(n.x != 0 ? p.z : p.x, p.y)) - .5); b *= 1 - .20 * smoothstep(.42, .5, max(u.x, u.y)) * exp(-zz * .05); col = b + SPARK * sq(l) * (n.y > .5 ? .42 : .10) * step(tree, .5); }
        else { float2 g = floor(p.xz * 2) / 2; float w = noise(g * .9 + q.t * .5); col = lerp(lerp(SECOND, MAIN, .45), lerp(PALE, MAIN, .3), .20 + .45 * step(.62, w)); col = lerp(col, bg, .30); }
        float wave = exp(-sq((frac(length(p.xz - o.xz) * .03 - time.y * .22) - .5) * 9)); col += lerp(SPARK, PALE, .3) * wave * (.10 + .28 * hit.x); col = lerp(bg, col, exp(-zz * zz * .00062));
    }
    [unroll] for (int k = 0; k < 1; k++) { float zc = (15.5 - o.y) / max(d.y, .02); float2 c = floor((o.xz + d.xz * zc) / 3 + float2(q.t * .3, 0)); if (d.y > .02 && noise(c * .30) > .56) col = lerp(col, PALE, .80 * exp(-zc * .011)); }
    return float4(any_(tame(col), q.p.y * .25 + .1), 1) * q.full;
}
// Riders on a dark plain draw walls of light behind them and turn only at right angles.
float4 trails(At q)
{
    FLAT_OUT float t = q.t * .9; float3 o = float3(1.6 * sin(t * .19), 2.5 + .5 * sin(t * .27), t * 3.1), d = look_(q.p, .16 * sin(t * .23), .20 * sin(t * .19)); d.yz = turn(d.yz, .24); float3 bg = lerp(lerp(SECOND, MAIN, .45), GROUND, saturate(d.y * 2.6 + .30)) * .85; bg += SPARK * exp(-abs(d.y) * 14) * (.30 + .5 * low.x); { float a = atan2(d.x, d.z) * 9, l = level((uint)(abs(frac(a * .16) - .5) * 47)); bg += lerp(MAIN, SPARK, .4) * step(abs(frac(a) - .5), .38) * smoothstep(.012, .0, d.y - .02 - .20 * l) * step(0, d.y) * .55; } float3 col = bg, light = 0; float shut = 1;
    // The wall is made of slices, from its top down to the ground.
    [loop] for (int i = 0; i < 9; i++)
    {
        float y = .66 - i * .0825, z = (o.y - y) / max(-d.y, 1e-4); [branch] if (d.y > -.004 || z > 60) break; float2 g = o.xz + d.xz * z; float fog = exp(-z * .045), aa = .012 + z * .0035; bool floor_ = i == 8;
        [branch] if (floor_) { float2 v = abs(frac(g) - .5); float ln0 = smoothstep(.5 - .02 - aa * 1.2, .5, max(v.x, v.y)); float wave = exp(-sq((frac(g.y * .045 - q.t * .30) - .5) * 8)); float3 f = lerp(GROUND, SECOND, .35) * .7 + lerp(MAIN, SPARK, .25) * ln0 * (.40 + .9 * wave * (.4 + hit.x) + .4 * low.y); col = lerp(col, lerp(bg, f, fog), shut); }
        [unroll] for (int k = 0; k < 5; k++)
        {
            float4 h = hash4(float2(k, 9)); float span = 5 + floor(h.x * 4), row = floor(g.y / span), a0 = floor((hash(float2(row, k)) - .5) * 11), a1 = floor((hash(float2(row + 1, k)) - .5) * 11), f = g.y - row * span, head = o.z + 9 + 15 * h.y + 4 * sin(t * .4 + k * 2); [branch] if (g.y > head) continue; float dl = abs(g.x - a0); if (f > span - 2 * aa - .10) dl = min(dl, max(max(min(a0, a1) - g.x, g.x - max(a0, a1)), 0) + abs(f - span + .05)); float on = smoothstep(.045 + aa, .045 - aa * .3, dl), l = band((uint)k % 5), top = i == 0 ? 1 : 0; float3 tint_ = k % 3 == 0 ? SPARK : k % 3 == 1 ? lerp(MAIN, PALE, .3) : PALE; float back = saturate(1 - (head - g.y) * .035);
            light += tint_ * on * shut * fog * (top ? 1.25 : .22 + .26 * l) * (.45 + .75 * back + .5 * hit.x); if (floor_) light += tint_ * exp(-dl * 3.2) * fog * shut * (.16 + .45 * l) * back; float rider = length(float2(g.x - a0, (g.y - head) * .6)); light += PALE * exp(-rider * 6) * shut * .30 * fog; shut *= 1 - .22 * on;
        }
    }
    return float4(any_(tame(col * .92 + light), d.x * .4 + q.t * .03), 1) * q.full;
}
// A cube with holes, whose rest has holes, whose rest has holes. One can fly through it.
float holes(float3 p, out float lv) { float d = -9, P = 2; lv = 0; [unroll] for (int i = 0; i < 4; i++) { float3 a = abs(frac(p / P) - .5) * P; float h = P / 6 - min(max(a.x, a.y), min(max(a.y, a.z), max(a.x, a.z))); if (h > d) { d = h; lv = i; } P /= 3; } return d; }
float4 sponge(At q)
{
    FLAT_OUT float t = q.t * .42; float3 o = float3(1 + .14 * sin(t * .7), 1 + .14 * cos(t * .53), t * 1.6), d = look_(q.p, t * .16, .34 * sin(t * .33)); d.yz = turn(d.yz, .22 * sin(t * .41)); float z = .02, m = 1, lv = 0, halo = 0; bool on = false; float3 p = o; [loop] for (int i = 0; i < 64; i++) { p = o + d * z; m = holes(p, lv); if (m < .0011 * z + .0004) { on = true; break; } halo += .012 * exp(-m * 16); z += m * .92; if (z > 13) break; }
    float3 bg = lerp(lerp(SPARK, PALE, .45), MAIN, saturate(length(q.p) * .8)) * (.75 + .45 * low.x + .35 * hit.x), col = bg; [branch] if (on) { float x; const float2 e = float2(.0012, 0); float3 n = normalize(float3(holes(p + e.xyy, x), holes(p + e.yxy, x), holes(p + e.yyx, x)) - m + 1e-7); float l = level((uint)(frac(p.z * .12 + lv * .21) * 24)); float3 b = lv < .5 ? lerp(SECOND, MAIN, .35) : lv < 1.5 ? MAIN : lv < 2.5 ? lerp(MAIN, SPARK, .6) : lerp(SPARK, PALE, .4); b *= .30 + .42 * saturate(.5 + .5 * dot(n, normalize(float3(.4, .8, -.5)))) + .35 * saturate(-dot(n, d)); float s; float occ = saturate(holes(p + n * .09, s) / .09) * .6 + .4; b *= occ; float run = exp(-sq((frac(p.z * .16 - time.y * .32) - .5) * 9)); b += lerp(SPARK, PALE, .4) * (run * (.30 + .7 * hit.x) + sq(l) * .45) * (lv > .5 ? 1 : .35); col = lerp(bg, b, exp(-z * z * .021)); }
    return float4(any_(tame(col + SPARK * halo * (.25 + .5 * low.x)), z * .10 + lv * .13), 1) * q.full;
}
// Rings that are linked and twisted, one through the other, on their way to nowhere.
float ringd(float3 p, float n, out float a2) { if (fmod(abs(n), 2) > .5) p.xy = p.yx * float2(1, -1); float a = atan2(p.z, p.x), r = length(p.xz) - 1.02; float2 c = turn(float2(r, p.y), a * 1.5 + time.x * .35 + n); a2 = a; float2 e = abs(c) - float2(.205, .070); return length(max(e, 0)) + min(max(e.x, e.y), 0) - .035; }
float links(float3 p, out float n, out float a) { float x = p.z / 1.32, i = floor(x); float a1, a2; float d1 = ringd(float3(p.x, p.y, (x - i - .0) * 1.32), i, a1), d2 = ringd(float3(p.x, p.y, (x - i - 1) * 1.32), i + 1, a2); if (d1 < d2) { n = i; a = a1; return d1; } n = i + 1; a = a2; return d2; }
float4 linked(At q)
{
    FLAT_OUT float t = q.t * .5; float3 o = float3(2.7 * sin(t * .37), 1.5 * sin(t * .29) + .6, t * 2.3), at_ = float3(0, 0, o.z + 3.2), f = normalize(at_ - o), rr = normalize(cross(float3(.15 * sin(t * .3), 1, 0), f)), up = cross(f, rr), d = normalize(f * 1.45 + rr * q.p.x - up * q.p.y); float r = length(q.p); float3 bg = lerp(lerp(MAIN, SECOND, saturate(.25 + r * .6)), GROUND, saturate(r * .7 - .30)) * (.85 + .3 * low.x); float fl0 = fbm(q.p * 1.5 + float2(t * .3, -t * .2)); bg += lerp(SPARK, MAIN, .5) * sq(fl0) * .38; float3 col = bg; float z = .3, m = 1, n = 0, a = 0, halo = 0; bool on = false; float3 p = o; [loop] for (int i = 0; i < 60; i++) { p = o + d * z; m = links(p, n, a); if (m < .0012 * z) { on = true; break; } halo += .013 * exp(-m * 9); z += m * .78; if (z > 15) break; }
    [branch] if (on) { float x, y; const float2 e = float2(.0022, 0); float3 nn = normalize(float3(links(p + e.xyy, x, y), links(p + e.yxy, x, y), links(p + e.yyx, x, y)) - m + 1e-7), w = reflect(d, nn); float l = level((uint)(fmod(abs(n) * 5, 24))), edge = pow(1 - saturate(-dot(nn, d)), 3), run = frac(a / TAU * 3 - q.t * .35 + n * .3); float3 tint_ = fmod(abs(n), 3) < 1 ? MAIN : fmod(abs(n), 3) < 2 ? SPARK : lerp(SECOND, PALE, .35); col = lerp(sky(w), tint_, .48) * (.40 + .55 * saturate(dot(nn, normalize(float3(.4, .8, -.4))) * .6 + .5) + .30 * l); col += PALE * edge * .55 + lerp(SPARK, PALE, .5) * exp(-sq((run - .5) * 9)) * (.20 + 1.0 * l + .5 * hit.x); col = lerp(bg, col, exp(-z * z * .010)); }
    return float4(any_(tame(col + SPARK * halo * (.35 + .7 * low.x)), on ? n * .13 + a / TAU : r * .25 + .1), 1) * q.full;
}
// Down in the rock crystals grow, and light runs through them as the song does.
float cave_(float3 p, out float k) { p.xy -= float2(.55 * sin(p.z * .31), .40 * cos(p.z * .23)); float a = atan2(p.y, p.x), r = length(p.xy); float rock = 1.45 - r + .055 * (sin(a * 3 + 1.7 * sin(p.z * 1.1)) + sin(a * 5 - p.z * 2.3)) + .10 * abs(frac(p.z * 1.1 + a) - .5); float z = p.z * .85, i = floor(z); float d = 9; k = 0; [branch] if (rock > 1.35) return (rock - 1.15) * .72; [unroll] for (int j = 0; j < 2; j++) { float4 h = hash4(float2(i, j + 5)); float b = h.x * TAU + j * 3.1; float3 u = float3(turn(p.xy, -b), (z - i - .5 - (h.y - .5) * .3) / .85); u.x = 1.52 - u.x; u.xz = turn(u.xz, (h.z - .5) * .9); float3 e = float3(u.x, turn(u.yz, h.w * 3)); float hx = max(abs(e.y) * .866 + abs(e.z) * .5, abs(e.z)), wd = .085 + .10 * h.w, len = .55 + .55 * h.z; float c = max(hx - wd * saturate((len - e.x) * 2.6), e.x - len); [unroll] for (int s = 0; s < 2; s++) { float3 e2 = float3(turn(u.xy - float2(0, s ? .20 : -.20), s ? -.45 : .45), u.z); float h2 = max(abs(e2.y) * .866 + abs(e2.z) * .5, abs(e2.z)); c = min(c, max(h2 - wd * .62 * saturate((len * .62 - e2.x) * 3), e2.x - len * .62)); } d = min(d, c); } k = d < rock ? 1 : 0; return min(d * .72, rock * .7); }
float4 cave(At q)
{
    FLAT_OUT float t = q.t * .85; float3 o = float3(.55 * sin(t * .31), .40 * cos(t * .23), t), d = look_(q.p, .20 * sin(t * .21), .15 * cos(t * .31)); float z = .05, m = 1, k = 0, halo = 0; bool on = false; float3 p = o; [loop] for (int i = 0; i < 46; i++) { p = o + d * z; m = cave_(p, k); if (m < .0022 * z) { on = true; break; } halo += k * .024 * exp(-m * 13); z += m * 1.08; if (z > 10) break; }
    float3 bg = lerp(SPARK, PALE, .35) * (.55 + .5 * low.x + .4 * hit.x), col = bg; [branch] if (on) { float x; const float2 e = float2(.002, 0); float3 n = normalize(float3(cave_(p + e.xyy, x), cave_(p + e.yxy, x), cave_(p + e.yyx, x)) - m + 1e-7); float id = floor(p.z * .85), l = level((uint)(hash(float2(id, 5)) * 24)); float run = exp(-sq((frac(p.z * .13 - time.y * .28) - .5) * 8)); [branch] if (k > .5) { float edge = pow(1 - saturate(-dot(n, d)), 2); float3 tint_ = hash(float2(id, 8)) < .5 ? SPARK : lerp(MAIN, PALE, .3); col = lerp(tint_ * (.50 + .75 * l), sky(reflect(d, n)), .32) * (.55 + .65 * saturate(dot(n, normalize(float3(-.4, .8, -.5))) * .5 + .5)); col += lerp(tint_, PALE, .55) * (edge * .65 + run * (.35 + .6 * hit.x) + sq(l) * .45); } else { float g = noise(p.zx * 5) * .5 + noise(p.zy * 9) * .5; col = lerp(lerp(GROUND, SECOND, .55 + .3 * g), MAIN, .18) * (.35 + .55 * saturate(dot(n, -d))) * (.7 + .5 * g); float vein = abs(noise(p.zy * 2.3 + p.x) - .5); col += lerp(SPARK, MAIN, .3) * smoothstep(.035, .0, vein) * (.18 + .75 * run + .5 * l); } col = lerp(bg * .8, col, exp(-z * z * .020)); }
    return float4(any_(tame(col + lerp(SPARK, MAIN, .3) * halo * (.45 + .8 * low.x)), p.z * .06 + k * .2), 1) * q.full;
}
// Sand under two moons, and the wind draws its lines.
float dune(float2 p) { float x = p.x * .16 + .55 * noise(p * .11), y = p.y * .12; float a = noise(float2(x * 1.4, y * 1.6)), r = 1 - abs(2 * noise(float2(x * 1.1 + 5, y * 1.9 + a)) - 1); return r * r * 1.9 + a * .9; }
float4 dunes(At q)
{
    FLAT_OUT float t = q.t * .75; float3 o = float3(1.5 * sin(t * .11), 0, t * 1.7); o.y = 3.15 + .20 * sin(t * .27); float3 d = look_(q.p, .05 * sin(t * .17), .24 * sin(t * .13)); d.y -= .06; float up = saturate(d.y * 1.6 + .02); float3 bg = lerp(lerp(SPARK, MAIN, .35), lerp(SECOND, GROUND, .45), pow(up, .55)); float2 s = d.xy / max(d.z, .05); float m1 = length(s - float2(.42, .36)) - .185 - .008 * low.x, m2 = length(s - float2(.10, .53)) - .055; { float4 h = hash4(floor(s * 26)); bg += PALE * step(.90, h.x) * exp(-length(frac(s * 26) - .5 - (h.yz - .5) * .6) * 9) * up * (.6 + 1.3 * high.x * h.w); } bg += lerp(MAIN, PALE, .5) * (exp(-max(m1, 0) * 5) * .42 + exp(-max(m2, 0) * 12) * .30) * (.7 + .6 * low.x); bg = lerp(bg, lerp(PALE, MAIN, .14 + .30 * smoothstep(.35, .75, noise(s * 13))), fl(m1, .004)); bg = lerp(bg, lerp(SPARK, PALE, .4), fl(m2, .004)); float veil = fbm(float2(s.x * 1.5 - t * .05, s.y * 7)); bg = lerp(bg, lerp(MAIN, PALE, .3), smoothstep(.55, .75, veil) * .35 * step(0, d.y)); float3 col = bg;
    [branch] if (d.y < -.006) { float z = max((o.y - 2.8) / -d.y, .5), was = z * .98; bool on = false; float3 p = o; [loop] for (int i = 0; i < 48; i++) { if (z > 46) break; p = o + d * z; float h = p.y - dune(p.xz); if (h < .004 * z) { on = true; break; } was = z; z += max(h * .62, .016 * z); } [branch] if (on) { [unroll] for (int k = 0; k < 4; k++) { float mid = (was + z) * .5; p = o + d * mid; if (p.y < dune(p.xz)) z = mid; else was = mid; } p = o + d * z; float e = .02 + .004 * z; float3 n = normalize(float3(dune(p.xz - float2(e, 0)) - dune(p.xz + float2(e, 0)), 2 * e, dune(p.xz - float2(0, e)) - dune(p.xz + float2(0, e)))); float rp = sin((p.x * 1.0 + p.z * 5.5 + 2.2 * noise(p.xz * 1.1)) * 3.2 - q.t * .9) * saturate(1.15 - z * .11); n = normalize(n + float3(.04, 0, .17) * rp); float lit = saturate(dot(n, normalize(float3(.62, .42, .55)))), l = level((uint)(frac(length(p.xz - o.xz) * .035 - q.t * .05) * 24)); col = lerp(lerp(SECOND, GROUND, .25), lerp(SPARK, MAIN, .45), pow(lit, .8)) * (.42 + .85 * lit); float g = hash(floor(p.xz * 60)); col += PALE * step(.985, g) * lit * exp(-z * .16) * (.4 + 1.4 * high.x); col += PALE * pow(saturate(dot(reflect(d, n), normalize(float3(.42, .36, 1)))), 18) * .40; float wave = exp(-sq((frac(length(p.xz - o.xz) * .045 - time.y * .20) - .5) * 9)); col += lerp(SPARK, PALE, .4) * wave * (.08 + .32 * hit.x + .20 * l); col = lerp(bg, col, exp(-z * z * .0011)); } }
    float2 v = float2(q.p.x * 1.1 - q.t * .9, q.p.y * 8 + 1.1 * sin(q.p.x * 1.6 + t)); float dust_ = noise(v) * noise(v * 2.3 + 4); col += lerp(SPARK, PALE, .4) * dust_ * smoothstep(-.10, .55, q.p.y) * (.20 + .50 * low.y); return float4(any_(tame(col), q.p.y * .28 + up * .2), 1) * q.full;
}
// A road along the rocks by night, and the lamps of the car find it.
float rock_(float2 p, float x0) { float k = smoothstep(1.15, 3.6, abs(p.x - x0)); return k <= 0 ? 0 : k * (1.4 + 3.4 * noise(p * .30 + (p.x > x0 ? 0 : 30)) + 1.0 * noise(p * .9)) * (p.x > x0 ? 1 : .30); }
float bent(float z) { return 1.5 * sin(z * .10) + .9 * sin(z * .23 + 1); }
float4 canyon(At q)
{
    FLAT_OUT float t = q.t * 4.2; float X0 = bent(t); float3 o = float3(X0 + .12 * sin(q.t * .6), .72 + .012 * sin(time.y * 19) * (1 + low.x), t); float yaw = (bent(t + 4) - X0) / 4; float3 d = look_(q.p, -yaw * .22, -yaw * .85); d.y -= .05; float up = saturate(d.y * 1.5); float3 bg = lerp(lerp(MAIN, SPARK, .35 + .25 * low.x), lerp(SECOND, GROUND, .6), pow(up, .55)); float2 s = d.xy / max(d.z, .05); { float4 h = hash4(floor(s * 24)); bg += PALE * step(.86, h.x) * exp(-length(frac(s * 24) - .5 - (h.yz - .5) * .6) * 9) * up * (.6 + 1.4 * high.x * h.w); float m = length(s - float2(-.45, .42)) - .15; bg += lerp(MAIN, PALE, .5) * exp(-max(m, 0) * 5) * .45; bg = lerp(bg, lerp(PALE, MAIN, .10 + .25 * noise(s * 14)), fl(m, .004)); } float3 col = bg; float z = .2; bool on = false; float3 p = o; [loop] for (int i = 0; i < 52; i++) { p = o + d * z; float h = p.y - rock_(p.xz, bent(p.z)); if (h < .005 * z) { on = true; break; } z += max(h * .50, .017 * z); if (z > 40 || p.y > 6.6) break; }
    [branch] if (on) { float x0 = bent(p.z), x = p.x - x0; float road = step(abs(x), 1.1); float L = exp(-sq((p.x - o.x) / (.8 + .16 * z)) * .8) * exp(-z * .085) * 2.3 * (.8 + .5 * hit.x); [branch] if (road > .5) { float a = .010 + .0045 * z; float3 r = lerp(GROUND, SECOND, .35) * .45 + PALE * .10 * noise(p.xz * float2(6, 1.2)); float ln = smoothstep(.030 + a, .030 - a * .5, abs(abs(x) - .98)) + smoothstep(.030 + a, .030 - a * .5, abs(x)) * step(.5, frac(p.z * .42)); r = lerp(r, lerp(PALE, SPARK, .2), saturate(ln) * .85); col = r * (.25 + L * 1.1) + MAIN * .06 + lerp(SPARK, PALE, .4) * saturate(ln) * .10; float wet = noise(p.xz * float2(1.1, .35)); col += lerp(MAIN, SPARK, .4) * wet * exp(-abs(x) * .9) * .10; } else { float e = .03 + .004 * z; float3 n = normalize(float3(rock_(p.xz - float2(e, 0), x0) - rock_(p.xz + float2(e, 0), x0), 2 * e, rock_(p.xz - float2(0, e), bent(p.z - e)) - rock_(p.xz + float2(0, e), bent(p.z + e)))); float st = .75 + .35 * sin(p.y * 9 + 3 * noise(p.xz)); float3 b = lerp(SECOND, MAIN, .45 + .25 * noise(p.yz * 2)) * st; col = b * (.10 + .55 * saturate(dot(n, normalize(float3(-.6, .6, -.1)))) + L * .85 * saturate(.3 - dot(n, d))); col += lerp(MAIN, SPARK, .5) * pow(1 - saturate(-dot(n, d)), 4) * .35; }
        // Posts that give the light back.
        float pz = frac(p.z * .25) - .5; float post = smoothstep(.07 + .004 * z, .02, length(float2(abs(x) - 1.22, pz * 4 * .35))); col += SPARK * post * (.4 + L + 1.2 * hit.x); col = lerp(bg, col, exp(-z * z * .0014)); }
    { float2 g = float2(q.p.x - .0, q.p.y); float da = max(.80 - g.y + .05 * g.x * g.x, 0); } float sp = streaks(q.p - float2(0, -.05), 0, q.t * .5, 46); col += lerp(PALE, SPARK, .4) * sp * .22 * smoothstep(.3, 1.3, length(q.p)); return float4(any_(tame(col), q.p.y * .2 + (on ? z : 40) * .02), 1) * q.full;
}
// Through a tube under the city, faster than allowed, lamp after lamp after lamp.
float4 underpass(At q)
{
    FLAT_OUT float t = q.t * 3.6 + .25 * own.y; float bx = .55 * sin(t * .11), by = .22 * sin(t * .17); float2 p = turn(q.p, .16 * sin(q.t * .47)); float3 d = normalize(float3(p.x + bx * .30, -p.y + by * .3, 1.15)); float2 o = float2(.18 * sin(q.t * .7), -.28); const float R = 1.35, F = -.62; float b = dot(o, d.xy), a = dot(d.xy, d.xy) + 1e-5, c = dot(o, o) - R * R; float zr = (-b + sqrt(max(b * b - a * c, 0))) / a, zf = d.y < 0 ? (F - o.y) / d.y : 1e4; bool floor_ = zf < zr; float s = min(zr, zf); float3 h = float3(o + d.xy * s, s * d.z), P = h + float3(0, 0, t); float fog = exp(-h.z * .052); float3 col; float an = atan2(h.x, h.y); float seg0 = floor(P.z / 1.6), fz = frac(P.z / 1.6) - .5, l = level((uint)(hash(float2(fmod(seg0, 113), 3)) * 24)); float az = .004 + .0028 * h.z; float wave_ = exp(-sq((frac(P.z * .035 - time.y * .55) - .5) * 8));
    float3 lampc = fmod(seg0, 4) < 1 ? SPARK : fmod(seg0, 4) < 2 ? MAIN : fmod(seg0, 4) < 3 ? lerp(PALE, SPARK, .3) : lerp(MAIN, PALE, .35); [branch] if (floor_) { float x = h.x; col = lerp(GROUND, SECOND, .30) * .5; float ln = smoothstep(.022 + az, .022 - az * .5, abs(abs(x) - .92)) + smoothstep(.018 + az, .018 - az * .5, abs(abs(x) - .30)) * step(.45, frac(P.z * .30)); col += PALE * saturate(ln) * .85; float2 rr = float2(x, P.z); float wob = noise(float2(x * 9, P.z * 1.3)); float3 rf = 0; float zz = P.z + (h.y - F + 1.6) * 0 + 1.0 + wob * .5, s2 = floor(zz / 1.6), f2 = frac(zz / 1.6) - .5; float3 c2 = fmod(s2, 4) < 1 ? SPARK : fmod(s2, 4) < 2 ? MAIN : fmod(s2, 4) < 3 ? lerp(PALE, SPARK, .3) : lerp(MAIN, PALE, .35); float l2 = level((uint)(hash(float2(fmod(s2, 113), 3)) * 24)); rf = c2 * exp(-abs(f2) * 7) * (.35 + .8 * l2 + .4 * hit.x); col += rf * (.45 + .4 * wob) * (.5 + .7 * exp(-abs(x) * .8)); }
    else { float pan = frac(P.z * .625 * 2) - .5, tile = frac(an / TAU * 40) - .5; col = lerp(SECOND, MAIN, .28) * (.34 + .16 * noise(float2(an * 9, P.z * 2))); col *= 1 - .5 * smoothstep(.45, .49, abs(tile)) - .4 * smoothstep(.46, .49, abs(pan)); float rib = smoothstep(.10 + az, .10 - az, abs(fz)); col = lerp(col, lampc * (.65 + 1.1 * l + .7 * hit.x) + PALE * (.18 + .3 * hit.x), rib * step(abs(an), 1.95)); col += lampc * exp(-max(abs(fz) - .10, 0) * 5.5) * (.18 + .50 * l + .25 * hit.x); float stripe = smoothstep(.035 + az, .035 - az, abs(h.y + .12)); col = lerp(col, lerp(SPARK, PALE, .4) * (.5 + 1.2 * wave_ + .5 * low.y), stripe); float top = smoothstep(.09 + az, .09 - az, abs(h.x)) * step(0, h.y) * step(.25, frac(P.z * .8)); col = lerp(col, PALE * (.8 + .5 * hit.x), top * .9); }
    col += lerp(SPARK, PALE, .3) * wave_ * (.05 + .30 * hit.x); col = lerp(lerp(lerp(SPARK, MAIN, .3), PALE, .35) * (.55 + .5 * low.x + .4 * hit.x), col, fog);
    // Others on the same way.
    float4 lay_ = 0; [unroll] for (int k = 0; k < 3; k++) { float zc = 3.0 + 22 * frac(k * .37 + 1 - frac(q.t * (.055 + .02 * k) + k * .31)); float X = (k == 1 ? -.61 : k == 0 ? .61 : 0); float3 e = float3(X - o.x, F - o.y, zc); float2 sc = float2(e.x / e.z * 1.15 - bx * .30, -(e.y / e.z * 1.15 - by * .3)); float S = 1.15 / zc * .98; float2 u = (p - sc) / S + float2(0, 1); float4 c0 = 0; car(c0, u, px() / S, true, 1); col = col * (1 - c0.a * exp(-zc * .03)) + c0.rgb * exp(-zc * .03); float2 tl = float2(abs(p.x - sc.x) - .20 * S, p.y - sc.y + .165 * S); col += lerp(SPARK, MAIN, .5) * exp(-length(tl) / S * 14) * (.7 + .6 * hit.x); }
    return float4(any_(tame(col), P.z * .02 + abs(an) * .10), 1) * q.full;
}
// ---- More rooms ----
float box3(float3 p, float3 b) { p = abs(p) - b; return length(max(p, 0)) + min(max(p.x, max(p.y, p.z)), 0); }
float rod(float3 p, float3 a, float3 b, float r) { p -= a; b -= a; return length(p - b * saturate(dot(p, b) / dot(b, b))) - r; }
float hoop(float3 p, float R, float r) { return length(float2(length(p.xy) - R, p.z)) - r; }
float3 body3(float3 tint_, float3 n, float3 d, float3 l) { return tint_ * (.24 + .78 * saturate(dot(n, l)) + .16 * saturate(n.y)) + lerp(SPARK, PALE, .3) * pow(1 - saturate(-dot(n, d)), 4) * .40; }
// Light that runs away from the eye with the music.
float pulse3(float z) { return exp(-sq((frac(z * .055 - time.y * .20) - .5) * 9)) * (.35 + .9 * hit.x + .3 * low.x); }
// Where there is nothing it is as far as can be seen, however many steps that took, or the steps would show in the sky.
#define SEEK(F, STEPS, FAR, K) [loop] for (int i = 0; i < STEPS; i++) { p = o + d * z; m = F(p, k); if (m < .0016 * z) { on = true; break; } z += m * (K); if (z > FAR) break; } if (!on) { z = FAR; p = o + d * z; k = 0; }
#define FACING(F) { const float2 e = float2(1, -1) * (.0012 + .0007 * z); float x; n = normalize(e.xyy * F(p + e.xyy, x) + e.yyx * F(p + e.yyx, x) + e.yxy * F(p + e.yxy, x) + e.xxx * F(p + e.xxx, x)); }
#define ROOM(T) FLAT_OUT float t = q.t * (T), z = .05, m = 0, k = 0; bool on = false; float3 p = 0, n = 0;
#define LEAVE(x) return float4(any_(tame(col), x), 1) * q.full;

// A well of stairs, as deep as it is wide, with water at its foot.
float stepwell_(float3 p, out float k)
{
    float2 a = abs(p.xz); float r = max(a.x, a.y), u = a.x > a.y ? p.z : p.x, n0 = floor((r + p.y) * .5 + .5), d = 9; k = 0;
    [unroll] for (int i = -1; i < 2; i++) { float c = max(n0 + i, 1); d = min(d, length(max(float2(c - r, p.y - c), 0)) + min(max(c - r, p.y - c), 0)); }
    // Before every wall stand flights of steps, left and right to a landing.
    float c = max(floor(r + 1), 1), v = abs(frac(u * .8 + c * .5) - .5) / .8; [unroll] for (int j = 0; j < 4; j++) { float up = c - 1 + (j + 1) * .25; d = min(d, max(max(p.y - up, c - .46 + .0 * j - r), v - .56 + .13 * j)); }
    return min(d, p.y + .02) * .8;
}
float4 stepwell(At q)
{
    ROOM(.34) float a = t * .35; float3 o = float3(5.2 * sin(a), 7.4 + .7 * sin(t * .4), -5.2 * cos(a)), f = normalize(float3(0, .4, 0) - o), s = normalize(cross(float3(0, 1, 0), f)), d = normalize(f * 1.35 + s * q.p.x + cross(f, s) * -q.p.y);
    z = .5; SEEK(stepwell_, 72, 30, .95) float3 bg = lerp(SECOND, GROUND, .4), col = bg;
    [branch] if (on) { FACING(stepwell_) float r = max(abs(p.x), abs(p.z)), lv = level((uint)(r * 2.6)); float3 l = normalize(float3(.55, .75, -.35)); float3 stone = lerp(lerp(SECOND, MAIN, .45 + .30 * lv), PALE, .16 + .34 * step(.6, n.y)); col = body3(stone, n, d, l) * (.45 + .10 * r) * (.80 + .55 * lv); col += SPARK * exp(-sq((r - 1 - frac(time.y * .16) * 9) * 1.3)) * (.25 + .8 * hit.x) * (.4 + .6 * step(.6, n.y)); float lamp = length(frac(p.xz * 1.6) - .5); col += lerp(SPARK, PALE, .4) * exp(-lamp * 7) * step(.6, n.y) * step(.55, hash(floor(p.xz * 1.6))) * (.25 + 1.2 * lv);
        [branch] if (p.y < .02) { float w = noise(p.xz * 5 + q.t * .5) - .5; float ring_ = sin(length(p.xz) * 22 - q.t * 5) * .5 + .5; col = lerp(lerp(MAIN, SPARK, .5), PALE, saturate(.4 + w + .5 * ring_ * low.x)) * (.55 + .5 * low.x); } }
    LEAVE(length(p.xz) * .05)
}
// Strings of marigolds hang everywhere, and one goes through them.
float garlands_(float3 p, out float k)
{
    float2 c = floor(p.xz / 1.3), v = (frac(p.xz / 1.3) - .5) * 1.3; float4 h = hash4(c + 7); v -= (h.xy - .5) * .55; v += float2(sin(p.y * .9 + h.z * 6 + time.x * .5), cos(p.y * .8 + h.w * 6 + time.x * .4)) * .07; k = h.z; float2 v0 = abs(frac(p.xz / 1.3) - .5) * 1.3; float cap = .14 + .65 - max(v0.x, v0.y); if (length(v) > .55) return min(length(v) - .22, cap) * .9;
    float y = p.y / .19 + h.w * 5, f = (frac(y) - .5) * .19, r = length(v), a = atan2(v.y, v.x); float open_ = smoothstep(-1.6 + 1.2 * h.x, -1.3 + 1.2 * h.x, p.y); float ball = length(float2(r, f * .8)) - (.115 + .035 * level((uint)(h.w * 24))) * (1 + .10 * sin(a * 9 + floor(y) * 2) * saturate(r * 9)); float end_ = length(float3(v, p.y + 1.55 - 1.2 * h.x).xzy) - .10;
    float d = open_ > .5 ? ball : end_; if (abs(c.x + .5) < .6) d = max(d, .30 - abs(p.x)); return min(d * .76, cap);
}
float4 garlands(At q)
{
    ROOM(.80) float3 o = float3(.15 * sin(t * .4), .1 * sin(t * .3), t * 1.1), d = look_(q.p, .06 * sin(t * .3), .16 * sin(t * .23)); SEEK(garlands_, 64, 13, 1) float3 bg = lerp(lerp(SPARK, PALE, .45), MAIN, saturate(.35 + length(q.p) * .45)) * (.80 + .25 * low.x), col = bg;
    [branch] if (on) { FACING(garlands_) float h = k; float3 tint_ = h < .36 ? SPARK : h < .7 ? MAIN : lerp(PALE, SPARK, .25); col = body3(tint_, n, d, normalize(float3(-.4, .7, -.5))) * (.78 + .22 * sin(p.y * 33)); col += lerp(SPARK, PALE, .5) * pulse3(p.z - o.z) * .55; col = lerp(bg, col, exp(-z * z * .016)); }
    float2 g = q.p * 3 + float2(0, -q.t * .25); float4 r = hash4(floor(g)); col += PALE * exp(-length(frac(g) - .5 - (r.xy - .5) * .6) * 13) * step(.6, r.z) * (.3 + high.x); LEAVE(k * .5 + z * .03)
}
// Rocks tumble towards one, and shots go past them.
float asteroids_(float3 p, out float k)
{
    float3 c = floor(p / 3.2), v = (frac(p / 3.2) - .5) * 3.2; float4 h = hash4(c.xy + c.z * 17.3); k = h.w; float3 v0 = abs(v); float cap = .18 + 1.6 - max(v0.x, max(v0.y, v0.z)); v -= (h.xyz - .5) * 1.1; if (h.w < .34 || length(c.xy + .5) < .9) return cap; if (dot(v, v) > 1.6) return min(length(v) - .98, cap);
    v.xy = turn(v.xy, time.x * (.5 + h.x) + h.y * 9); v.yz = turn(v.yz, time.x * (.4 + h.z) + h.x * 9); float R = .34 + .50 * h.y; float3 a = abs(v + .08 * sin(v.yzx * 5 + h.x * 9)); float o8 = dot(a, .577), bx = max(a.x, max(a.y, a.z)), e = max(dot(a.xy, .707), max(dot(a.yz, .707), dot(a.zx, .707))); return min((max(max(o8 * .98, bx * .86), e * .95) - R) * .82, cap);
}
float4 asteroids(At q)
{
    ROOM(1.9) float3 o = float3(.9 * sin(t * .21), .7 * cos(t * .17), t * 1.9), d = look_(q.p, .35 * sin(t * .15), .12 * sin(t * .21)); SEEK(asteroids_, 52, 30, .95) float2 s = d.xy / max(d.z, .1); float3 bg = lerp(GROUND, SECOND, .25 + .5 * noise(s * 1.6 + 3)) * .7 + lerp(MAIN, SPARK, .4) * exp(-length(s - float2(.35, .2)) * 2.6) * (.45 + .6 * low.x); { float2 g = s * 24; float4 h = hash4(floor(g)); bg += PALE * step(.82, h.x) * exp(-length(frac(g) - .5 - (h.yz - .5) * .6) * 9); } float3 col = bg;
    [branch] if (on) { FACING(asteroids_) float3 tint_ = lerp(lerp(SECOND, MAIN, k), PALE, .15); col = body3(tint_, n, d, normalize(float3(.5, .6, .1))); float cr = noise(p.xy * 7 + p.z * 5); col *= .75 + .5 * cr; col += SPARK * (pulse3(z) * .7 + pow(1 - saturate(-dot(n, d)), 3) * (.3 + .8 * low.x)); col = lerp(bg, col, exp(-z * z * .0022)); }
    [unroll] for (int j = 0; j < 6; j++) { float4 h = hash4(float2(j, 5)); float age = frac(q.t * (.5 + .25 * h.x) + h.y); float3 b = float3((h.zw - .5) * float2(5, 3), 0); float near_ = 34 * age, L = 5; float2 s0 = b.xy / max(near_, .4), s1 = b.xy / (near_ + L); float2 a = q.p * float2(1, -1) / 1.55 - s1, e = s0 - s1; float u = saturate(dot(a, e) / dot(e, e)); float dd = length(a - e * u); col += lerp(SPARK, PALE, j % 2 * .5) * (exp(-dd * (90 + 500 * age)) * 1.2 + exp(-dd * 26) * .16) * (1 - age) * (.5 + hit.x); }
    LEAVE(k * .3 + z * .01)
}
// On rails up and down through a sky full of coins.
float3 rail(float z) { return float3(1.7 * sin(z * .21) + .8 * sin(z * .097), 1.5 * sin(z * .17 + 1) + .8 * sin(z * .31), z); }
float coaster_(float3 p, out float k)
{
    float3 c = rail(p.z); float2 v = p.xy - c.xy; v = turn(v, .40 * cos(p.z * .21)); float r = length(float2(abs(v.x) - .34, v.y + .42)) - .045; k = 0; float f = (frac(p.z * 1.25) - .5) / 1.25; float tie = box3(float3(v.x, v.y + .50, f), float3(.36, .022, .05)); if (tie < r) { r = tie; k = 1; } float f2 = (frac(p.z / 5) - .5) * 5; float leg = max(length(float2(abs(v.x) - .34 - max(-v.y - .5, 0) * .16, f2)) - .05, v.y + .5); if (leg < r) { r = leg; k = 1; }
    float fz = (frac(p.z / 3.4) - .5) * 3.4, id = floor(p.z / 3.4); float2 w = v - float2(.0, .62 + .35 * sin(id * 1.9)); float a = time.x * 2.2 + id; float3 u = float3(w.x * cos(a) + fz * sin(a), w.y, fz * cos(a) - w.x * sin(a)); float coin = max(length(u.xy) - .20, abs(u.z) - .03); if (coin < r) { r = coin; k = 2; } return r * .75;
}
float4 coaster(At q)
{
    ROOM(2.4) float3 c = rail(t), a = rail(t + 1.4) - c; float3 f = normalize(a), s = normalize(cross(float3(.22 * cos(t * .21), 1, 0), f)), up = cross(f, s), o = c + up * .16, d = normalize(f * 1.25 + s * q.p.x - up * q.p.y);
    SEEK(coaster_, 72, 36, 1) float h = saturate(d.y * .8 + .5); float3 bg = lerp(lerp(PALE, SPARK, .35), lerp(MAIN, SECOND, .6), smoothstep(.40, .95, h)) ; bg = lerp(bg, lerp(MAIN, GROUND, .45), smoothstep(.42, .20, h)); { float2 g = float2(atan2(d.x, d.z) * 5, d.y * 7); float n0 = floor(g.x * 2) / 2; float hill = .3 + .9 * noise(float2(n0, 3)) + .5 * level((uint)(frac(n0 * .07) * 24)); bg = lerp(bg, lerp(SECOND, GROUND, .35), step(floor(g.y * 4) / 4 + 1.4, hill)); } float3 col = bg;
    [branch] if (on) { FACING(coaster_) float3 tint_ = k < .5 ? lerp(MAIN, PALE, .25) : k < 1.5 ? lerp(SECOND, GROUND, .3) : lerp(SPARK, PALE, .25); col = body3(tint_, n, d, normalize(float3(-.4, .8, -.3))); if (k > 1.5) col += SPARK * (.35 + .6 * hit.x); if (k < .5) col += SPARK * pulse3(p.z - t) * .9; col = lerp(bg, col, exp(-z * z * .0022)); }
    float sp = streaks(q.p, 0, q.t * .7, 40); col += PALE * sp * .20 * smoothstep(.5, 1.5, length(q.p)) * (.4 + hit.x); LEAVE(p.z * .02 + k * .2)
}
// Down the aisle of an arcade at night.
float arcade_(float3 p, out float k)
{
    p.y = abs(p.y); float x = abs(p.x), f = (frac(p.z / 1.1) - .5) * 1.1; float3 v = float3(x - 1.62, p.y, f); float b = box3(v - float3(.12, .95, 0), float3(.42, .95, .44)) - .02; float2 s = turn(float2(v.x + .30, v.y - 1.28), -.30); b = max(b, -box3(float3(s.x, s.y, f), float3(.10, .30, .36))); float pad = box3(float3(v.x + .42, v.y - .86, f), float3(.16, .04, .42)) - .015; k = 0; float d = min(b, pad); [unroll] for (int j = 0; j < 2; j++) { float e = length(float3(v.x + .46, v.y - .95, f + (j ? .16 : -.10))) - .045; if (e < d) { d = e; k = 2; } } float w = min(2.2 - x, 2.75 - p.y); if (w < d) { d = w; k = 1; } return d * .9;
}
float4 arcade(At q)
{
    ROOM(.75) float3 o = float3(.25 * sin(t * .5), 1.35 + .03 * sin(t * 2), t * 1.1), d = look_(q.p, .03 * sin(t * .4), .20 * sin(t * .31)); SEEK(arcade_, 58, 20, 1) float3 bg = lerp(MAIN, GROUND, .55), col = bg;
    { FACING(arcade_) float id = floor(p.z / 1.1), side = p.x > 0 ? 1 : 0; float4 h = hash4(float2(id, side)); float lv = level((uint)(h.x * 24)); float y = abs(p.y); float3 own_ = h.y < .4 ? SPARK : h.y < .75 ? MAIN : lerp(PALE, MAIN, .3); float f = frac(p.z / 1.1) - .5;
      col = body3(k > 1.5 ? SPARK : k > .5 ? lerp(SECOND, GROUND, .45) : lerp(lerp(GROUND, SECOND, .6), own_, .35), n, d, normalize(float3(-p.x * .4, .8, -.3)));
      float2 s = float2(f * 1.1 / .36, (y - 1.28) / .30); [branch] if (k < .5 && abs(s.x) < .96 && abs(s.y) < .96 && abs(p.x) > 1.30) { float2 c = floor(s * 9), g = abs(frac(s * 9) - .5); float4 r = hash4(float2(abs(c.x + .5) + floor(q.t * .7 + h.z * 9) * 3, c.y + id * 7)); float on_ = step(.55 - .25 * lv, r.x); col = lerp(GROUND, SECOND, .4) * .5 + on_ * lerp(own_, r.y < .4 ? PALE : SPARK, .5) * (.6 + .9 * lv) * smoothstep(.5, .38, max(g.x, g.y)); }
      col += own_ * step(1.66, y) * step(y, 1.88) * step(k, .5) * (.35 + 1.0 * lv + .3 * hit.x); if (k > .5 && k < 1.5) { float tube_ = step(2.70, y) * smoothstep(.09, .03, abs(abs(p.x) - .7)); col += lerp(SPARK, PALE, .5) * tube_ * (.7 + .9 * pulse3(p.z - t * 1.1)); col += lerp(MAIN, SPARK, side) * exp(-(2.75 - y) * 1.5) * .20; } }
    col = lerp(bg, col, exp(-z * z * .010)); [branch] if (p.y < 0) { float w = o.y / -d.y; float2 a = (o + d * w).xz; float ck = step(.5, frac(floor(a.x * 1.4) * .5 + floor(a.y * 1.4) * .5)); col = lerp(lerp(lerp(SECOND, GROUND, .6), lerp(MAIN, PALE, .3), ck) * .45, col, .45 + .3 * pow(1 - abs(d.y), 3)); } LEAVE(p.z * .04)
}
// Through a hundred gates up to the shrine, at dusk.
float shrine_(float3 p, out float k)
{
    float zc = p.z / 1.7, f = (frac(zc) - .5) * 1.7, x = abs(p.x); float d = length(float2(x - 1.05 + p.y * .035, f)) - .085; k = 0; d = min(d, box3(float3(x, p.y - 1.86, f), float3(1.12, .055, .06))); float bow = .10 * x * x; d = min(d, box3(float3(x, p.y - 2.22 - bow, f), float3(1.48, .085, .11))); float foot = max(length(float2(x - 1.05, f)) - .12, p.y - .22); if (foot < d) { d = foot; k = 1; } float cap_ = box3(float3(x, p.y - 2.35 - bow, f), float3(1.55, .045, .14)); if (cap_ < d) { d = cap_; k = 1; }
    float f2 = (frac(zc * .5 + .25) - .5) * 3.4; float3 l = float3(x - 1.75, p.y - .55, f2); float lamp = min(box3(l, float3(.13, .15, .13)), box3(l + float3(0, .35, 0), float3(.06, .24, .06))); if (lamp < d) { d = lamp; k = l.y > -.16 ? 2 : 1; } float2 g = float2(x - 3.4, frac(p.z / 2.3) * 2.3 - 1.15); float h = hash(float2(floor(p.z / 2.3), p.x > 0)); float tree_ = length(g + (h - .5) * .7) - .20 - .10 * h; if (tree_ < d) { d = tree_; k = 3; } if (p.y < d) { d = p.y; k = 4; } return d * .88;
}
float4 shrine(At q)
{
    ROOM(.62) float3 o = float3(.12 * sin(t * .5), 1.05 + .03 * sin(t * 2.2), t * .95), d = look_(q.p, 0, .10 * sin(t * .3)); d.y += .08; SEEK(shrine_, 64, 26, 1) float3 bg = lerp(lerp(SPARK, PALE, .4), lerp(MAIN, SECOND, .55), saturate(d.y * 1.7 + .05)) * (.82 + .20 * low.x); bg += PALE * exp(-length(d.xy - float2(0, .10)) * 5) * .35; float3 col = bg;
    [branch] if (on) { FACING(shrine_) float g = floor(p.z / 1.7), lv = level((uint)(frac(g * .13) * 24)); float3 tint_ = k < .5 ? lerp(MAIN, SPARK, .35) : k < 1.5 ? lerp(GROUND, INK, .4) : k < 2.5 ? PALE : k < 3.5 ? lerp(SECOND, GROUND, .55) : lerp(SECOND, GROUND, .35) * (.8 + .4 * noise(p.xz * float2(5, 9))); col = body3(tint_, n, d, normalize(float3(-.5, .6, .35))); if (k < .5) col += lerp(SPARK, PALE, .3) * (lv * .35 + pulse3(p.z - o.z) * .6); if (k > 1.5 && k < 2.5) col = lerp(PALE, SPARK, .25) * (.9 + .5 * lv); float2 lp = float2(abs(p.x) - 1.75, frac(p.z / 3.4 + .25) * 3.4 - 1.7); if (k > 3.5) { col += SPARK * exp(-dot(lp, lp) * 2.2) * (.40 + .7 * low.x); float st = abs(frac(p.z * 1.18) - .5); col = lerp(col, col * .55, smoothstep(.06, .02, st) * step(abs(p.x), 1.3)); } col = lerp(bg, col, exp(-z * z * .0085)); }
    [unroll] for (int j = 0; j < 3; j++) { float S = 5 - 1.4 * j; float2 g = q.p * S + float2(-q.t * (.35 + .15 * j), -q.t * (.30 + .1 * j)) + .3 * sin(q.p.yx * 3 + q.t * .6) + j * 7.1; float4 h = hash4(floor(g) + j * 13); float2 v = turn(frac(g) - .5 - (h.xy - .5) * .5, h.z * 6 + q.t); v.x /= .35 + .65 * abs(sin(q.t * (1 + h.x) + h.y * 9)); col = lerp(col, lerp(MAIN, PALE, .55 + .3 * h.w), smoothstep(.11, .08 - .02 * j, length(v * float2(1.5, 1))) * step(.58, h.z) * .9); } LEAVE(z * .02 + q.p.y * .1)
}
// Islands that float in a summer sky.
float isles_(float3 p, out float k)
{
    const float3 C = float3(6, 5, 6); p.y += 1.2; float3 c = floor(p / C), v = (frac(p / C) - .5) * C; float4 h = hash4(c.xz + c.y * 31.7); k = 0; float3 v0 = C * .5 - abs(v); float cap = .13 + min(v0.x, min(v0.y, v0.z)); if (h.w < .34 || abs(c.x + .5) < .6 && abs(c.y + .5) < .6 && h.w < .8) return cap; v -= (h.xyz - .5) * float3(1.9, .8, 1.9); if (dot(v, v) > 6.3) return min(length(v) - 2.2, cap); v.y += .10 * sin(time.y * .6 + h.x * 9);
    float R = .85 + .75 * h.y, r = length(v.xz), n = noise(p.xz * 2.3 + c.y) - .5, top_ = v.y - .10 * n - .12; float root = r - R * (1 + .16 * n) * saturate(1 + v.y / (1.15 * R)) + .10 * abs(frac(p.y * 3 + n) - .5); float d = max(top_, root * .62); k = top_ > root * .62 - .02 ? 1 : 0;
    float3 tr = v - float3(R * .3, .30, -R * .2); float trunk = max(length(tr.xz) - .045, abs(tr.y) - .28); float crown = length((tr - float3(0, .45, 0)) * float3(1, 1.15, 1)) - .34 - .07 * sin(p.x * 13) * sin(p.y * 11) * sin(p.z * 12); if (trunk < d) { d = trunk; k = 0; } if (crown < d) { d = crown; k = 2; } return min(d * .74, cap);
}
float4 isles(At q)
{
    ROOM(.55) float3 o = float3(1.2 * sin(t * .23), .5 * sin(t * .31), t * 1.5), d = look_(q.p, .10 * sin(t * .3), .20 * sin(t * .19)); SEEK(isles_, 60, 34, 1) float h = saturate(d.y * .9 + .5); float3 bg = lerp(lerp(PALE, SPARK, .15), lerp(MAIN, SECOND, .35), smoothstep(.30, 1, h)); float2 s = d.xy / max(d.z, .2); float cl = fbm(float2(s.x * 1.3 - q.t * .02, s.y * 2.6 + 3)); bg = lerp(bg, PALE, smoothstep(.48, .68, cl) * .75); bg += PALE * exp(-length(s - float2(-.6, .45)) * 4) * .5; float3 col = bg;
    [branch] if (on) { FACING(isles_) float lv = level((uint)(hash(floor(p.xz / 6)) * 24)); float3 tint_ = k > 1.5 ? lerp(MAIN, SPARK, .35 + .3 * lv) : k > .5 ? lerp(SPARK, MAIN, .25) : lerp(lerp(SECOND, GROUND, .30), MAIN, .35); col = body3(tint_, n, d, normalize(float3(-.5, .75, -.3))) * (.88 + .24 * noise(p.xy * 6 + p.z * 4)) * 1.12; if (k > .5) col += PALE * (.10 + .45 * lv * hit.x + .22 * pulse3(z)); col = lerp(bg, col, exp(-z * z * .0014)); }
    { float2 g = q.p * 2.2 + float2(q.t * .10, .15 * sin(q.t * .5)); float4 r = hash4(floor(g) + 5); float2 v = (frac(g) - .5 - (r.xy - .5) * .5) * 6; float w = abs(v.x), wing = abs(v.y + .25 * w - .35 * w * (sin(q.t * 6 + r.z * 9) * .6 + .5)) - .06 * saturate(1 - w); col = lerp(col, lerp(SECOND, INK, .3), smoothstep(.04, 0, max(wing, w - 1)) * step(.80, r.z)); } LEAVE(z * .012 + d.y * .2)
}
// A dragon winds through the clouds, and one flies beside it.
float3 wyrm(float z) { return float3(1.9 * sin(z * .42 + time.x * .55), 1.05 * cos(z * .53 + time.x * .42) + .5 * sin(z * .23), z); }
float dragon_(float3 p, out float k)
{
    float head = 7.5, z0 = min(p.z, head); float3 c = wyrm(z0); float2 v = p.xy - c.xy; float tail = saturate((z0 + 9) / 7), R = .46 * tail * (1 + .10 * sin(z0 * 1.3)); R = lerp(R, .30, smoothstep(6.0, 7.2, z0)); float r = length(float3(v, p.z - z0)), a = atan2(v.x, v.y); k = 0; float2 sc = float2(a * 3.5, p.z * 5.5); sc.x += .5 * floor(sc.y); float scale_ = length(frac(sc) - float2(.5, .35)); float d = r - R - .035 * smoothstep(.55, .1, scale_) * step(.6, abs(a) + .3 * 0 + .0);
    float fin = max(abs(v.x) - .035, max(v.y - R - .30 - .16 * abs(frac(p.z * 1.6) - .5) * 2, .1 - v.y)); fin = max(fin, p.z - head); if (fin < d) { d = fin; k = 1; } float belly = max(d - .012, v.y + R * .55); if (belly < d + .01 && v.y < -R * .5) k = 3;
    float3 u = p - wyrm(head) - float3(0, .05, .35); u.x = abs(u.x); float sk = length(u * float3(1.05, 1.35, .62)) - .34; sk = min(sk, box3(u - float3(0, -.10, .50), float3(.13, .09, .28)) - .05); if (sk < d) { d = sk; k = 0; } float horn = rod(u, float3(.14, .22, -.10), float3(.40, .62, -.75), .045 - .03 * saturate(-u.z)); if (horn < d) { d = horn; k = 3; } float eye = length(u - float3(.20, .13, .24)) - .07; if (eye < d) { d = eye; k = 2; }
    [unroll] for (int j = 0; j < 2; j++) { float w = length(float2(u.x - .16 - .55 * saturate((j ? .4 : .9) - u.z + .2), u.y + .05 - .10 * sin(u.z * 5 - time.x * 3 + j))) - .018; w = max(w, abs(u.z + .2) - .9); if (w < d) { d = w; k = 1; } } return d * .60;
}
float4 dragon(At q)
{
    ROOM(1.0) float3 at_ = wyrm(5.6 + .5 * sin(t * .23)), hd = wyrm(7.5); float3 o = hd + float3(2.5 * sin(t * .21 + .8), .35 + .8 * sin(t * .27), 3.3 + .7 * sin(t * .17)), f = normalize(at_ - o), s = normalize(cross(float3(.15 * sin(t * .3), 1, 0), f)), d = normalize(f * 1.45 + s * q.p.x - cross(f, s) * q.p.y);
    SEEK(dragon_, 60, 20, 1) float2 u = float2(atan2(d.x, -d.z) * 1.4, d.y * 2.2); float cl = fbm(u * 1.4 + float2(q.t * .20, q.t * .02)), c2 = fbm(u * 2.6 + float2(q.t * .32, 4)); float3 bg = lerp(lerp(GROUND, SECOND, .55), lerp(MAIN, SPARK, .25), smoothstep(.35, .80, cl)) * (.60 + .35 * low.x); float fl_ = hit.x * smoothstep(.45, .75, c2); bg += lerp(SPARK, PALE, .5) * fl_ * .75; float3 col = bg;
    [branch] if (on) { FACING(dragon_) float run = pulse3(p.z * 1.6), lv = level((uint)(frac(p.z * .09) * 24)); float3 tint_ = k > 2.5 ? lerp(PALE, SPARK, .3) : k > 1.5 ? PALE * 1.4 : k > .5 ? SPARK : lerp(MAIN, SECOND, .25 + .25 * sin(p.z * 3)); col = lerp(body3(tint_, n, d, normalize(float3(.4, .8, -.45))), sky(reflect(d, n)), k < .5 ? .22 : .05); col += lerp(SPARK, PALE, .3) * (run * .55 + lv * .30 * step(k, 1.5)); if (k > 1.5 && k < 2.5) col += SPARK * (1 + hit.x); col = lerp(bg, col, exp(-z * z * .0045)); }
    float near_ = smoothstep(.50, .80, fbm(float2(q.p.x * .8 - q.t * .75, q.p.y * 1.5 + 9))); col = lerp(col, lerp(MAIN, PALE, .45), near_ * .42); LEAVE(p.z * .04 * on + cl * .2)
}
// Columns of basalt, six-sided, that the music lifts.
float2 cell6(float2 p, out float edge) { const float2 s = float2(1, 1.7320508); float2 a = floor(p / s) + .5, b = floor((p - s * .5) / s) + 1, v = p - a * s, u = p - b * s; bool first = dot(v, v) < dot(u, u); float2 w = abs(first ? v : u); edge = .5 - max(w.x, dot(w, float2(.5, .8660254))); return first ? a : b + 50; }
float tall6(float2 id) { float4 h = hash4(id + 3); return 1.7 * level((uint)(h.x * 24)) * (.35 + .65 * h.y) + .55 * h.z; }
float4 basalt(At q)
{
    ROOM(.70) float3 o = float3(2 * sin(t * .21), 3.9 + .4 * sin(t * .3), t * 1.5), d = look_(q.p, .12 * sin(t * .27), .25 * sin(t * .17)); d.yz = turn(d.yz, .50); float up = saturate(d.y * 2 + .4); float3 bg = lerp(lerp(SPARK, MAIN, .4), lerp(SECOND, GROUND, .4), up), col = bg; float e = 0, H = 0, wasz = 0; float2 id = 0; z = d.y < 0 ? max((o.y - 2.3) / -d.y, 0) : 99;
    [loop] for (int i = 0; i < 80; i++) { if (z > 26) break; p = o + d * z; id = cell6(p.xz, e); H = tall6(id); float h = p.y - H, side = e - .022; m = max(h, -side); if (m < .003 * z) { on = true; break; } wasz = z; z += h < 0 ? max(m * .9, .006) : max(min(h / max(-d.y, .2) * .98, (e + .03) / max(length(d.xz), .1)), .012 + .002 * z); }
    [branch] if (on) { bool top_ = p.y > H - .04 - .006 * z; float2 v = 0; float x; float2 g = float2(cell6(p.xz + float2(.01, 0), x).x * 0 + x, 0); float ex = x; cell6(p.xz + float2(0, .01), x); n = top_ ? float3(0, 1, 0) : normalize(float3(-(ex - e), .02 * .01, -(x - e)) + 1e-6); float4 h = hash4(id + 3); float lv = level((uint)(h.x * 24)); float3 tint_ = h.w < .22 ? SPARK : lerp(MAIN, SECOND, h.w * .8); col = body3(top_ ? lerp(tint_, PALE, .25 + .4 * lv) : tint_ * (.35 + .75 * saturate(1 - (H - p.y) * .6)), n, d, normalize(float3(-.5, .7, -.4))) * (.92 + .16 * noise(p.xy * float2(30, 3))); if (top_) col += lerp(SPARK, PALE, .4) * (smoothstep(.075 + .004 * z, .045, e) * (.25 + 1.0 * lv + .5 * hit.x) + lv * hit.x * .35); col += SPARK * pulse3(length(p.xz - o.xz) * 1.4) * (top_ ? .45 : .15); col = lerp(bg, col, exp(-z * z * .0042)); }
    LEAVE(hash(id) * .25 + .1)
}
// Rings within rings turn about a glowing heart.
float gyro_(float3 p, out float k)
{
    float d = 9; k = 0; [unroll] for (int j = 0; j < 5; j++) { float a = time.x * (.30 + .11 * j) + j * 1.3; p.yz = turn(p.yz, a); p.xy = turn(p.xy, a * .4); float R = 1.62 - .26 * j, r0 = length(p.xy), th = atan2(p.y, p.x); float2 v = float2(r0 - R, p.z); float gr = .02 * step(.5, frac(th / TAU * (24 - 3 * j))); float e = length(max(abs(v) - float2(.028 + .02 * band((uint)j) + gr, .085), 0)) - .012; if (e < d) { d = e; k = j; } } float c = length(p) - .22 - .07 * low.x - .05 * hit.x; if (c < d) { d = c; k = 9; } return d * .85;
}
float4 gyro(At q)
{
    ROOM(.8) float3 o = float3(0, 0, -4.4), d = normalize(float3(q.p.x, -q.p.y, 2.05)); float r = length(q.p), a = atan2(q.p.y, q.p.x); float3 bg = lerp(lerp(MAIN, SECOND, .5), GROUND, saturate(r * .7)) * (.75 + .3 * low.x); float ray = round_(frac(a / TAU + .5 + q.t * .012) * 19, 19, 1) * round_(frac(a / TAU + .5 - q.t * .009) * 44, 44, 2); bg += SPARK * ray * exp(-r * 1.1) * (.7 + 1.1 * hit.x); bg += lerp(SPARK, PALE, .3) * fronts(r, 6) * .45; float3 col = bg; float b = dot(o, d), c2 = dot(o, o) - 3.6; float halo = 0;
    [branch] if (b * b > c2) { z = -b - sqrt(b * b - c2); [loop] for (int i = 0; i < 52; i++) { p = o + d * z; m = gyro_(p, k); if (m < .0026) { on = true; break; } halo += (k > 8 ? .05 : .012) * exp(-m * 9); z += m; if (z > 6.4) break; } }
    [branch] if (on) { FACING(gyro_) if (k > 8) col = lerp(SPARK, PALE, .55) * (1.0 + .5 * hit.x); else { float lv = band((uint)k % 5); float3 tint_ = k % 3 < .5 ? MAIN : k % 3 < 1.5 ? lerp(PALE, MAIN, .25) : SPARK; col = lerp(body3(tint_, n, d, normalize(float3(-.4, .7, -.6))), sky(reflect(d, n)), .42); col += lerp(SPARK, PALE, .4) * (lv * .30 + saturate(dot(n, normalize(-p))) * exp(-length(p) * 1.4) * (1.1 + 1.6 * hit.x)); } }
    col += lerp(SPARK, PALE, .3) * halo * (.35 + .7 * low.x); LEAVE(r * .2 + k * .1 * on)
}
// Deep under water, where weeds sway in shafts of light.
float bed(float2 p) { return -1.5 + .75 * noise(p * .45) + .16 * noise(p * 1.9); }
float reef_(float3 p, out float k)
{
    k = 0; if (p.y > 1.7) return p.y - 1.25; float d = (p.y + .59) * .7; [branch] if (p.y < -.2) d = (p.y - bed(p.xz)) * .7; [unroll] for (int j = 0; j < 2; j++) { float2 g = p.xz / 1.5 + j * .5, c = floor(g); float4 h = hash4(c + j * 19); float2 v = (frac(g) - .5 - (h.xy - .5) * .5) * 1.5; float y = p.y + 1.6, L = .9 + 2.0 * h.z; v += float2(sin(y * 1.3 - time.x * .6 + h.w * 9), cos(y * 1.1 - time.x * .5 + h.x * 9)) * .13 * y; float leaf = length(float2(v.x, v.y * 1.0)) - (.045 + .05 * abs(sin(y * 7 + h.w * 6))) * saturate((L - y) * 2.5); leaf = max(leaf, y - L); if (leaf * .6 < d) { d = leaf * .6; k = 1 + j; } } return d;
}
float4 reef(At q)
{
    ROOM(.5) float3 o = float3(.5 * sin(t * .3), .15 + .2 * sin(t * .37), t * .9), d = look_(q.p, .07 * sin(t * .3), .20 * sin(t * .21)); SEEK(reef_, 54, 14, 1) float up = saturate(d.y * .8 + .5); float3 bg = lerp(lerp(GROUND, SECOND, .5), lerp(MAIN, PALE, .45), pow(up, 1.6)); float2 s = d.xy / max(d.z, .2); { float a = atan2(s.x + .3, 2.2 - s.y); float ray = noise(float2(a * 11 + q.t * .15, 2)) * noise(float2(a * 23 - q.t * .2, 5)); bg += PALE * ray * up * (.65 + .8 * low.x); } float3 col = bg;
    [branch] if (on) { FACING(reef_) float ca = pow(1 - abs(sin(p.x * 3.1 + 2 * noise(p.xz * 1.7 + q.t * .3)) * sin(p.z * 2.7 + 2 * noise(p.zx * 1.5 - q.t * .25))), 5); float lv = level((uint)(frac(p.x * .13 + p.z * .07) * 24)); float3 tint_ = k < .5 ? lerp(SECOND, PALE, .30) : lerp(MAIN, SPARK, k < 1.5 ? .2 : .65); col = body3(tint_, n, d, normalize(float3(.2, .9, -.2))) + PALE * ca * saturate(n.y) * (.30 + .4 * low.x); if (k > .5) col += SPARK * (lv * .28 + .25 * pulse3(z)); col = lerp(bg, col, exp(-z * z * .017)); }
    [unroll] for (int j = 0; j < 4; j++) { float S = 3.2 + 1.4 * j; float2 g = q.p * S + float2(.25 * sin(q.p.y * 3 + q.t + j), q.t * (.35 + .12 * j)) + j * 3.7; float4 h = hash4(floor(g) + j * 7); float r = .06 + .13 * h.w * h.w, l = length(frac(g) - .5 - (h.xy - .5) * .5); col += PALE * (smoothstep(.03, 0, abs(l - r)) * .5 + smoothstep(r, 0, l) * .10) * step(.62, h.z); }
    [unroll] for (int f = 0; f < 9; f++) { float4 h = hash4(float2(f, 3)); float T = q.t * .16 + h.x * .25; float2 c = float2((frac(T) * 2 - 1) * (view.z + .5), -.25 + .5 * sin(T * 9) + (h.y - .5) * .5) + (h.zw - .5) * .35, v = (q.p - c) * float2(1, 1) / (.055 + .03 * h.w); float bd = length(v * float2(.8, 2.0)) - 1; float tl = max(abs(v.y) - .8 * saturate((-1.0 - v.x) * 1.4), max(v.x + 1.0, -v.x - 1.8)); col = lerp(col, lerp(SPARK, PALE, h.z * .5), smoothstep(.10, 0, min(bd, tl))); } LEAVE(z * .03 + d.y * .2)
}
// A box of mirrors with a ball in it; it goes on for ever.
float4 mirrors(At q)
{
    ROOM(.85) float3 b = float3(1.7, 1.25, 1.7), o = float3(.85 * sin(t * .31), .55 * sin(t * .23), .95 * cos(t * .27)), d = normalize(float3(q.p.x, -q.p.y, 1.15)); d.xz = turn(d.xz, t * .23); d.yz = turn(d.yz, .22 * sin(t * .37)); float3 col = 0, keep_ = 1; float R = .42 + .10 * low.x + .06 * hit.x, far = 0; float w = px();
    [loop] for (int i = 0; i < 9; i++)
    {
        float3 inv = 1 / (abs(d) + 1e-5), to = (b - o * sign(d)) * inv; float w_ = min(to.x, min(to.y, to.z)); float bb = dot(o, d), cc = dot(o, o) - R * R, di = bb * bb - cc, s = di > 0 ? -bb - sqrt(di) : -1;
        [branch] if (s > .002 && s < w_) { o += d * s; far += s; float3 u = normalize(o); d = reflect(d, u); float2 g = float2(atan2(u.z, u.x) / TAU * 20, u.y * 7); float2 f = abs(frac(g + .5 * float2(fmod(floor(g.y), 2), 0)) - .5); float gap = smoothstep(.36, .47, max(f.x, f.y)) * saturate(1.3 - far * .07); float lv = level((uint)(hash(floor(g)) * 24)); col += keep_ * (lerp(MAIN, SPARK, .5) * (.10 + .55 * lv) * (1 - gap) + PALE * gap * (.12 + .5 * hit.x)); keep_ *= .78; continue; }
        o += d * w_; far += w_; bool X = w_ == to.x, Y = !X && w_ == to.y; float2 u = X ? o.zy : Y ? o.xz : o.xy, B = X ? b.zy : Y ? b.xz : b.xy, e = B - abs(u); float edge = min(e.x, e.y), aa = w * far * .8; float3 tint_ = X ? SPARK : Y ? lerp(PALE, MAIN, .3) : MAIN; float thin = .035 + .02 * hit.x;
        col += keep_ * tint_ * (smoothstep(thin + aa, thin - aa * .5, edge) * (.9 + .9 * hit.x) + exp(-edge * 7) * (.12 + .35 * low.x)); float2 g = u / .425; float2 f = abs(frac(g) - .5); float2 id = floor(g); float lv = level((uint)(hash(id + (X ? 3 : Y ? 7 : 11) + sign(o.z) * 5) * 24)); col += keep_ * lerp(tint_, PALE, .3) * smoothstep(.36, .30 - min(far * .02, .25), max(f.x, f.y)) * sq(lv) * .32 * saturate(1.5 - far * .08); if (X) d.x = -d.x; else if (Y) d.y = -d.y; else d.z = -d.z; keep_ *= lerp(float3(.80, .80, .80), saturate(tint_ + .35), .35) * .92; o += d * .0005;
    }
    col += lerp(SECOND, MAIN, .4) * keep_ * .8; LEAVE(far * .02)
}
// Balls that touch balls that touch balls, and a way between them.
float apollo_(float3 p, out float k)
{
    float s = 1; k = 9; float a = 1.17 + .07 * low.y + .05 * sin(time.y * .13); [unroll] for (int i = 0; i < 7; i++) { p = -1 + 2 * frac(.5 * p + .5); float r2 = dot(p, p); k = min(k, r2); float f = a / r2; p *= f; s *= f; } return .28 * abs(p.y) / s;
}
float4 apollo(At q)
{
    ROOM(.34) float3 o = float3(.05 * sin(t), .98 + .02 * sin(t * .7), t * .62), d = look_(q.p * 1.15, t * .20, .5 * sin(t * .43)); d.yz = turn(d.yz, .35 * sin(t * .31)); float used = 0; z = .01; [loop] for (int i = 0; i < 60; i++) { p = o + d * z; m = apollo_(p, k); if (m < .0016 * z) { on = true; break; } z += m * 1.25; used += 1; if (z > 7) break; } float3 bg = lerp(MAIN, SPARK, .35) * (.55 + .4 * low.x), col = bg;
    [branch] if (on) { FACING(apollo_) float g = saturate(sqrt(k) * 1.1); float3 tint_ = g < .35 ? lerp(SPARK, PALE, .3) : lerp(MAIN, SECOND, smoothstep(.35, .95, g)); col = lerp(body3(tint_, n, d, normalize(float3(-.4, .7, -.5))), sky(reflect(d, n)), .20) * pow(saturate(1.15 - used / 66), 1.2); float lv = level((uint)(saturate(g) * 23)); col += lerp(SPARK, PALE, .3) * (lv * .28 + pulse3(z * 5) * .55); col = lerp(bg, col, exp(-z * z * .14)); } col += SPARK * used / 60 * (.10 + .35 * hit.x); LEAVE(sqrt(saturate(k)) * .5 + z * .05)
}
// Lamps of paper rise over a still lake.
float4 skylamps(At q)
{
    ROOM(.5) float3 o = float3(.4 * sin(t * .2), .55, t * .5), d = look_(q.p, 0, .12 * sin(t * .23)); d.y += .16; d = normalize(d); float wet = 0; float up = abs(d.y); [branch] if (d.y < 0) { wet = 1; float w = o.y / -d.y; float2 a = (o + d * w).xz; float r = noise(a * float2(3, 9) + q.t * .4) - .5; d.y = -d.y; d.x += r * .035; d.y += r * .06; d = normalize(d); }
    float3 bg = lerp(lerp(MAIN, SPARK, .3), lerp(SECOND, GROUND, .6), saturate(pow(up * 1.7, .6))); { float2 s = d.xy / max(d.z, .2) * 26; float4 h = hash4(floor(s)); bg += PALE * step(.86, h.x) * exp(-length(frac(s) - .5 - (h.yz - .5) * .6) * 9) * saturate(up * 3) * (.5 + .5 * sin(time.y * 2 + h.w * 20)); } float hill = .07 + .05 * noise(float2(d.x / max(d.z, .1) * 3, 1)) + .025 * noise(float2(d.x * 11, 4)); bg = lerp(bg, lerp(GROUND, SECOND, .35), smoothstep(.004, -.004, d.y / max(d.z, .1) - hill)); float3 col = bg, light = 0;
    // Sheets of them, one behind the other.
    [loop] for (int i = 7; i >= 0; i--) { float zz = i * 1.6 + 1.6 - frac(o.z / 1.6) * 1.6, id = i + floor(o.z / 1.6); float2 a = o.xy + d.xy / max(d.z, .15) * zz; [unroll] for (int j = 0; j < 2; j++) { float2 g = float2(a.x / 1.5 + id * .37 + j * .5, (a.y - time.x * .13 * (1 + .3 * j)) / 1.6 + id * .61 + j * .4); float4 h = hash4(floor(g) + id * 7 + j * 3); if (h.w < .50) continue; float2 v = (frac(g) - .5 - (h.xy - .5) * .5) * float2(1.5, 1.6); v = turn(v, .10 * sin(time.y + h.z * 9)); float lv = level((uint)(h.z * 24)), y = v.y / .17, wd = .105 * (1 + .22 * saturate(y) - .12 * saturate(-y)); float bd = max(abs(v.x) - wd, abs(v.y) - .17) - .012, aa = px() * zz * .8; float glow_ = exp(-length(v * float2(1, .8)) * 5.5); light += SPARK * glow_ * (.10 + .30 * lv + .12 * hit.x) * exp(-zz * .10); float3 c = lerp(lerp(SPARK, PALE, saturate(.70 * exp(-sq(y + .9) * 1.4) + .1)), MAIN, saturate(y * .6)) * (.74 + .50 * lv + .15 * hit.x); c *= 1 - .20 * smoothstep(.012, .004, abs(abs(v.x) - wd * .5)); col = lerp(col, lerp(bg, c, exp(-zz * .055)), smoothstep(aa, -aa, bd)); } }
    col += light; if (wet > .5) col = lerp(col * .62, lerp(SECOND, GROUND, .3), .16); LEAVE(d.x * .2 + d.y * .3)
}
// Jellyfish that beat with the bass.
float jelly_(float3 p, out float k)
{
    float3 C = float3(3.0, 3.6, 3.0), c = floor(p / C), v = (frac(p / C) - .5) * C; float4 h = hash4(c.xz + c.y * 13.1); k = 0; float3 v0 = C * .5 - abs(v); float cap = .16 + min(v0.x, min(v0.y, v0.z)); if (h.w < .22) return cap; v -= (h.xyz - .5) * float3(1.2, .8, 1.2); v.y -= .35 - .16 * sin(time.x * .5 + h.x * 9); if (length(v.xz) > .95) return min(length(v.xz) - .72, cap); float beat_ = .5 * low.x + .5 * hit.x, R = (.36 + .22 * h.y) * (1 + .13 * beat_); float3 u = v; u.y *= 1.25 - .2 * beat_; float r = length(v.xz), a = atan2(v.z, v.x); float bell = abs(length(u) - R) - .018; bell = max(bell, -v.y - .10 * R - .03 * sin(a * 8)); float d = bell; float y = -v.y, sway = .07 * y; float2 w = v.xz + float2(sin(y * 3.2 - time.x * 1.4 + h.x * 6), cos(y * 2.9 - time.x * 1.2 + h.z * 6)) * sway; float r2 = length(w), a2 = frac(atan2(w.y, w.x) / TAU * 7) - .5; float ten = length(float2(r2 - R * .62, a2 * r2 * .9)) - .016; ten = max(ten, max(-y, y - 1.15 - .25 * h.y)); if (ten < d) { d = ten; k = 1; } float mid = length(w) - .07 * (1 + .5 * sin(y * 14)); mid = max(mid, max(-y - .1, y - .7)); if (mid < d) { d = mid; k = 2; } return min(d * .66, cap);
}
float4 jelly(At q)
{
    ROOM(.5) float3 o = float3(.3 * sin(t * .3), t * .35, t * .6), d = look_(q.p, .10 * sin(t * .2), .30 * sin(t * .17)); float up = saturate(d.y * .7 + .5); float3 bg = lerp(lerp(GROUND, SECOND, .35), lerp(MAIN, SECOND, .35), up * up) * (.75 + .3 * low.x); float3 col = bg, halo = 0; [loop] for (int i = 0; i < 52; i++) { p = o + d * z; m = jelly_(p, k); halo += lerp(SPARK, MAIN, k * .4) * .20 * min(m, .12) * exp(-m * 9) * exp(-z * .16); if (m < .002 * z) { on = true; break; } z += m; if (z > 13) break; }
    [branch] if (on) { FACING(jelly_) float f = pow(1 - saturate(abs(dot(n, d))), 1.6); float3 tint_ = k < .5 ? lerp(MAIN, SPARK, hash(floor(p.xz / 3))) : k < 1.5 ? SPARK : PALE; float lv = level((uint)(hash(floor(p.xz / 3) + 4) * 24)); col = lerp(bg, tint_ * (.45 + .5 * lv) + lerp(SPARK, PALE, .5) * f * (.8 + .6 * hit.x), k < .5 ? .60 + .35 * f : .85); col = lerp(bg, col, exp(-z * z * .013)); }
    col += halo * (.7 + 1.2 * hit.x); { float2 g = q.p * 7 + float2(q.t * .1, q.t * .25); float4 r = hash4(floor(g)); col += PALE * exp(-length(frac(g) - .5 - (r.xy - .5) * .6) * 15) * step(.72, r.z) * .5; } LEAVE(z * .03 + d.y * .2)
}
// A square way of light that turns about itself, at full speed.
float twist_(float3 p, out float k)
{
    p.xy = turn(p.xy, p.z * .23 + .5 * sin(p.z * .11)); float2 a = abs(p.xy); float r = max(a.x, a.y), u = min(a.x, a.y), f = (frac(p.z / 1.2) - .5) * 1.2; float wall = 1.42 - r; k = 0; float fr = max(abs(r - 1.30) - .10, abs(f) - .085); float rail_ = length(float2(r - 1.36, u - .55)) - .05; float d = wall; if (fr < d) { d = fr; k = 1; } if (rail_ < d) { d = rail_; k = 2; } return d * .82;
}
float4 twist(At q)
{
    ROOM(3.1) float3 o = float3(.22 * sin(t * .3), .22 * cos(t * .23), t * 1.6), d = look_(q.p * 1.3, .6 * sin(t * .11), .10 * sin(t * .2)); SEEK(twist_, 70, 34, 1) float3 bg = lerp(SPARK, PALE, .55) * (.9 + .5 * hit.x), col = bg;
    [branch] if (on) { FACING(twist_) float id = floor(p.z / 1.2), lv = level((uint)(frac(id * .137) * 24)); float3 c1 = fmod(id, 3) < 1 ? SPARK : fmod(id, 3) < 2 ? MAIN : PALE; if (k > .5 && k < 1.5) col = c1 * (.55 + 1.1 * lv + .5 * hit.x) + PALE * sq(lv) * .5; else if (k > 1.5) col = lerp(SPARK, PALE, .3) * (.6 + 1.2 * pulse3((p.z - o.z) * 1.5)); else { float3 u = p; u.xy = turn(u.xy, u.z * .23 + .5 * sin(u.z * .11)); float s = abs(u.x) > abs(u.y) ? u.y : u.x; float2 g = float2(s * 2.6, u.z * 2.5); float2 f = abs(frac(g) - .5); float4 h = hash4(floor(g) + 5); col = body3(lerp(SECOND, GROUND, .45), n, d, normalize(float3(0, .4, -.8))) * .75; col += lerp(MAIN, SPARK, h.y) * step(.68, h.x) * smoothstep(.40, .34, max(f.x, f.y)) * (.25 + 1.1 * level((uint)(h.z * 24))); float near_ = exp(-abs((frac(p.z / 1.2) - .5) * 1.2) * 3); col += c1 * near_ * (.12 + .40 * lv); col = lerp(col, sky(reflect(d, n)), .15); } col = lerp(bg, col, exp(-z * z * .0040)); }
    float sp = streaks(q.p, 0, q.t, 50); col += PALE * sp * .22 * smoothstep(.4, 1.4, length(q.p)); LEAVE(p.z * .03)
}
// Slabs as high as houses stand in the mist, with light in their seams.
float monoliths_(float3 p, out float k)
{
    float2 c = floor(p.xz / 3.4), v = (frac(p.xz / 3.4) - .5) * 3.4; float4 h = hash4(c + 11); float d = p.y; k = 0; if (abs(c.x + .5) > .6 && h.w > .25) { float2 u = turn(v - (h.xy - .5) * .8, (h.z - .5) * .7); float H = 2.2 + 3.4 * h.w; float b = box3(float3(u.x, p.y - H * .5, u.y), float3(.62 + .25 * h.x, H * .5, .24)); float seam = min(abs(u.x + (h.y - .5) * .6), abs(p.y - H * (.35 + .4 * h.x))); if (b < d) { d = b; k = seam < .035 && b < .02 && abs(u.y) > .235 && u.x * u.x < .36 ? 2 : 1; } } return min(d, 1.6) * .92;
}
float4 monoliths(At q)
{
    ROOM(.55) float3 o = float3(.5 * sin(t * .23), 1.05 + .08 * sin(t * .4), t * 1.2), d = look_(q.p, 0, .22 * sin(t * .19)); d.y += .10; SEEK(monoliths_, 66, 40, 1) float2 s = d.xy / max(d.z, .2); float3 bg = lerp(lerp(MAIN, PALE, .35), lerp(SECOND, GROUND, .45), saturate(pow(abs(d.y) * 1.5, .7))); bg += lerp(SPARK, PALE, .5) * exp(-max(length(s - float2(.1, .42)) - .30, 0) * 6) * (.45 + .3 * low.x); bg = lerp(bg, lerp(PALE, SPARK, .2), smoothstep(.306, .30, length(s - float2(.1, .42)))); float3 col = bg;
    [branch] if (on) { FACING(monoliths_) float2 id = floor(p.xz / 3.4); float lv = level((uint)(hash(id + 2) * 24)); float3 l = normalize(float3(.15, .55, .8)); if (k > 1.5) col = lerp(SPARK, PALE, .45) * (.55 + 1.2 * lv + .5 * hit.x); else if (k > .5) { col = body3(lerp(GROUND, SECOND, .75), n, d, l) * (.75 + .4 * noise(p.xy * float2(2, 7) + p.z * 3)); col += SPARK * (.05 + .22 * lv); } else { float w = noise(p.xz * 2 + q.t * .1); col = lerp(SECOND, GROUND, .35) * (.8 + .3 * w); float3 r = d; r.y = -r.y; col = lerp(col, lerp(MAIN, PALE, .3), .22 + .35 * pow(1 - abs(d.y), 5)); col += lerp(SPARK, PALE, .3) * pulse3(z * 1.3) * .5; } col = lerp(bg, col, exp(-z * z * .0032)); }
    float fog = fbm(float2(q.p.x * .8 - q.t * .10, q.p.y * 2.4)); col = lerp(col, lerp(MAIN, PALE, .5), saturate(fog - .35) * smoothstep(-.5, .9, q.p.y) * .75); LEAVE(z * .012 + d.y * .2)
}
// Along a trench in a hull, under fire.
float trench_(float3 p, out float k)
{
    float x = abs(p.x); float2 g = float2(p.y * 1.25, p.z * .62), c = floor(g), f = (frac(g) - .5) / float2(1.25, .62); float side = p.x > 0 ? 9 : 0; float4 h = hash4(c + side); float out_ = .10 + .42 * h.x * h.x; float d = box3(float3(x - 1.65, f), float3(out_, .36, .74)) - .01; k = h.y; d = min(d, 1.70 - x); float2 g2 = float2(p.x * 1.1, p.z * .8), c2 = floor(g2), f2 = (frac(g2) - .5) / float2(1.1, .8); float4 h2 = hash4(c2 + 40); float fl2 = box3(float3(f2.x, p.y + 1.35, f2.y), float3(.41, .06 + .22 * h2.x, .56)); if (fl2 < d) { d = fl2; k = h2.y; } d = min(d, p.y + 1.32); float br = (frac(p.z / 9) - .5) * 9; float bridge = box3(float3(x, p.y - .95, br), float3(1.8, .13, .34)); if (bridge < d) { d = bridge; k = 2; } return d * .80;
}
float4 trench(At q)
{
    ROOM(3.2) float3 o = float3(.45 * sin(t * .31), -.20 + .28 * sin(t * .23), t * 1.9), d = look_(q.p * 1.1, .30 * sin(t * .27), .10 * sin(t * .19)); SEEK(trench_, 74, 40, 1) float2 s = d.xy / max(d.z, .1); float3 bg = lerp(GROUND, SECOND, .4) + lerp(MAIN, PALE, .4) * exp(-length(s - float2(0, .06)) * 5) * (.9 + .8 * hit.x); { float2 g = s * 30; float4 h = hash4(floor(g)); bg += PALE * step(.84, h.x) * exp(-length(frac(g) - .5) * 8) * step(0, d.y); } float3 col = bg;
    [branch] if (on) { FACING(trench_) float3 tint_ = k > 1.5 ? lerp(PALE, MAIN, .4) : lerp(lerp(SECOND, GROUND, .25), MAIN, .25 + .45 * k); col = body3(tint_, n, d, normalize(float3(.2, .9, -.3))) * (.72 + .5 * saturate(p.y + 1.2)); float2 w = float2(p.y * 7, p.z * 4.5); if (abs(n.y) > .6) w = float2(p.x * 7, p.z * 4.5); float4 h = hash4(floor(w)); float2 e = abs(frac(w) - .5); col += lerp(SPARK, PALE, h.y) * step(.86, h.x) * smoothstep(.36, .26, max(e.x, e.y)) * (.35 + 1.2 * level((uint)(h.z * 24))) * exp(-z * .05); col += lerp(SPARK, MAIN, .3) * pulse3((p.z - o.z)) * .65; col = lerp(bg, col, exp(-z * z * .0026)); }
    [unroll] for (int j = 0; j < 7; j++) { float4 h = hash4(float2(j, 15)); float age = frac(q.t * (.7 + .3 * h.x) + h.y), zz = j % 2 ? 40 * age + .5 : 40 * (1 - age) + .5; float2 b = (h.zw - .5) * float2(2.2, 1.3), s0 = b / zz, s1 = b / (zz + 5); float2 a = q.p * float2(1, -1) * 1.1 / 1.55 - s1, e = s0 - s1; float u = saturate(dot(a, e) / dot(e, e)), dd = length(a - e * u); col += (j % 2 ? SPARK : lerp(PALE, MAIN, .3)) * (exp(-dd * (70 + 14 * zz)) * 1.4 + exp(-dd * 22) * .18) * saturate(1.3 - zz * .025) * (.6 + .8 * hit.x); }
    LEAVE(p.z * .02 + k * .15)
}
// ---- In his manner: a cellar, a maw, a tent ----
float cellar_(float3 p, out float k)
{
    p.x += .10 * sin(p.y * 1.7 + p.z * .6); p.y += .06 * sin(p.z * .9 + time.x * .2); float x = abs(p.x), y = p.y, f = (frac(p.z / 2.2) - .5) * 2.2, id = floor(p.z / 2.2); float wall = 1.25 - x; k = 0; float d = wall; float fl_ = min(y, 2.35 - y); if (fl_ < d) { d = fl_; k = 1; } float open_ = .5 * sq(saturate(sin(time.x * .5 + id * 2.1 + (p.x > 0 ? 2 : 0)))); float3 u = float3(x - 1.25, y - .88, f + .42); u.xz = turn(u.xz, open_ * 1.3); float door = box3(u - float3(0, 0, .42), float3(.045, .86, .42)); if (door < d) { d = door; k = 2; } float fr = max(box3(float3(x - 1.23, y - .92, f), float3(.07, .98, .54)), -box3(float3(x - 1.23, y - .88, f), float3(.3, .88, .44))); if (fr < d) { d = fr; k = 3; } float3 b = float3(p.x - .16 * sin(time.y * 1.1 + id), y - 1.78, f); float bulb = length(b) - .10; if (bulb < d) { d = bulb; k = 4; } float cord = max(length(b.xz) - .012, abs(b.y - .32) - .3); if (cord < d) { d = cord; k = 3; } return d * .72;
}
float4 cellar(At q)
{
    ROOM(.8) float3 o = float3(.16 * sin(t * .5), 1.12 + .05 * abs(sin(t * 1.6)), t * 1.0), d = look_(q.p * 1.1, .10 * sin(t * .37), .18 * sin(t * .27)); SEEK(cellar_, 66, 19, 1) float3 bg = lerp(GROUND, INK, .3), col = bg;
    [branch] if (on) { FACING(cellar_) float id = floor(p.z / 2.2), side = p.x > 0 ? 1 : 0, lv = level((uint)(frac(id * .137 + side * .31) * 24)), f = (frac(p.z / 2.2) - .5) * 2.2; float3 lamp = normalize(float3(-p.x, 1.78 - p.y, -f)); float fall = 1 / (1 + 1.1 * dot(float3(p.x, 1.78 - p.y, f), float3(p.x, 1.78 - p.y, f))); float cel = smoothstep(.10, .16, dot(n, lamp) * fall) * .5 + smoothstep(.34, .42, dot(n, lamp) * fall) * .5; float3 tint_ = k < .5 ? (frac(p.z * 2.3) < .5 ? MAIN : lerp(MAIN, SECOND, .55)) : k < 1.5 ? (p.y > 1 ? lerp(SECOND, GROUND, .4) : fmod(abs(floor(p.x * 2.2) + floor(p.z * 2.2)), 2) < .5 ? PALE : INK) : k < 2.5 ? lerp(SPARK, MAIN, .35 * side) : k < 3.5 ? INK : PALE; col = tint_ * (.30 + .75 * cel) * (.80 + .5 * low.x + .3 * lv);
      if (k > 1.5 && k < 2.5) { float2 e = float2(f, p.y - 1.05); float lid = .15 * (.35 + .65 * step(.2, lv + .3 * hit.x)); float ey = max(length(e - float2(0, .16)) - .30, length(e + float2(0, .16)) - .30); col = lerp(col, INK, smoothstep(.03, .02, ey)); col = lerp(col, PALE, smoothstep(.0, -.01, ey)); float ir = length(e - float2(.05 * sin(t + id), 0)); col = lerp(col, MAIN, smoothstep(.115, .105, ir) * step(ey, 0)); col = lerp(col, INK, smoothstep(.060, .05, ir) * step(ey, 0)); }
      if (k > 3.5) col = lerp(PALE, SPARK, .3) * 1.35; float edge = smoothstep(.34, .16, abs(dot(n, d))) * step(z, 9); col = lerp(col, INK, edge * .55 * step(k, 3.4)); col += SPARK * pulse3(z * 1.6) * .35; col = lerp(bg, col, exp(-z * z * .017)); }
    LEAVE(z * .03 + k * .13)
}
float maw_(float3 p, out float k)
{
    p.xy -= float2(.35 * sin(p.z * .5), .28 * cos(p.z * .41)); float a = atan2(p.y, p.x), r = length(p.xy), sq_ = .10 * sin(p.z * 1.1 - time.x * 1.2) + .06 * low.x; float R = 1.32 + sq_ + .10 * sin(p.z * 5.2) + .04 * sin(a * 5 + p.z); float d = (R - r) * .72; k = 0; float zc = p.z / 1.5, id = floor(zc), f = (frac(zc) - .5) * 1.5; float N = 14, s = a / TAU * N + .5 * fmod(abs(id), 2), v = (frac(s) - .5) * TAU / N * max(r, .3); float h = hash(float2(floor(s) + N * step(s, 0), id)), L = .30 + .26 * h, up = R - .02 - r; float cone = (length(float2(v, f - .10 * up)) - .13 * saturate(1 - up / L)) * .8; cone = max(cone, up - L); if (cone < d) { d = cone; k = 1; } float tg = length(float2(p.x * .62, p.y + R - .10 - .05 * sin(p.z * 2.2 - time.x * 2))) - .26; if (tg * .7 < d) { d = tg * .7; k = 2; } return d * .82;
}
float4 maw(At q)
{
    ROOM(1.7) float3 o = float3(.35 * sin(t * .5), .28 * cos(t * .41) + .16, t), d = look_(q.p * 1.2, .16 * sin(t * .2), .22 * cos(t * .5)); d.yz = turn(d.yz, -.10 * sin(t * .41)); SEEK(maw_, 68, 15, 1) float3 bg = lerp(SPARK, PALE, .25) * (.9 + .5 * hit.x), col = bg; { float a = atan2(q.p.y, q.p.x); bg = lerp(bg, MAIN, step(.5, frac(a / TAU * 14 + q.t * .1)) * .8); col = bg; }
    [branch] if (on) { FACING(maw_) float lit = dot(n, normalize(float3(-.35, .55, -.75))), cel = .45 + .35 * smoothstep(-.05, .03, lit) + .30 * smoothstep(.55, .62, lit); float lv = level((uint)(frac(floor(p.z / 1.5) * .17) * 24)); float3 tint_ = k < .5 ? lerp(MAIN, SECOND, .5 + .5 * sin(p.z * 5.2)) : k < 1.5 ? PALE : lerp(SPARK, MAIN, .25); col = tint_ * cel * (.80 + .35 * low.x + .4 * lv * step(.5, k)); float e = abs(dot(n, d)); col = lerp(col, INK, smoothstep(.30, .18, e)); if (k < .5) col += SPARK * (pulse3(p.z - o.z) * .5); col += PALE * smoothstep(.93, .96, dot(reflect(d, n), normalize(float3(-.4, .7, -.6)))) * .6; col = lerp(bg, col, exp(-z * z * .014)); }
    LEAVE(p.z * .04 + k * .15)
}
float4 bigtop(At q)
{
    ROOM(1.3) float3 o = float3(.25 * sin(t * .4), .2 * cos(t * .33), t * 1.5), d = look_(q.p * 1.2, t * .12, .20 * sin(t * .29)); float R = 1.5; o.xy *= .8; float A = dot(d.xy, d.xy), B = dot(o.xy, d.xy), C = dot(o.xy, o.xy) - R * R; z = (-B + sqrt(B * B - A * C)) / max(A, 1e-4); z = min(z, 60); p = o + d * z; float a = atan2(p.y, p.x) / TAU, tw = a * 10 + p.z * .22 + .35 * sin(p.z * .35), s = frac(tw), id = floor(tw), aa = px() * (.6 + z * z * .22), w = saturate(aa * 1.2); float3 bg = lerp(SPARK, PALE, .5) * (.95 + .5 * hit.x);
    float lv = level((uint)(frac(id * .1 + .03) * 23)); float3 c1 = fmod(abs(id), 2) < .5 ? PALE : fmod(abs(id), 4) < 1.5 ? MAIN : SECOND; float edge = min(s, 1 - s); float fold = .72 + .38 * sin(s * 3.14159); float3 col = c1 * fold * (.72 + .5 * lv + .15 * low.x); col = lerp(col, INK, smoothstep(.035 + w * .5, .02, edge) * (1 - .7 * w));
    // Bulbs in rows, one ring after the other, and garlands of flags.
    float zc = p.z / 2.4, ri = floor(zc), f = (frac(zc) - .5) * 2.4, sag = .30 * (4 * sq(frac(a * 5) - .5)); float2 fg = float2((frac(a * 30) - .5) * TAU * R / 30, f - sag * .8 + .1); float flag = max(abs(fg.x) - .13 * saturate(1 - (fg.y - .0) / .34), max(-fg.y, fg.y - .34)); float fid = floor(a * 30) + ri * 3; float3 fc = fmod(abs(fid), 3) < .5 ? SPARK : fmod(abs(fid), 3) < 1.5 ? PALE : MAIN; col = lerp(col, INK, smoothstep(.025, .012, flag)); col = lerp(col, fc * (.9 + .4 * hit.x), smoothstep(.0, -.012, flag)); float2 bb = float2((frac(a * 24) - .5) * TAU * R / 24, f + .75); float bl = length(bb), on_ = step(.4, frac(floor(a * 24) * .5 + floor(time.y * 3) * .5) + .5 * hit.x); col = lerp(col, INK, smoothstep(.085, .075, bl)); col = lerp(col, lerp(SPARK, PALE, .6) * (.55 + .75 * on_), smoothstep(.065, .055, bl)); col += SPARK * exp(-bl * 7) * (.12 + .4 * on_); col = lerp(bg, col, exp(-z * z * .0045));
    // Paper falls.
    [unroll] for (int j = 0; j < 3; j++) { float S = 6 - 1.6 * j; float2 g = q.p * S * (1 - .0 * j) + float2(sin(q.t + j) * .3, -q.t * (.8 + .3 * j)) + j * 5; float4 h = hash4(floor(g) + j * 9); float2 v = turn(frac(g) - .5 - (h.xy - .5) * .5, q.t * 2 * (h.z - .5) + h.w * 9); v.y /= .25 + .75 * abs(sin(q.t * 2.4 + h.x * 9)); float d2 = max(abs(v.x) - .10, abs(v.y) - .055); float3 c = h.z < .75 ? SPARK : MAIN; col = lerp(col, INK, smoothstep(.035, .02, d2) * step(.62, h.z)); col = lerp(col, c, smoothstep(.01, -.01, d2) * step(.62, h.z)); }
    LEAVE(p.z * .03 + a)
}
// ---- And in the manner of that album: an engine, a crossing at night, a bottle from within ----
float engine_(float3 p, out float k)
{
    float s = p.x > 0 ? 1 : -1, zc = p.z / 1.5 + (s > 0 ? .5 : 0), id = floor(zc), f = (frac(zc) - .5) * 1.5; float2 v = turn(float2(abs(p.x), p.y + .9), .62); float ph = time.x * 3.4 + id * 1.9 + (s > 0 ? 1.1 : 0), y = 1.62 + .34 * sin(ph); k = 0; float d; float r = length(float2(v.x, f)); float pis = max(r - .47 + .025 * step(.5, frac((v.y - y) * 9)) * step(0, v.y - y), abs(v.y - y) - .24); float sleeve = max(abs(r - .56) - .035, abs(v.y - 1.75) - .72); sleeve = max(sleeve, -(v.x + .15)); float rod_ = max(length(float2(v.x + .14 * cos(ph) * (y - v.y), f)) - .10, max(v.y - y, .35 - v.y)); d = pis; if (sleeve < d) { d = sleeve; k = 1; } if (rod_ < d) { d = rod_; k = 2; }
    float2 c = float2(p.x, p.y + .9); float shaft_ = length(c) - .20; if (shaft_ < d) { d = shaft_; k = 1; } float3 w = float3(turn(c, time.x * 3.4 + floor(p.z / .75) * 1.9), (frac(p.z / .75) - .5) * .75); float web_ = max(length(w.xy - float2(.16, 0)) - .42, abs(w.z) - .09); if (web_ < d) { d = web_; k = 3; } float head = box3(float3(v.x, v.y - 2.72, f), float3(.70, .14, .70)) - .03; if (head < d) { d = head; k = 4; } return d * .66;
}
float4 engine(At q)
{
    ROOM(.9) float3 o = float3(.30 * sin(t * .37), .78 + .22 * sin(t * .29), t * 1.0), d = look_(q.p * 1.1, .18 * sin(t * .23), .30 * sin(t * .31)); d.yz = turn(d.yz, .16); SEEK(engine_, 66, 17, 1) float3 bg = lerp(GROUND, SECOND, .45) * (.75 + .5 * low.x) + lerp(MAIN, SPARK, .4) * exp(-length(q.p) * 1.7) * (.30 + .4 * hit.x); float3 col = bg;
    [branch] if (on) { FACING(engine_) float s = p.x > 0 ? 1 : -1, zc = p.z / 1.5 + (s > 0 ? .5 : 0), id = floor(zc), ph = time.x * 3.4 + id * 1.9 + (s > 0 ? 1.1 : 0), fire_ = pow(saturate(sin(ph)), 7), lv = level((uint)(frac(id * .13 + s * .2 + 1) * 24)); float2 v = turn(float2(abs(p.x), p.y + .9), .62); float3 tint_ = k < .5 ? lerp(PALE, SECOND, .35) : k < 1.5 ? lerp(SECOND, MAIN, .35) : k < 2.5 ? MAIN : k < 3.5 ? SPARK : lerp(MAIN, SECOND, .5); col = lerp(body3(tint_, n, d, normalize(float3(-.3, .8, -.5))), sky(reflect(d, n)), .38); float hot_ = exp(-abs(v.y - 2.2) * 2.6) * fire_; col += lerp(SPARK, PALE, .4) * (hot_ * (1.0 + 1.0 * hit.x) + pulse3(z * 1.5) * .35 + (k > 3.5 ? lv * .5 : 0)); col = lerp(bg, col, exp(-z * z * .013)); }
    LEAVE(p.z * .05 + k * .1)
}
float2 deck(float z) { return float2(1.6 * sin(z * .13) + .9 * sin(z * .071 + 1), .8 * sin(z * .09)); }
float overpass_(float3 p, out float k)
{
    float2 v = p.xy - deck(p.z); float a = .22 * cos(p.z * .13); v = turn(v, a); float d = box3(float3(v, 0), float3(1.55, .11, 1)); k = 0; float gr = box3(float3(abs(v.x) - 1.50, v.y - .24, 0), float3(.05, .15, 1)); if (gr < d) { d = gr; k = 1; } float f = (frac(p.z / 7) - .5) * 7; float pil = max(length(float2(v.x, f)) - .30, v.y + .1); if (pil < d) { d = pil; k = 2; } float f2 = (frac(p.z / 3.5) - .5) * 3.5; float post = min(max(length(float2(v.x + 1.55, f2)) - .035, max(v.y - 1.75, -v.y)), rod(float3(v.x, v.y, f2), float3(-1.55, 1.75, 0), float3(-.95, 1.88, 0), .03)); if (post < d) { d = post; k = 2; } float lamp = box3(float3(v.x + .85, v.y - 1.87, f2), float3(.17, .025, .06)); if (lamp < d) { d = lamp; k = 3; }
    float z2 = p.z - time.x * 5.2; float c0 = floor(z2 / 5), fz = (frac(z2 / 5) - .5) * 5; float ln_2 = hash(float2(c0, 4)) < .5 ? .62 : 1.02; float3 u = float3(v.x - ln_2 + .2, v.y - .30, fz); float car = min(box3(u, float3(.24, .09, .52)), box3(u - float3(0, .14, -.05), float3(.18, .08, .26))) - .035; if (car < d) { d = car; k = 4; } return d * .80;
}
float4 overpass(At q)
{
    ROOM(1.8) float2 c = deck(t * 1.9), a = deck(t * 1.9 + 1.6) - c; float3 o = float3(c.x - .35, c.y + .78, t * 1.9), f = normalize(float3(a.x, a.y * .8 - .10, 1.6)), s = normalize(cross(float3(.28 * -cos(o.z * .13), 1, 0), f)), d = normalize(f * 1.35 + s * q.p.x - cross(f, s) * q.p.y); SEEK(overpass_, 70, 34, 1) float h = saturate(d.y * 1.4 + .12); float3 bg = lerp(lerp(MAIN, SPARK, .35), lerp(SECOND, GROUND, .65), pow(h, .5)); { float X = atan2(d.x, d.z) * 13, i = floor(X); float4 r = hash4(float2(i, 6)); float H = .02 + .22 * r.x * r.x + .10 * level((uint)(r.y * 24)); float in_ = step(d.y, H); float3 b = lerp(GROUND, SECOND, .35 + .3 * r.z); float2 wn = float2(frac(X) * 5, d.y * 90); float4 w = hash4(floor(wn) + i * 7); b += lerp(SPARK, PALE, w.y) * step(.70, w.x) * step(.2, frac(wn.x)) * step(.35, frac(wn.y)) * (.35 + .7 * level((uint)(w.z * 24))); bg = lerp(bg, b, in_ * step(-.10, d.y)); bg = lerp(bg, lerp(GROUND, SECOND, .3) + MAIN * .25 * exp(d.y * 8), step(d.y, -.10)); } float3 col = bg;
    [branch] if (on) { FACING(overpass_) float2 v = p.xy - deck(p.z); v = turn(v, .22 * cos(p.z * .13)); float f2 = (frac(p.z / 3.5) - .5) * 3.5; float pool = exp(-(sq(v.x + .75) * .9 + f2 * f2 * .75)) * (.55 + .4 * low.x); float3 tint_ = k < .5 ? lerp(GROUND, SECOND, .45) : k < 1.5 ? lerp(MAIN, SECOND, .4) : k < 2.5 ? lerp(SECOND, GROUND, .4) : k < 3.5 ? PALE : lerp(MAIN, SPARK, hash(float2(floor((p.z - time.x * 5.2) / 5), 9))); col = body3(tint_, n, d, normalize(float3(-.4, .8, -.2))) * .75 + lerp(SPARK, PALE, .5) * pool * (n.y > .5 ? .60 : .22); if (k < .5 && n.y > .5) { float aa = .012 + .004 * z; float l = smoothstep(.025 + aa, .02, abs(abs(v.x) - 1.32)) + smoothstep(.025 + aa, .02, abs(v.x + .05)) * step(.45, frac(p.z * .5)); col = lerp(col, PALE * (.55 + pool), saturate(l) * .85); col += SPARK * pulse3(p.z - o.z) * .40; } if (k > 2.5 && k < 3.5) col = lerp(PALE, SPARK, .3) * (1.2 + .5 * hit.x); if (k > .5 && k < 1.5) col += SPARK * smoothstep(.05, .02, abs(v.y - .30)) * (.6 + .8 * level((uint)(frac(p.z * .05) * 24)));
      if (k > 3.5) { float fz = (frac((p.z - time.x * 5.2) / 5) - .5) * 5; col = lerp(col, sky(reflect(d, n)), .3); col += SPARK * step(fz, -.50) * step(abs(v.y - .33), .045) * (1.3 + hit.x); } col = lerp(bg, col, exp(-z * z * .0028)); }
    LEAVE(z * .012 + k * .1)
}
float tank_(float3 p, out float k)
{
    float r = length(p.xy), f = (frac(p.z / 2.6) - .5) * 2.6; float d = 1.75 - r - .03 * sin(atan2(p.y, p.x) * 5 + p.z * .8); k = 0; float ring_ = length(float2(r - 1.70, f)) - .10; if (ring_ < d) { d = ring_; k = 1; } float3 C = float3(1.15, 1.15, 1.3), u = p + float3(0, -time.x * .55, 0), c = floor(u / C), v = (frac(u / C) - .5) * C; float4 h = hash4(c.xz + c.y * 7.7); v -= (h.xyz - .5) * .55; v.x += .05 * sin(time.y * 2 + h.w * 9); float R = (.07 + .24 * h.w * h.w) * (1 + .22 * low.x + .18 * hit.x * step(.5, h.x)); float b = h.z < .25 || r > 1.62 ? .35 : length(v) - R; b = max(b, .55 - length(p.xy - float2(.0, .0)) * 1.0 - .2); if (b < d) { d = b; k = 2; } return d * .82;
}
float4 tank(At q)
{
    ROOM(.7) float3 o = float3(.22 * sin(t * .4), .22 * cos(t * .31), t * 1.1), d = look_(q.p * 1.1, .20 * sin(t * .19), .24 * sin(t * .27)); SEEK(tank_, 60, 17, 1) float3 bg = lerp(MAIN, PALE, .35) * (.85 + .4 * low.x), col = bg; { float a = atan2(q.p.y, q.p.x); }
    [branch] if (on) { FACING(tank_) float lv = level((uint)(frac(floor(p.z / 2.6) * .21) * 24)); float ca = pow(1 - abs(sin(p.z * 2.4 + 3 * noise(p.xz * 1.4 + q.t * .3)) * sin(atan2(p.y, p.x) * 4 + 3 * noise(p.yz * 1.3 - q.t * .25))), 5); if (k < .5) { col = body3(lerp(lerp(SECOND, MAIN, .45), GROUND, .25), n, d, normalize(float3(-.3, .8, -.4))) + lerp(SPARK, PALE, .4) * ca * (.30 + .6 * low.x) + SPARK * pulse3(p.z - o.z) * .4; } else if (k < 1.5) col = lerp(lerp(PALE, MAIN, .3) * (.45 + .7 * lv), sky(reflect(d, n)), .35) + SPARK * lv * .5; else { float f = pow(1 - saturate(-dot(n, d)), 2.2); float3 r = refract(d, n, .8); float3 thru = lerp(lerp(MAIN, SECOND, .5), PALE, saturate(.5 + .6 * r.y)); col = lerp(thru * .85, lerp(PALE, SPARK, .25), f * .85) + PALE * smoothstep(.90, .97, dot(reflect(d, n), normalize(float3(-.4, .7, -.6)))); } col = lerp(bg, col, exp(-z * z * .0105)); }
    LEAVE(p.z * .05 + k * .12)
}
// ---- His alone: as games looked when discs were new ----
// Few flat sides, coarse pictures on them that swim a little, light in steps, and a thick mist. The outlines stay clean.
float chunk(float3 v) { v = abs(v); return max(max(dot(v, .577) * .98, max(v.x, max(v.y, v.z)) * .90), max(dot(v.xy, .707), max(dot(v.yz, .707), dot(v.zx, .707))) * .97); }
float coarse(float2 u, float z, float s) { u += .05 * float2(sin(u.y * 1.7 + time.x * .6), cos(u.x * 1.3 + time.x * .5)) * saturate(z * .15); float a = hash(floor(u * 7) + s), b = hash(floor(u * 3) + s * 3), k = saturate(1.5 - z * .13); return lerp(.5, a * .45 + b * .55, k); }
float2 on_side(float3 p, float3 n) { n = abs(n); return n.y > max(n.x, n.z) ? p.xz : n.x > n.z ? p.zy : p.xy; }
float steps3(float l) { l *= 5; return (floor(l) + smoothstep(.35, .65, frac(l))) / 5; }
float3 old3(float3 tint_, float3 p, float3 n, float z, float3 l) { float x = coarse(on_side(p, n), z, 3); return tint_ * (.55 + .75 * x) * (.30 + .85 * steps3(saturate(dot(n, l) * .6 + .4))); }
float3 mist(float3 col, float3 fog, float z, float k) { return lerp(fog, col, exp(-z * z * k)); }
// A street at night that never ends.
float suburb_(float3 p, out float k)
{
    float x = abs(p.x), zc = p.z / 5.2 + (p.x > 0 ? .37 : 0), id = floor(zc), f = (frac(zc) - .5) * 5.2; float4 h = hash4(float2(id, p.x > 0 ? 3 : 8)); float d = p.y + .06 * step(x, 1.5); k = x < 1.5 ? 0 : 1; float3 v = float3(x - 4.2 - .6 * h.x, p.y, f); float H = 1.3 + 1.0 * h.y, W = 1.35 + .3 * h.z; float body_ = box3(v - float3(0, H * .5, 0), float3(1.35, H * .5, W)); float roof = max(dot(float2(abs(v.z), v.y - H - 1.05), float2(.60, .80)), abs(v.x) - 1.55); roof = max(roof, H - .02 - v.y); if (body_ < d) { d = body_; k = 2; } if (roof < d) { d = roof; k = 3; }
    float chim = box3(v - float3(-.2, H + .8, W * .45), float3(.14, .5, .14)); if (chim < d) { d = chim; k = 3; } float lf = (frac(p.z / 5.2 + (p.x > 0 ? .87 : .5)) - .5) * 5.2; float3 l = float3(x - 1.85, p.y, lf); float post = min(max(max(abs(l.x), abs(l.z)) - .035, l.y - 2.35), box3(l - float3(-.32, 2.36, 0), float3(.34, .035, .04))); if (post < d) { d = post; k = 4; } float lamp = box3(l - float3(-.62, 2.28, 0), float3(.12, .06, .09)); if (lamp < d) { d = lamp; k = 5; }
    float fz = (frac(p.z / .5) - .5) * .5; float fence = max(box3(float3(x - 2.35, p.y - .28, fz), float3(.02, .28 , .085)), dot(float2(abs(fz), p.y - .55), float2(.7, .7))); if (fence < d && h.w > .35) { d = fence; k = 6; } return d * .84;
}
float4 suburb(At q)
{
    ROOM(.8) float3 o = float3(.45 * sin(t * .3), 1.15 + .04 * abs(sin(t * 2.6)), t * 1.25), d = look_(q.p, .05 * sin(t * .37), .28 * sin(t * .23)); d.y += .06; SEEK(suburb_, 72, 24, 1) float3 fog = lerp(lerp(MAIN, SECOND, .55), GROUND, .35) * (.70 + .30 * low.x); float2 s = d.xy / max(d.z, .2); float3 bg = lerp(fog, GROUND, saturate(d.y * 1.4)); float mo = chunk(float3(s - float2(-.32, .52), 0) * 1.0) - .15; bg = lerp(bg, lerp(PALE, MAIN, .25 * coarse(s * 5, 0, 1)), smoothstep(.006, -.006, mo)); bg += MAIN * exp(-max(mo, 0) * 5) * .25; float3 col = bg;
    [branch] if (on) { FACING(suburb_) float zc = p.z / 5.2 + (p.x > 0 ? .37 : 0), id = floor(zc), f = (frac(zc) - .5) * 5.2; float4 h = hash4(float2(id, p.x > 0 ? 3 : 8)); float3 tint_ = k < .5 ? lerp(GROUND, SECOND, .35) : k < 1.5 ? lerp(SECOND, GROUND, .3) : k < 2.5 ? lerp(lerp(MAIN, PALE, h.x * .5), SECOND, h.y) : k < 3.5 ? lerp(GROUND, MAIN, .25) : k < 4.5 ? INK * 3 : k < 5.5 ? PALE : lerp(PALE, SECOND, .35); col = old3(tint_, p, n, z, normalize(float3(-.4, .8, -.4))) * .75; float lf = (frac(p.z / 5.2 + (p.x > 0 ? .87 : .5)) - .5) * 5.2, lx = abs(p.x) - 1.25; float lv = level((uint)(frac(id * .21 + (p.x > 0 ? .5 : 0)) * 24)), flick = .55 + .7 * lv + .35 * hit.x; if (k < 1.5) col += lerp(SPARK, PALE, .3) * steps3(exp(-(lx * lx + lf * lf) * .8)) * flick * .75; if (k < .5) col = lerp(col, PALE * .8, smoothstep(.07, .05, abs(p.x)) * step(.5, frac(p.z * .6)) * .7); if (k > 4.5 && k < 5.5) col = lerp(SPARK, PALE, .5) * (.7 + flick);
      if (k > 1.5 && k < 2.5) { float2 w = abs(n.x) > .5 ? float2(f / 1.1, p.y / .95 - .05) : float2(p.x / 1.1, p.y / .95 - .05); float2 g = abs(frac(w) - .5), c = floor(w); float in_ = smoothstep(.27, .25, max(g.x, g.y)), bar_2 = smoothstep(.02, .04, min(g.x, g.y)); float4 r = hash4(c + id * 7); float on_ = step(.35, r.x); col = lerp(col, on_ * lerp(SPARK, PALE, .35) * (.35 + 1.0 * level((uint)(r.y * 24)) + .3 * hit.x) * bar_2 + (1 - on_) * INK, in_); } col = mist(col, fog, z, .0068); }
    float ml = fbm(float2(q.p.x * .9 - q.t * .12, q.p.y * 2 + 2)); col = lerp(col, lerp(MAIN, PALE, .25), smoothstep(.45, .8, ml) * smoothstep(-.2, 1, q.p.y) * .35); LEAVE(z * .02)
}
// Hands as high as trees come up out of the ground.
float hands3_(float3 p, out float k)
{
    float2 c = floor(p.xz / 3.4), v2 = (frac(p.xz / 3.4) - .5) * 3.4; float4 h = hash4(c + 21); k = 0; if (p.y > 3.6) return p.y - 3.1; float gr = p.y; [branch] if (p.y < .5) gr += .10 * coarse(p.xz * .4, 9, 1) + .12 * noise(p.xz * .8); float cap = .30 + 1.7 - max(abs(v2.x), abs(v2.y)); if (abs(c.x + .5) < .6 || h.w < .22) return min(gr, cap) * .85; float up = .55 + .65 * level((uint)(h.x * 24)); float3 v = float3(v2 - (h.xy - .5) * .8, p.y).xzy; v.xz = turn(v.xz, h.z * 6.3 + .15 * sin(time.x * .5)); v.y -= up - .55; v /= .95 + .55 * h.y; float wr = max(max(abs(v.x) * .9 + abs(v.z) * .5, abs(v.z)) - .20, v.y - .62); float palm = box3(v - float3(0, .86, 0), float3(.27, .27, .085)) - .05; float d = min(wr, palm); float curl = .35 + .45 * sin(time.x * .7 + h.x * 9) - .35 * hit.x;
    float far_ = length(v - float3(.05, 1.05, -.1)) - .95; if (far_ > .25) { d = min(d, far_); k = d < gr ? 1 + h.z * .9 : 0; return min(min(d * .95, gr), cap) * .85; }
    [unroll] for (int j = 0; j < 4; j++) { float x = -.24 + .16 * j, L = j == 0 ? .26 : j == 3 ? .24 : .33; float3 a = float3(x, 1.14, 0), b = a + float3(x * .25, L * .95, -L * .25 * curl), e = b + float3(x * .1, L * (.75 - .7 * saturate(curl)), -L * (.35 + .8 * saturate(curl))); d = min(d, min(rod(v, a, b, .072), rod(v, b, e, .060))); } d = min(d, min(rod(v, float3(.28, .78, 0), float3(.50, 1.0, -.08), .075), rod(v, float3(.50, 1.0, -.08), float3(.54, 1.22, -.18 - .1 * curl), .062))); k = d < gr ? 1 + h.z * .9 : 0; d *= .95; return min(min(d, gr), cap) * .85;
}
float4 fingers(At q)
{
    ROOM(.7) float3 o = float3(.5 * sin(t * .3), 1.35 + .05 * abs(sin(t * 2)), t * 1.1), d = look_(q.p, .06 * sin(t * .4), .30 * sin(t * .21)); SEEK(hands3_, 58, 20, 1) float3 fog = lerp(MAIN, SECOND, .35) * (.70 + .35 * low.x); float2 s = d.xy / max(d.z, .2); float3 bg = lerp(fog, lerp(SPARK, MAIN, .5), exp(-abs(d.y) * 5) * .5); float a = atan2(s.x, s.y - .30); bg = lerp(bg, bg * .72, step(.5, frac(a / TAU * 18 + q.t * .03)) * saturate(d.y * 3)); float eye = max(length(s - float2(0, .05)) , length(s - float2(0, .55))) - .42; bg = lerp(bg, INK, smoothstep(.02, .012, eye)); bg = lerp(bg, PALE, smoothstep(.0, -.008, eye)); float ir = length(s - float2(.10 * sin(t * .5), .30)); bg = lerp(bg, MAIN, smoothstep(.135 + .03 * hit.x, .125 + .03 * hit.x, ir) * step(eye, 0)); bg = lerp(bg, INK, smoothstep(.075, .065, ir) * step(eye, 0)); float3 col = bg;
    [branch] if (on) { FACING(hands3_) float3 tint_ = k < .5 ? lerp(SECOND, GROUND, .45) : k < 1.45 ? lerp(PALE, MAIN, .18) : lerp(MAIN, SPARK, .25); col = old3(tint_, p, n, z, normalize(float3(-.4, .7, -.5))); float e = abs(dot(n, d)); if (k > .5) { col = lerp(col, INK, smoothstep(.26, .15, e) * saturate(1.6 - z * .1)); col += SPARK * .35 * hit.x * pow(1 - e, 3); } else col += lerp(SPARK, PALE, .3) * pulse3(p.z - o.z) * .55; col = mist(col, fog, z, .0078); } LEAVE(z * .02 + k * .1)
}
// Eyes of few sides float and follow whoever comes.
float stare_(float3 p, out float k)
{
    float3 C = float3(2.7, 2.5, 2.7), c = floor(p / C), v = (frac(p / C) - .5) * C; float4 h = hash4(c.xz + c.y * 9.1); k = h.x; if (h.w < .36 || abs(c.x + .5) < .6 && abs(c.y + .5) < .6) return .95; v -= (h.xyz - .5) * float3(.9, .7, .9); float R = .30 + .34 * h.y; float d = chunk(v) - R * (1 + .08 * hit.x); float3 u = v; u.z = max(u.z, 0); float n = max(max(abs(v.x) * .87 + abs(v.y) * .5, abs(v.y)) - R * .34, -v.z); d = min(d, max(max(abs(v.x + .08 * sin(v.z * 5 - time.x * 3 + h.x * 9)), abs(v.y + .08 * cos(v.z * 4 - time.x * 2.5))) - .055 * saturate(1.3 - v.z * .8), max(-v.z, v.z - 1.15))); return min(d * .82, .95);
}
float4 stare(At q)
{
    ROOM(.9) float3 o = float3(.4 * sin(t * .3), .3 * sin(t * .37), t * 1.1), d = look_(q.p, .20 * sin(t * .23), .16 * sin(t * .27)); SEEK(stare_, 64, 19, 1) float3 fog = lerp(SECOND, MAIN, .35 + .3 * low.x) * (.75 + .25 * low.x), bg = fog; float2 s = d.xy / max(d.z, .2); float a = atan2(s.y, s.x), r = length(s); bg = lerp(bg, lerp(MAIN, SPARK, .4), step(.5, frac(a / TAU * 12 + log(r + .05) * 1.1 - q.t * .12)) * .55 * smoothstep(.05, .5, r)); float3 col = bg;
    [branch] if (on) { FACING(stare_) float3 C = float3(2.7, 2.5, 2.7), c = floor(p / C), v = (frac(p / C) - .5) * C; float4 h = hash4(c.xz + c.y * 9.1); v -= (h.xyz - .5) * float3(.9, .7, .9); float R = .30 + .34 * h.y; float3 to = normalize(-d + float3(.25 * sin(time.y + h.x * 9), .2 * cos(time.y * .8 + h.y * 9), 0)); float3 w = v / max(length(v), .01); float near_ = acos(clamp(dot(w, to), -1, 1)); float front = step(length(v), R * 1.35); float lv = level((uint)(h.x * 24)); float ir = .52 + .10 * lv; float3 tint_ = front < .5 ? lerp(MAIN, SPARK, .3) : PALE; col = old3(tint_, p * 1.4, n, z, normalize(float3(-.4, .7, -.5))); [branch] if (front > .5) { float vein = abs(sin(near_ * 7 + 3 * coarse(w.xy * 4, 0, h.x))); col = lerp(col, MAIN, smoothstep(.13, .06, vein) * smoothstep(.7, 1.2, near_) * .8); col = lerp(col, INK, smoothstep(ir + .07, ir + .05, near_)); col = lerp(col, lerp(SPARK, MAIN, h.z) * (.7 + .6 * lv), smoothstep(ir + .01, ir - .01, near_)); col = lerp(col, INK, smoothstep(.27 - .07 * hit.x, .25 - .07 * hit.x, near_)); float3 gl = normalize(to + float3(-.22, .25, 0)); col = lerp(col, PALE * 1.2, smoothstep(.13, .11, acos(clamp(dot(w, gl), -1, 1)))); } float e = abs(dot(n, d)); col = lerp(col, INK, smoothstep(.28, .16, e) * saturate(1.6 - z * .1)); col = mist(col, fog, z, .0085); } LEAVE(z * .02 + k * .3)
}
// Sets piled up in the dark, all of them on.
float pile_(float3 p, out float k)
{
    float side = p.x > 0 ? 1 : 0, x = abs(p.x); float3 C = float3(1.15, 1.02, 1.15), u = float3(x - 1.55, p.y, p.z); float2 c = floor(u.yz / C.yz); float4 h = hash4(c + side * 17); float3 v = float3(u.x - .55 - .30 * (h.x - .5), (frac(u.yz / C.yz) - .5) * C.yz); v.xz = turn(v.xz, (h.y - .5) * .5); v.yz = turn(v.yz, (h.z - .5) * .16); float d = box3(v, float3(.44, .42, .47)) - .02; float hole_ = box3(v - float3(-.46, .03, -.05), float3(.10, .30, .34)); d = max(d, -hole_); k = 0; float scr = length(v - float3(.62, .03, -.05)) - 1.045; scr = max(scr, box3(v - float3(-.3, .03, -.05), float3(.2, .31, .35))); if (scr < d) { d = scr; k = 1; } float kn = length(float2(max(abs(v.y - .15) - .0, 0), v.z - .385)) ; float ant = min(rod(v, float3(0, .42, 0), float3(-.1, .80, .30), .014), rod(v, float3(0, .42, 0), float3(-.1, .80, -.30), .014)); if (ant < d && h.w > .6) { d = ant; k = 2; } float fl_ = p.y + 2.05; if (fl_ < d) { d = fl_; k = 3; } return d * .80;
}
float4 pile(At q)
{
    ROOM(.8) float3 o = float3(.25 * sin(t * .4), .1 + .45 * sin(t * .23), t * 1.0), d = look_(q.p, .10 * sin(t * .3), .34 * sin(t * .27)); SEEK(pile_, 72, 17, 1) float3 fog = lerp(GROUND, SECOND, .45) * (.8 + .4 * low.x) + MAIN * .12, col = fog;
    [branch] if (on) { FACING(pile_) float side = p.x > 0 ? 1 : 0; float3 C = float3(1.15, 1.02, 1.15); float2 c = floor(p.yz / C.yz); float4 h = hash4(c + side * 17); float lv = level((uint)(h.w * 24)); float3 tint_ = k > 2.5 ? lerp(GROUND, SECOND, .4) : k > 1.5 ? PALE : lerp(lerp(SECOND, GROUND, .3), h.x < .5 ? MAIN : lerp(PALE, SECOND, .5), .5); col = old3(tint_, p * 1.3, n, z, normalize(float3(-p.x * .5, .8, -.3)));
      [branch] if (k > .5 && k < 1.5) { float2 v = (frac(p.yz / C.yz) - .5) * C.yz - float2(.03, -.05); float2 u = float2(v.y, v.x) / float2(.34, .30); float what = frac(h.z * 5 + floor(q.t * .10 + h.x) * .37); float3 a = GROUND; float r = length(u); if (what < .25) { a = lerp(INK, PALE, coarse(u * 4 + floor(time.y * 14) * 3.1, 0, 5)); } else if (what < .5) { float ey = max(length(u - float2(0, .55)), length(u + float2(0, .55))) - 1.02; a = lerp(MAIN, PALE, smoothstep(.03, -.03, ey)); a = lerp(a, SPARK, smoothstep(.34, .30, r) * step(ey, 0)); a = lerp(a, INK, smoothstep(.18, .14, r)); } else if (what < .75) { a = lerp(MAIN, PALE, smoothstep(.45, .55, frac(r * 2.4 + atan2(u.y, u.x) / TAU - q.t * .4))); } else { float wv = .45 * (level((uint)(saturate(u.x * .5 + .5) * 23)) - .3); a = lerp(GROUND, SECOND, .4) + SPARK * smoothstep(.12, .04, abs(u.y + wv)); } a *= (.55 + .75 * lv + .3 * hit.x) * (.88 + .12 * sin(u.y * 60)); col = a * smoothstep(1.35, .9, max(abs(u.x), abs(u.y))) + PALE * .05; }
      float e = abs(dot(n, d)); col = lerp(col, INK, smoothstep(.20, .10, e) * saturate(1.4 - z * .12) * step(k, 2.5)); col += lerp(MAIN, SPARK, h.x) * pulse3(p.z - o.z) * .30; col = mist(col, fog, z, .012); } LEAVE(z * .03 + k * .1)
}
// A town cut from paper and ink, all of it crooked.
float inktown_(float3 p, out float k)
{
    float x = abs(p.x), side = p.x > 0 ? 1 : 0, zc = p.z / 2.0, id = floor(zc), f = (frac(zc) - .5) * 2.0; float4 h = hash4(float2(id, side * 5 + 2)); float d = p.y; k = 0; float H = 1.6 + 2.2 * h.x + .5 * level((uint)(h.y * 24)); float3 v = float3(x - 2.35 + .22 * sin(p.y * 1.4 + h.z * 9 + time.x * .5) * saturate(p.y * .5), p.y, f + .12 * sin(p.y * 1.9 + h.w * 9)); float b = box3(v - float3(.3, H * .5, 0), float3(.95, H * .5, .80)); if (b < d) { d = b; k = 1; } float hat = max(dot(float2(max(abs(v.x - .3), abs(v.z)), v.y - H - 1.35), float2(.82, .57)), H - v.y); if (hat < d) { d = hat; k = 2; } float3 l = float3(x - 1.12, p.y, (frac(zc * .5 + side * .5) - .5) * 4); l.x += .10 * sin(p.y * 3 + time.x * .8); float post = max(length(l.xz) - .035, p.y - 1.55); if (post < d) { d = post; k = 3; } float lamp = length(l - float3(0, 1.68, 0)) - .13; if (lamp < d) { d = lamp; k = 4; } return d * .68;
}
float4 inktown(At q)
{
    ROOM(.8) float3 o = float3(.35 * sin(t * .35), 1.0 + .09 * abs(sin(t * 2.2)), t * 1.2), d = look_(q.p, .12 * sin(t * .4), .22 * sin(t * .29)); d.y += .12; SEEK(inktown_, 76, 21, 1) float2 s = d.xy / max(d.z, .2); float a = atan2(s.x, s.y - .55); float3 bg = lerp(MAIN, lerp(SPARK, MAIN, .35), step(.5, frac(a / TAU * 20 + q.t * .04))); float mo = length(s - float2(0, .55)) - .24 - .02 * low.x; bg = lerp(bg, INK, smoothstep(.024, .014, mo)); bg = lerp(bg, PALE, smoothstep(.004, -.006, mo)); { float2 e = s - float2(0, .55); e.x = abs(e.x); float ey = length((e - float2(.09, .03)) * float2(1, .7)) - .035 * (1 - .6 * hit.x); float mo2 = abs(length(e - float2(0, .02)) - .13) - .012; mo2 = max(mo2, e.y + .04); bg = lerp(bg, INK, smoothstep(.006, 0, min(ey, mo2))); } float3 col = bg;
    [branch] if (on) { FACING(inktown_) float side = p.x > 0 ? 1 : 0, id = floor(p.z / 2.0), f = (frac(p.z / 2.0) - .5) * 2.0; float4 h = hash4(float2(id, side * 5 + 2)); float lit = smoothstep(-.02, .04, dot(n, normalize(float3(-.5, .6, -.35)))); float3 tint_ = k < .5 ? PALE : k < 1.5 ? (h.w < .4 ? MAIN : h.w < .7 ? SPARK : PALE) : k < 2.5 ? lerp(SECOND, INK, .3) : k < 3.5 ? INK : lerp(PALE, SPARK, .2) * 1.2; float hatch = smoothstep(.30, .42, abs(frac((p.y * 1.3 + p.x + p.z) * 4) - .5)); col = lerp(tint_ * lerp(1, .25, hatch * saturate(1.7 - z * .16)), tint_, lit) * (.80 + .3 * low.x); if (k < .5) { float st = abs(p.x); col = lerp(col, INK, smoothstep(.03 + .004 * z, .02, abs(st - .92))); col = lerp(col, INK, smoothstep(.5, .47, frac(p.z * .7)) * smoothstep(.06, .05, st)); }
      [branch] if (k > .5 && k < 1.5) { float2 w = abs(n.x) > .5 ? float2(f / .62, p.y / .72) : float2(p.x / .62, p.y / .72); float2 g = (frac(w) - .5), c = floor(w); float4 r = hash4(c + id * 3 + side * 9); float wd = length(max(abs(g) - float2(.12, .18), 0)) - .10; float aa = .01 + .008 * z; col = lerp(col, INK, smoothstep(.05 + aa, .04, wd)); col = lerp(col, lerp(INK, lerp(SPARK, PALE, .5), step(.35, r.x)) * (.55 + .8 * level((uint)(r.y * 24))), smoothstep(aa, -aa, wd)); } float e = abs(dot(n, d)); col = lerp(col, INK, smoothstep(.22, .10, e) * step(.5, k) * step(k, 3.4)); if (k > 3.5) col += SPARK * hit.x * .5; col = lerp(lerp(MAIN, SECOND, .3), col, exp(-z * z * .0075)); } LEAVE(z * .02 + k * .12)
}
// Between skulls as high as houses, walled up to the left and the right.
float skull3(float3 v, out float dark) { v.x = abs(v.x); float d = chunk(v - float3(0, .16, .06)) - .52; d = min(d, box3(v - float3(0, -.28, -.16), float3(.25, .20, .24)) - .05); float so = chunk((v - float3(.20, .06, -.46)) * float3(1, 1, .8)) - .15; float no = max(abs(v.x) * 1.4 + (v.y + .13) * .8, -(v.y + .26)) - .075; no = max(no, v.z + .30); dark = min(so, no); d = max(d, -so); d = max(d, -no); float te = max(abs(frac(v.x * 8) - .5) / 8 - .008, abs(v.y + .40) - .09); te = max(te, v.z + .32); return max(d, -te); }
float ossuary_(float3 p, out float k)
{
    float side = p.x > 0 ? 1 : 0; float3 u = float3(1.95 - abs(p.x), p.y, p.z); float2 C = float2(1.18, 1.22), g = u.yz / C; g.y += .5 * fmod(abs(floor(g.x)), 2); float2 c = floor(g), f = (frac(g) - .5) * C; float4 h = hash4(c + side * 31); float jaw = 0; float3 v = float3(f.y, f.x, u.x - .30 * 1); v.z = -v.z + .12; v = float3(v.x, v.y, v.z); v.xz = turn(v.xz, (h.x - .5) * .7); v.xy = turn(v.xy, (h.y - .5) * .3); float dk; v.z = -(u.x - .12 - .12 * h.z); v /= .84; float far_ = length(v - float3(0, .02, 0)) - .78; float d = far_ > .3 ? far_ : skull3(v, dk); d *= .84; k = 1; float wall = u.x + .02; if (wall < d) { d = wall; k = 0; } float fl_ = p.y + 1.55; if (fl_ < d) { d = fl_; k = 2; } return d * .78;
}
float4 ossuary(At q)
{
    ROOM(.8) float3 o = float3(.3 * sin(t * .37), .05 + .05 * abs(sin(t * 2)), t * 1.05), d = look_(q.p, .06 * sin(t * .3), .42 * sin(t * .25)); SEEK(ossuary_, 70, 17, 1) float3 fog = lerp(MAIN, SECOND, .4) * (.65 + .35 * low.x), col = lerp(fog, lerp(SPARK, MAIN, .4), saturate(d.y * 1.4));
    [branch] if (on) { FACING(ossuary_) float side = p.x > 0 ? 1 : 0; float2 g = p.yz / float2(1.18, 1.22); g.y += .5 * fmod(abs(floor(g.x)), 2); float2 c = floor(g), f = (frac(g) - .5) * float2(1.18, 1.22); float4 h = hash4(c + side * 31); float lv = level((uint)(h.w * 24)); float3 tint_ = k < .5 ? INK * 2 : k < 1.5 ? lerp(PALE, MAIN, h.z < .25 ? .55 : .06) : lerp(GROUND, SECOND, .5); if (k > .5 && k < 1.5) col = lerp(tint_ * .5, tint_, steps3(saturate(dot(n, normalize(float3(p.x > 0 ? -.75 : .75, .7, -.4))) * .6 + .4))) * (.86 + .22 * coarse(on_side(p, n) * 1.5, z, 3)) * (.55 + .55 * saturate(1.95 - abs(p.x) + .35)); else col = old3(tint_, p * 1.5, n, z, normalize(float3(p.x > 0 ? -.7 : .7, .6, -.35))); if (k > .5 && k < 1.5) { float2 fc = f.yx; float yw = (h.x - .5) * .7; fc = turn(fc, (h.y - .5) * .3) / .84; float ey = length(float2(abs(fc.x) - .20, fc.y - .06)); float deep_ = smoothstep(.20, .15, ey); col = lerp(col, INK, deep_ * .9); col += lerp(SPARK, PALE, .3) * smoothstep(.10, .05, ey) * (.35 + 1.3 * lv + .5 * hit.x); } if (k > 1.5) { float2 x = d.xz; col = lerp(col, lerp(MAIN, SPARK, .5), .35 * pow(1 - abs(d.y), 3)); col += SPARK * pulse3(p.z - o.z) * .6; } col = mist(col, fog, z, .0115); } LEAVE(z * .03 + k * .15)
}
// A spider with legs like towers walks over one's head.
float2 knee(float2 a, float2 b, float l) { float2 d = b - a; float m = length(d); d /= max(m, .01); return a + d * m * .5 + float2(-d.y, d.x) * sqrt(max(l * l - m * m * .25, 0)); }
static float4 STEP_A, STEP_B;
float widow_(float3 p, out float k)
{
    float gr = p.y; [branch] if (p.y < .6) gr += .10 * noise(p.xz * .9); k = 0; float d = gr; float gait = time.x * 1.1; float3 b = p - float3(.35 * sin(gait * .5), 2.55 + .12 * sin(gait * 2) - .12 * hit.x, 5.4); [branch] if (dot(b - float3(0, .2, .6), b - float3(0, .2, .6)) > 6.3) d = min(d, length(b - float3(0, .2, .6)) - 2.05); else { float ab = chunk((b - float3(0, .35, 1.25)) * float3(1, 1, .82)) - .92; float th = chunk((b - float3(0, 0, -.05)) * float3(1, 1.2, 1)) - .52; float3 u = b - float3(0, -.05, -.62); u.x = abs(u.x); th = min(th, chunk(u) - .30); float bd = min(ab, th); if (bd < d) { d = bd; k = 1; } float hour = max(abs(b.x) - .05 - .30 * abs(b.y - .35), abs(b.y - .35) - .34); if (k > .5 && hour < 0 && b.z < 1.0 && b.z > .2) k = 2; float ey = min(length(u - float3(.11, .06, -.27)) - .06, length(u - float3(.22, .13, -.20)) - .045); if (ey < d) { d = ey; k = 3; } float fang = rod(u, float3(.10, -.15, -.24), float3(.05, -.46, -.30), .05); if (fang < d) { d = fang; k = 4; } }
    float sx = b.x > 0 ? 1 : -1; if (length(float2(length(b.xz), min(b.y - 1.6, 0) * .0)) > 4.2) return min(d, length(b.xz) - 3.7) * .85;
    [unroll] for (int j = 0; j < 4; j++) { float zt = -2.4 + 1.55 * j + .55 * STEP_A[j] * sx, lift = .45 * max(STEP_B[j] * sx, 0); float3 hip = float3(sx * .38, 0, -.25 + .20 * j), foot = float3(sx * (2.5 + .2 * j), -2.55 + lift, zt); float2 hh = float2(length(foot.xz - hip.xz), foot.y - hip.y); float2 kn2 = float2(hh.x * .42, 1.25 + .25 * lift); float3 kn = hip + float3((foot.xz - hip.xz) * .42, kn2.y).xzy; float leg = min(rod(b, hip, kn, .085), rod(b, kn, foot, .060)); if (leg < d) { d = leg; k = 1; } } return d * .85;
}
float4 widow(At q)
{
    ROOM(.8) float3 o = float3(1.5 * sin(t * .21), .85 + .15 * sin(t * .3), .2), at_ = float3(.2 * sin(t * .4), 2.0, 5.6), f = normalize(at_ - o), s = normalize(cross(float3(0, 1, 0), f)), d = normalize(f * 1.18 + s * q.p.x - cross(f, s) * q.p.y); sincos(time.x * 1.1 + float4(0, 1.7, 3.4, 5.1), STEP_A, STEP_B); SEEK(widow_, 60, 16, 1) float3 fog = lerp(MAIN, SECOND, .30) * (.72 + .35 * low.x); float2 w = d.xy / max(d.z, .2) - float2(0, .42); float r = length(w), a = atan2(w.x, w.y) / TAU * 14; float sp = abs(frac(a) - .5); float3 bg = lerp(lerp(SPARK, MAIN, .45), fog, saturate(r * 1.1)); float web_ = min(sp * r * .45, abs(frac(r * 5 - .16 * cos((frac(a) - .5) * 6.28) - q.t * .05) - .5) * .20); bg = lerp(bg, PALE, smoothstep(.014, .006, web_) * .55 * smoothstep(-.1, .15, d.y)); bg += SPARK * fronts(r, 6) * .35; float3 col = bg;
    [branch] if (on) { FACING(widow_) float3 tint_ = k < .5 ? lerp(GROUND, SECOND, .55) : k < 1.5 ? lerp(INK, SECOND, .28) : k < 2.5 ? lerp(MAIN, SPARK, .4) : k < 3.5 ? PALE : lerp(PALE, MAIN, .3); float3 u = p; u.z += k < .5 ? t * 1.2 : 0; col = old3(tint_, u, n, z, normalize(float3(-.4, .75, -.5))); if (k > .5 && k < 1.5) col += lerp(MAIN, SPARK, .4) * (pow(1 - saturate(-dot(n, d)), 2.5) * (.55 + .6 * low.x) + .10); if (k > 1.5 && k < 3.5) col = tint_ * (.85 + .9 * hit.x + .3 * low.x); if (k < .5) { float sh = exp(-dot(p.xz - float2(0, 5.8), p.xz - float2(0, 5.8)) * .22); col *= 1 - .6 * sh; col += lerp(SPARK, PALE, .3) * pulse3(length(p.xz - float2(0, 5.4)) * 1.8) * .7; } col = mist(col, fog, z, .0085); } LEAVE(z * .02 + k * .12)
}
// A roundabout of bones, with nobody on it.
float carousel_(float3 p, out float k)
{
    p.y += 1.05; float d = p.y; k = 0; float a = time.x * .55; float3 v = p; v.xz = turn(v.xz, a); float r = length(v.xz), th = atan2(v.z, v.x) / TAU * 8, i = floor(th), f = (frac(th) - .5) * TAU / 8; float plate = max(r - 2.45, abs(p.y - .14) - .12); if (plate < d) { d = plate; k = 1; } float hat = max(dot(float2(r, p.y - 3.65), float2(.42, .907)) , 2.55 - p.y); hat = max(hat, r - 2.65); if (hat < d) { d = hat; k = 2; } float pole = max(r - .30, p.y - 3); if (pole < d) { d = pole; k = 1; }
    float up = 1.10 + .24 * sin(time.x * 1.7 + i * 2.4) + .10 * hit.x; float3 u = float3(r * sin(f), p.y - up, r * cos(f) - 1.85); float rod_ = max(length(u.xz) - .035, abs(p.y - 1.5) - 1.3); if (rod_ < d) { d = rod_; k = 3; } float far_ = length(u - float3(.1, -.08, 0)) - .82; if (far_ > .25) { if (far_ < d) { d = far_; k = 4; } return d * .76; } float spine = rod(u, float3(-.34, 0, 0), float3(.32, .03, 0), .10); float neck = rod(u, float3(.32, .05, 0), float3(.52, .40, 0), .075), head = rod(u, float3(.52, .42, 0), float3(.78, .28, 0), .085); float3 w = float3(u.x, u.y, abs(u.z)); float leg = min(rod(w, float3(.27, -.03, .07), float3(.40, -.32, .08), .042), rod(w, float3(.40, -.32, .08), float3(.28, -.56, .08), .034)); leg = min(leg, min(rod(w, float3(-.30, -.03, .07), float3(-.42, -.30, .08), .042), rod(w, float3(-.42, -.30, .08), float3(-.50, -.56, .08), .034))); float ri = max(abs(length(float2(u.y + .14, u.z)) - .17) - .022, max(abs(frac(u.x * 7) - .5) / 7 - .020, abs(u.x) - .25)); float ho = min(min(spine, min(neck, head)), min(leg, ri)); if (ho < d) { d = ho; k = 4; } return d * .72;
}
float4 carousel(At q)
{
    ROOM(.8) float b = t * .16; float3 o = float3(4.6 * sin(b), .55 + .35 * sin(t * .23), -4.6 * cos(b)), f = normalize(float3(0, .55, 0) - o), s = normalize(cross(float3(.06 * sin(t * .5), 1, 0), f)), d = normalize(f * 1.45 + s * q.p.x - cross(f, s) * q.p.y); SEEK(carousel_, 74, 17, 1) float3 fog = lerp(SECOND, GROUND, .35) * (.8 + .4 * low.x); float3 bg = lerp(lerp(MAIN, SECOND, .4), fog, saturate(abs(d.y) * 2.2)); { float2 g = float2(atan2(d.x, d.z) * 9, d.y * 9); float4 h = hash4(floor(g)); bg += lerp(SPARK, PALE, h.y) * smoothstep(.16, .12, chunk(float3(frac(g) - .5, 0))) * step(.72, h.x) * (.15 + .9 * level((uint)(h.z * 24))); } float3 col = bg;
    [branch] if (on) { FACING(carousel_) float2 u = turn(p.xz, time.x * .55); float r = length(u), th = atan2(u.y, u.x) / TAU; float stripe = step(.5, frac(th * 8)); float lv = level((uint)(frac(th + .5) * 23)); float3 tint_ = k < .5 ? lerp(GROUND, SECOND, .45) : k < 1.5 ? lerp(MAIN, SECOND, .35) : k < 2.5 ? lerp(MAIN, PALE, stripe) : k < 3.5 ? SPARK : lerp(PALE, MAIN, .08); col = old3(tint_, p * 1.4, n, z, normalize(float3(-.4, .7, -.5))); float bulb = length(float2((frac(th * 32) - .5) * TAU * 2.6 / 32, p.y - 1.50)); if (k > 1.5 && k < 2.5) { float on_ = step(.5, frac(floor(th * 32) * .5 + floor(time.y * 3) * .5)); col = lerp(col, lerp(SPARK, PALE, .6) * (.6 + .7 * on_ + .4 * hit.x), smoothstep(.10, .07, bulb)); col += SPARK * lv * .22; } if (k < .5) { col += lerp(MAIN, SPARK, .5) * exp(-r * .35) * (.25 + .6 * low.x + .5 * hit.x); } if (k > 3.5) col += SPARK * .25 * hit.x; col = lerp(col, INK, smoothstep(.25, .12, abs(dot(n, d))) * step(.6, k)); col = mist(col, fog, z, .0068); } LEAVE(k * .15 + z * .02)
}
// ---- That album alone: after a car, a stand of bottles, a turning stage, tyres, pipes ----
float car3(float3 v, out float k)
{
    float w = abs(v.x); float body_ = box3(float3(w + .10 * saturate(v.y - .30), v.y - .36, v.z), float3(.72, .17, 1.70)) - .06; body_ = max(body_, dot(float2(v.y - .60, abs(v.z) - 1.45), float2(.80, .60)) - .02); float cab = box3(float3(w + .42 * saturate(v.y - .55), v.y - .72, v.z - .12), float3(.60, .20, .82)); cab = max(cab, dot(float2(v.y - .86, abs(v.z - .12) - .42), float2(.86, .51))); float d = body_; k = 0; if (cab < d) { d = cab; k = 1; } float wing = min(box3(float3(w, v.y - .93, v.z + 1.62), float3(.76, .022, .16)), box3(float3(w - .50, v.y - .78, v.z + 1.60), float3(.03, .15, .07))); if (wing < d) { d = wing; k = 2; } float3 u = float3(w - .76, v.y - .27, abs(v.z - .02) - 1.08); float wh = max(length(u.yz) - .29, abs(u.x) - .13) - .015; float arch = max(length(u.yz) - .35, abs(u.x + .02) - .20); d = max(d, -arch); if (wh < d) { d = wh; k = 3; } return d;
}
float3 lacquer(float k, float3 v, float3 n, float3 d, float spin)
{
    float3 col = k < .5 ? lerp(MAIN, SECOND, .15) : k < 1.5 ? lerp(INK, SECOND, .22) : k < 2.5 ? lerp(SECOND, GROUND, .3) : INK * 2; float3 r = sky(reflect(d, n)); col = lerp(body3(col, n, d, normalize(float3(-.35, .85, -.3))), r, k < 1.5 ? .36 : .06); if (k > 2.5) { float2 u = float2(v.y - .27, abs(v.z - .02) - 1.08); float a = atan2(u.y, u.x) + spin, l = length(u); float sp = smoothstep(.10, .16, abs(frac(a / TAU * 6) - .5)); col = lerp(col, lerp(PALE, MAIN, .25) * (1 - .75 * sp), smoothstep(.20, .19, l)); col = lerp(col, SPARK, smoothstep(.05, .04, l)); } if (k < .5) { float w = abs(v.x); if (v.z < -1.60) { float tl = max(abs(v.y - .45) - .045, abs(w - .46) - .24); col = lerp(col, SPARK * (1.2 + 1.2 * hit.x), smoothstep(.012, 0, tl)); } if (v.z > 1.5) { float hl = max(abs(v.y - .42) - .05, abs(w - .50) - .16); col = lerp(col, PALE * 1.5, smoothstep(.012, 0, hl)); } } return col;
}
float2 lane(float z) { return float2(2.2 * sin(z * .055) + 1.0 * sin(z * .023 + 2), .9 * sin(z * .041)); }
float chase_(float3 p, out float k)
{
    float2 c = lane(p.z); float2 v = p.xy - c; float d = v.y; k = 10; float x = abs(v.x); float wall = max(abs(x - 3.6) - .10, v.y - .55); if (wall < d) { d = wall; k = 11; } float f = (frac(p.z / 6) - .5) * 6; float post = max(max(abs(x - 3.75), abs(f)) - .07, v.y - 3.1); post = min(post, box3(float3(x - 2.9, v.y - 3.1, f), float3(.9, .05, .07))); if (post < d) { d = post; k = 12; } float lamp = box3(float3(x - 2.2, v.y - 3.05, f), float3(.28, .03, .09)); if (lamp < d) { d = lamp; k = 13; }
    float Z = time.x * 5.0 + 4.3; float2 cc = lane(Z); float yaw = (lane(Z + 1).x - lane(Z - 1).x) * .5 + .14 * sin(time.x * .9); float3 u = p - float3(cc.x + .75 * sin(time.x * .55), cc.y + .015 * sin(time.y * 33), Z); u.xz = turn(u.xz, yaw); float kk; [branch] if (dot(u, u) < 9) { float e = car3(u, kk); if (e < d) { d = e; k = kk; } } else d = min(d, length(u) - 2.4); return d * .85;
}
float4 chase(At q)
{
    ROOM(1) float Z = t * 5.0; float2 c = lane(Z); float3 o = float3(c.x + .45 * sin(t * .55 - .4), c.y + 1.25 + .20 * sin(t * .31), Z), at_ = float3(lane(Z + 5).x + .4 * sin(t * .55), lane(Z + 5).y + .62, Z + 5), f = normalize(at_ - o), s = normalize(cross(float3(.16 * sin(t * .55), 1, 0), f)), d = normalize(f * 1.25 + s * q.p.x - cross(f, s) * q.p.y); SEEK(chase_, 78, 48, 1) float3 bg = lerp(lerp(MAIN, SPARK, .4), lerp(SECOND, GROUND, .6), pow(saturate(d.y * 1.8 + .06), .5)); { float X = atan2(d.x, d.z) * 12, i = floor(X); float4 r = hash4(float2(i, 26)); float H = .03 + .20 * r.x * r.x + .11 * level((uint)(r.y * 24)); float2 w = float2(frac(X) * 5, d.y * 80); float4 h = hash4(floor(w) + i * 5); bg = lerp(bg, lerp(GROUND, SECOND, .4) + lerp(SPARK, PALE, h.y) * step(.70, h.x) * step(.25, frac(w.x)) * step(.35, frac(w.y)) * .6, step(d.y, H)); } float3 col = bg;
    [branch] if (on) { FACING(chase_) float2 v = p.xy - lane(p.z); float Zc = t * 5.0 + 4.3; float2 cc = lane(Zc); float3 u = p - float3(cc.x + .75 * sin(t * .55), cc.y, Zc); float f2 = (frac(p.z / 6) - .5) * 6; [branch] if (k < 9.5) { float yaw = (lane(Zc + 1).x - lane(Zc - 1).x) * .5 + .14 * sin(t * .9); u.xz = turn(u.xz, yaw); col = lacquer(k, u, n, d, t * 17); float run = exp(-sq((frac(p.z / 6 + .0) - .5) * 7)); col += PALE * run * saturate(n.y) * .35; } else { float lv = level((uint)(frac(floor(p.z / 6) * .17) * 24)); float pool = exp(-(sq(abs(v.x) - 2.2) * .5 + f2 * f2 * .35)) * (.5 + .6 * lv); if (k < 10.5) { float gl = noise(p.xz * float2(3, .6)); col = lerp(GROUND, SECOND, .32) * (.7 + .3 * gl) + lerp(SPARK, PALE, .5) * pool * .55; float aa = .015 + .006 * z; float ln2 = smoothstep(.05 + aa, .04, abs(abs(v.x) - 3.2)) + smoothstep(.05 + aa, .04, abs(abs(v.x) - 1.05)) * step(.5, frac(p.z * .16)); col = lerp(col, PALE * (.6 + pool), saturate(ln2) * .85); float2 b = abs(u.xz); col *= 1 - .75 * exp(-4 * max(max(b.x - .7, (b.y - 1.6)), 0)) ; col += lerp(MAIN, SPARK, .5) * exp(-3.0 * max(max(b.x - .6, b.y - 1.5), 0)) * (.45 + 1.0 * hit.x + .4 * low.x); col += SPARK * step(u.z, -1.6) * exp(-sq((abs(u.x) - .45) * 5)) * exp((u.z + 1.6) * .8) * .8; } else if (k < 11.5) col = lerp(lerp(SECOND, MAIN, .3), PALE, step(.5, frac(p.z * .25)) * .5) * .7 + SPARK * smoothstep(.06, .02, abs(v.y - .42)) * (.4 + 1.1 * lv); else col = k < 12.5 ? lerp(SECOND, GROUND, .3) : lerp(PALE, SPARK, .35) * (.9 + .7 * lv); col += SPARK * pulse3(p.z - o.z) * .25; } col = lerp(bg, col, exp(-z * z * .0014)); }
    float sp = streaks(q.p, 0, q.t * 1.2, 46); col += lerp(PALE, SPARK, .4) * sp * .24 * smoothstep(.55, 1.5, length(q.p)) * (.5 + hit.x); LEAVE(z * .012 + k * .03)
}
float rack_(float3 p, out float k)
{
    float x = abs(p.x), side = p.x > 0 ? 1 : 0; float2 C = float2(1.5, .78); float2 g = p.yz / C, c = floor(g), f = (frac(g) - .5) * C; float4 h = hash4(c + side * 13); float3 v = float3(x - 1.85, f.x + .10, f.y); float r = length(v.xz); float R = .27 * sqrt(saturate(1 - sq(saturate((v.y - .30) / .20)) * .75)); float d = max(r - R, max(v.y - .47, -v.y - .52)); k = 0; float nk = max(r - .085, abs(v.y - .52) - .08); if (nk < d) { d = nk; k = 1; } float vl = min(max(length(v.xy - float2(0, .60)) - .10, abs(v.z) - .03), box3(v - float3(-.10, .58, 0), float3(.10, .03, .03))); if (vl < d) { d = vl; k = 2; } float bd = max(abs(r - .285) - .012, abs(v.y + .25) - .03); if (bd < d) { d = bd; k = 1; } float sh = box3(float3(x - 1.95, f.x + .68, 0), float3(.55, .045, 9)); if (sh < d) { d = sh; k = 3; } float bk = 2.45 - x; if (bk < d) { d = bk; k = 4; } return d * .84;
}
float4 rack(At q)
{
    ROOM(.8) float3 o = float3(.3 * sin(t * .37), .35 * sin(t * .27), t * 1.0), d = look_(q.p, .10 * sin(t * .3), .40 * sin(t * .23)); SEEK(rack_, 66, 18, 1) float3 fog = lerp(lerp(MAIN, SPARK, .35), SECOND, .35) * (.75 + .4 * low.x), col = fog;
    [branch] if (on) { FACING(rack_) float side = p.x > 0 ? 1 : 0; float2 g = p.yz / float2(1.5, .78), c = floor(g), f = (frac(g) - .5) * float2(1.5, .78); float4 h = hash4(c + side * 13); float lv = level((uint)(h.x * 24)); float3 tint_ = k < .5 ? (h.y < .5 ? MAIN : h.y < .75 ? SPARK : lerp(PALE, MAIN, .2)) : k < 1.5 ? lerp(PALE, SECOND, .3) : k < 2.5 ? SPARK : k < 3.5 ? lerp(GROUND, SECOND, .7) : lerp(GROUND, SECOND, .45); col = lerp(body3(tint_, n, d, normalize(float3(-p.x * .4, .75, -.45))), sky(reflect(d, n)), k < 2.5 ? .36 : .10); if (k < .5) { float y = f.x + .10; float lab = smoothstep(.015, 0, abs(y - .02) - .15); float3 lc = lerp(INK, PALE, .08); float a2 = f.y; float bolt_ = max(abs(a2 + (y - .02) * .35 - .02 * sign(y - .02)) - .035, abs(y - .02) - .11); lc = lerp(lc, lerp(SPARK, PALE, .3) * (.6 + .9 * lv), smoothstep(.012, 0, bolt_)); col = lerp(col, lc, lab * .92); float fill = -.52 + .85 * lv; col += tint_ * smoothstep(.02, 0, abs(abs(f.y) - .16) - .012) * step(y, fill) * .9 * (1 - lab); } if (k > 3.5) col += lerp(MAIN, SPARK, .4) * lv * .30 * exp(-abs(f.x) * 2); if (k > 2.5 && k < 3.5) col += lerp(SPARK, PALE, .3) * step(abs(p.x), 1.44) * (.5 + .8 * pulse3(p.z - o.z)); col += SPARK * pulse3(p.z - o.z) * .25; col = mist(col, fog, z, .0105); }
    float vap = fbm(float2(q.p.x * 1.1 + q.t * .1, q.p.y * 2 + q.t * .15)); col = lerp(col, lerp(PALE, MAIN, .3), smoothstep(.45, .85, vap) * smoothstep(.1, 1.1, q.p.y) * (.35 + .3 * hit.x)); LEAVE(z * .02 + k * .1)
}
float stage_(float3 p, out float k)
{
    float d = p.y; k = 10; float r = length(p.xz); float disc = max(r - 2.35, abs(p.y - .06) - .06); if (disc < d) { d = disc; k = 11; } float3 u = p - float3(0, .12, 0); u.xz = turn(u.xz, time.x * .35); [branch] if (dot(u, u) < 6.5) { float kk, e = car3(u, kk); if (e < d) { d = e; k = kk; } } else d = min(d, max(length(u) - 2.2, .05)); [unroll] for (int j = 0; j < 3; j++) { float3 w = p - float3(0, 2.0 + .42 * j, 0); float R = 2.5 - .45 * j; w.xz = turn(w.xz, time.x * (.2 + .13 * j) * (j == 1 ? -1 : 1)); w.yz = turn(w.yz, .16 * sin(time.x * .4 + j)); float a = abs(frac(atan2(w.z, w.x) / TAU * 6) - .5) / 6 * TAU; float2 h = length(w.xz) * float2(cos(a), sin(a)); float ho = length(float2(h.x - R * .866, w.y)) - .035 - .025 * band((uint)j); if (ho < d) { d = ho; k = 12 + j; } } return d * .85;
}
float4 stage(At q)
{
    ROOM(.8) float b = t * -.13; float3 o = float3(5.0 * sin(b), 1.15 + .45 * sin(t * .23), -5.0 * cos(b)), f = normalize(float3(0, .85, 0) - o), s = normalize(cross(float3(0, 1, 0), f)), d = normalize(f * 1.65 + s * q.p.x - cross(f, s) * q.p.y); SEEK(stage_, 78, 18, 1) float r0 = length(q.p); float3 bg = lerp(lerp(MAIN, SECOND, .5), GROUND, saturate(abs(d.y) * 1.8)) * (.7 + .4 * low.x); float X = atan2(d.x, d.z) / TAU * 30; float lv0 = level((uint)(abs(frac(X / 30 + .5) - .5) * 47)); bg += lerp(MAIN, SPARK, .5) * smoothstep(.30, .24, abs(frac(X) - .5)) * smoothstep(.02, .0, d.y - .05 - .34 * lv0) * step(-.03, d.y) * (.30 + .7 * lv0); float3 col = bg;
    [branch] if (on) { FACING(stage_) float r = length(p.xz); if (k < 9.5) { float3 u = p - float3(0, .12, 0); u.xz = turn(u.xz, t * .35); col = lacquer(k, u, n, d, 0); float3 up_ = reflect(d, n); float hx = exp(-abs(frac(length(p.xz + up_.xz / max(up_.y, .1) * 1.6) * .8 + q.t * .1) - .5) * 9); if (k < 1.5) col += lerp(PALE, SPARK, .3) * hx * saturate(up_.y) * (.5 + .7 * hit.x); } else if (k > 11.5) col = (k < 12.5 ? SPARK : k < 13.5 ? PALE : lerp(MAIN, PALE, .3)) * (.75 + .9 * band((uint)(k - 12)) + .4 * hit.x); else { float3 rd = reflect(d, float3(0, 1, 0)); float gl = pow(1 - abs(d.y), 3); col = lerp(lerp(GROUND, SECOND, .4) * .8, lerp(MAIN, PALE, .2), .15 + .3 * gl); float ring_ = smoothstep(.06, .03, abs(r - 2.25)) + smoothstep(.03, .015, abs(r - 3.2)) * .6; col += lerp(SPARK, PALE, .3) * ring_ * (.7 + .8 * hit.x); col += lerp(SPARK, MAIN, .3) * exp(-sq((frac(r * .22 - time.y * .22) - .5) * 9)) * exp(-r * .16) * (.25 + .8 * hit.x); float3 u = p; u.xz = turn(u.xz, t * .35); float2 bb = abs(u.xz); col *= 1 - .75 * exp(-3.5 * max(max(bb.x - .72, bb.y - 1.65), 0)); } col = lerp(bg, col, exp(-z * z * .0052)); } LEAVE(k * .05 + r0 * .1)
}
float tyres_(float3 p, out float k)
{
    p.xy -= float2(.30 * sin(p.z * .45), .24 * cos(p.z * .37)); float r = length(p.xy), a = atan2(p.y, p.x) / TAU, f = (frac(p.z / .92) - .5) * .92, id = floor(p.z / .92); a += (fmod(abs(id), 2) < 1 ? 1 : -1) * time.x * .10 + id * .07; float2 v = float2(r - 1.62, f); float d = length(max(abs(v) - float2(.20, .20), 0)) - .20; float tr = smoothstep(.32, .40, abs(frac(a * 40 + .5 * step(0, f)) - .5)); d += .025 * tr * smoothstep(.16, .30, abs(f)); k = 0; float rim_ = max(abs(r - 1.30) - .035, abs(f) - .16); if (rim_ < d) { d = rim_; k = 1; } float sp = max(max(abs(frac(a * 10) - .5) / 10 * TAU * r - .045, abs(f) - .035), max(r - 1.32, 1.02 - r)); if (sp < d) { d = sp; k = 1; } float inn = max(abs(r - 1.02) - .025, abs(f) - .05); if (inn < d) { d = inn; k = 2; } return d * .80;
}
float4 tyres(At q)
{
    ROOM(1.4) float3 o = float3(.30 * sin(t * .72), .24 * cos(t * .592), t * 1.6), d = look_(q.p * 1.15, .30 * sin(t * .17), .18 * cos(t * .72)); SEEK(tyres_, 70, 19, 1) float3 bg = lerp(SPARK, PALE, .5) * (.95 + .5 * hit.x), col = bg; [branch] if (on) { FACING(tyres_) float id = floor(p.z / .92), lv = level((uint)(frac(id * .117) * 24)); float3 tint_ = k < .5 ? lerp(INK, SECOND, .30) : k < 1.5 ? lerp(PALE, MAIN, .35) : SPARK; col = lerp(body3(tint_, n, d, normalize(float3(-.3, .6, -.7))), sky(reflect(d, n)), k < .5 ? .06 : .38); float f = (frac(p.z / .92) - .5) * .92; float2 c = p.xy - float2(.30 * sin(p.z * .45), .24 * cos(p.z * .37)); float r = length(c); if (k < .5) { float st = smoothstep(.025, .010, abs(r - 1.40)); col += (fmod(abs(id), 3) < 1 ? SPARK : MAIN) * st * (.45 + 1.2 * lv); col += lerp(MAIN, SPARK, .5) * exp(-abs(abs(f) - .46) * 9) * (.20 + .8 * lv); } if (k > 1.5) col = SPARK * (.7 + 1.0 * lv + .5 * hit.x); col += lerp(SPARK, PALE, .3) * pulse3((p.z - o.z) * 1.3) * .45; col = lerp(bg, col, exp(-z * z * .0098)); } float sp = streaks(q.p, 0, q.t * .8, 44); col += PALE * sp * .18 * smoothstep(.5, 1.4, length(q.p)); LEAVE(p.z * .04 + k * .1)
}
float still_(float3 p, out float k)
{
    float3 C = float3(2.4, 2.2, 2.4), c = floor(p / C), v = (frac(p / C) - .5) * C; float4 h = hash4(c.xz + c.y * 5.3); float d = .9; k = 0; float cen = max(abs(c.x + .5), abs(c.y + .5)); float3 u = p; if (h.w > .30 && cen > .6) { float3 w = v - (h.xyz - .5) * float3(.4, .3, .4); float b = length(w - float3(0, -.12, 0)) - .40, nk = max(length(w.xz) - .105, abs(w.y - .42) - .26); float gl = min(b, nk); gl = min(gl, max(length(w.xz) - .16, abs(w.y - .68) - .03)); d = gl; k = 1 + h.x * .8; } float2 a = v.xy - float2(0, .93); float pip = length(a) - .085; float jn = max(length(a) - .125, abs((frac(p.z / 1.2) - .5) * 1.2) - .07); pip = min(pip, jn); float2 a2 = v.yz + float2(.64, 0); float p2 = length(a2) - .06; pip = min(pip, p2); if (pip < d) { d = pip; k = 3; } return d * .85;
}
float4 distil(At q)
{
    ROOM(.75) float3 o = float3(.2 * sin(t * .4), .15 * sin(t * .33), t * 1.0), d = look_(q.p, .16 * sin(t * .21), .22 * sin(t * .27)); SEEK(still_, 66, 18, 1) float3 fog = lerp(lerp(MAIN, SECOND, .45), PALE, .10) * (.75 + .4 * low.x); float3 bg = lerp(fog, lerp(SPARK, PALE, .3), exp(-length(q.p) * 2.2) * .55), col = bg; [branch] if (on) { FACING(still_) float3 C = float3(2.4, 2.2, 2.4), c = floor(p / C), v = (frac(p / C) - .5) * C; float4 h = hash4(c.xz + c.y * 5.3); float lv = level((uint)(h.y * 24)); [branch] if (k < 2.5) { float3 w = v - (h.xyz - .5) * float3(.4, .3, .4); float y = w.y + .12, top_ = -.18 + .42 * lv + .02 * sin(w.x * 14 + time.x * 4); float3 lq = h.x < .4 ? SPARK : h.x < .75 ? MAIN : lerp(PALE, MAIN, .35); float f = pow(1 - saturate(-dot(n, d)), 2.4); float in_ = smoothstep(.015, -.015, y - top_) * step(length(w - float3(0, -.12, 0)), .45); float bub = 0; { float2 g = float2(atan2(w.z, w.x) * 3, y * 9 - time.x * 1.5); float4 r = hash4(floor(g) + h.x * 9); bub = smoothstep(.05, 0, abs(length(frac(g) - .5) - .22)) * step(.55, r.x); } col = lerp(fog * .75 + PALE * .10, lq * (.55 + .8 * lv + .35 * hit.x) + PALE * bub * .35, in_); col += lerp(PALE, SPARK, .2) * exp(-abs(y - top_) * 45) * .4 * step(length(w - float3(0, -.12, 0)), .45); col += PALE * f * .75 + PALE * smoothstep(.90, .97, dot(reflect(d, n), normalize(float3(-.45, .7, -.55)))) * .8; } else { col = lerp(body3(lerp(PALE, SECOND, .5), n, d, normalize(float3(-.4, .7, -.5))), sky(reflect(d, n)), .42); float run = exp(-sq((frac((p.x + p.y + p.z) * .16 - time.y * .45) - .5) * 9)); col += lerp(SPARK, MAIN, .3) * run * (.5 + .9 * hit.x); } col = mist(col, fog, z, .0095); }
    float vap = fbm(float2(q.p.x * 1.3 + q.t * .08, q.p.y * 1.6 + q.t * .22)); col = lerp(col, lerp(PALE, SPARK, .2), smoothstep(.5, .85, vap) * .28); LEAVE(z * .02 + k * .1)
}
// ---- A dozen more ----
// From the floor of a pond: fish of gold above one, and the sky beyond the leaves.
float fish_(float3 v, float s, float ph) { v.x += .13 * sin(v.z * 3.2 - ph) * saturate(.5 - v.z * .7); float r = length(v * float3(1.25, 1.0, .40)) - .21 * s; float tail = max(max(abs(v.x) - .014, abs(v.y) - .20 * saturate((-.48 - v.z) * 3.2)), max(v.z + .46, -v.z - .86)); float fin = max(max(abs(v.y + .02) - .012, abs(v.x) - .36 * saturate((.24 - v.z) * 2.6)), max(v.z - .22, -v.z - .02)); return min(r, min(tail, fin) - .012); }
float koi_(float3 p, out float k)
{
    float3 C = float3(2.6, 1.5, 3.4), u = p; float2 c0 = floor(p.xy / C.xy); float dir = hash(c0 + 3) < .5 ? 1 : -1; u.z = u.z * dir - time.x * (.55 + .5 * hash(c0 + 9)); float3 c = floor(u / C), v = (frac(u / C) - .5) * C; float4 h = hash4(c.xz + c.y * 11.3); k = h.x; if (h.w < .30 || c.y < 0 || c.y > 1.5) return .8; v -= (h.xyz - .5) * float3(1.0, .5, .9); v.xz = turn(v.xz, .30 * sin(time.x * .7 + h.y * 9)); return min(fish_(v / .95, .8 + .3 * h.y, time.x * 5 + h.z * 9) * .60, .8);
}
float4 koi(At q)
{
    ROOM(.55) float3 o = float3(.6 * sin(t * .3), -.9, t * .7), d = look_(q.p, .12 * sin(t * .23), .20 * sin(t * .19)); d.yz = turn(d.yz, -.55); SEEK(koi_, 60, 12, 1) float w = 3.2 / max(d.y, .08); float2 a = (o + d * w).xz; float cl = pow(1 - abs(sin(a.x * 2.1 + 2 * noise(a * 1.1 + q.t * .3)) * sin(a.y * 1.9 + 2 * noise(a.yx * .9 - q.t * .25))), 4); float up = saturate(d.y * 1.25); float3 bg = lerp(lerp(GROUND, SECOND, .6), lerp(MAIN, PALE, .42), up * up); bg += PALE * cl * up * (.35 + .55 * low.x);
    { float2 g = a / 2.3, c = floor(g); float4 h = hash4(c + 31); float2 v = (frac(g) - .5 - (h.xy - .5) * .3) * 2.3; float l = length(v), an = atan2(v.y, v.x) + h.z * 6; float leaf = l - (.55 + .35 * h.w) * (1 - .9 * smoothstep(.30, .0, abs(an - floor(an / TAU + .5) * TAU))); float in2 = smoothstep(.03 + .01 * w, -.02, leaf) * step(.40, h.z) * up; bg = lerp(bg, lerp(SECOND, GROUND, .35) * (1.1 + .25 * sin(an * 14)), in2 * .92); bg += lerp(SPARK, PALE, .3) * exp(-abs(leaf) * 9) * step(.40, h.z) * up * (.10 + .5 * hit.x); }
    float3 col = bg; { float ra = noise(float2(atan2(d.x, d.y + .3) * 9 + q.t * .1, 3)) * noise(float2(atan2(d.x, d.y + .3) * 21, q.t * .2)); col += PALE * ra * up * (.35 + .6 * low.x); }
    [branch] if (on) { FACING(koi_) float pat = noise(p.xy * 3.1 + p.z * 2.2 + k * 40); float3 tint_ = k < .35 ? lerp(PALE, SPARK, step(.52, pat)) : k < .75 ? lerp(SPARK, MAIN, step(.60, pat)) : lerp(PALE, MAIN, step(.55, pat)); float lv = level((uint)(k * 24)); col = body3(tint_, n, d, normalize(float3(.1, 1, .1))) * (.80 + .4 * lv) + SPARK * (.12 + .5 * lv * hit.x); col = lerp(bg, col, exp(-z * z * .022)); }
    [unroll] for (int j = 0; j < 3; j++) { float S = 4 + 2 * j; float2 g = q.p * S + float2(.2 * sin(q.p.y * 4 + q.t), q.t * (.4 + .12 * j)) + j * 3.1; float4 h = hash4(floor(g)); float r = .05 + .10 * h.w; col += PALE * smoothstep(.035, 0, abs(length(frac(g) - .5 - (h.xy - .5) * .5) - r)) * step(.70, h.z) * .45; } LEAVE(z * .03 + d.y * .2)
}
// Through the works of a clock that is larger than a house.
float gear3(float3 v, float R, float a, float n, float w) { v.xy = turn(v.xy, a); float r = length(v.xy), th = atan2(v.y, v.x) / TAU * n; float t_ = smoothstep(.16, .30, abs(frac(th) - .5)); float d = max(r - R - .10 * R * (1 - t_), abs(v.z) - w); float in_2 = max(.24 * R - r, r - .74 * R); float sp = abs(frac(atan2(v.y, v.x) / TAU * 5) - .5) / 5 * TAU * r; d = max(d, -max(max(.30 * R - r, r - .74 * R), .11 * R - (.314 * 2 * r * .5 - 0 * sp) + sp * 0 + (.0))); return d; }
float clockwork_(float3 p, out float k)
{
    float3 C = float3(3.0, 3.0, 1.5), c = floor(p / C); float d = .9; k = 0; [unroll] for (int j = 0; j < 2; j++) { float3 u = p + (j ? C * .5 : 0), id = floor(u / C), v = (frac(u / C) - .5) * C; float4 h = hash4(id.xy + id.z * 7.7 + j * 31); float s = fmod(abs(id.x + id.y + id.z), 2) < .5 ? 1 : -1; float R = 1.02 + .34 * h.x; float2 mid = (id.xy + .5) * C.xy - (j ? C.xy * .5 : 0); if (h.w < .16) continue; float r0 = length(v.xy); float near_ = max(r0 - R - .13, abs(v.z) - .21); if (near_ > d) continue; if (near_ > .22) { d = near_; continue; } float hub = max(r0 - .16, abs(v.z) - .20); float beat_ = floor(time.x * 1.5) + smoothstep(0, .35, frac(time.x * 1.5)); float a = s * (h.y < .5 ? beat_ * TAU / 24 : time.x * .5) + h.z * 6; float3 w = v; w.xy = turn(w.xy, a); float th = atan2(w.y, w.x) / TAU, n = floor(16 + 10 * h.y); float tooth = 1 - smoothstep(.17, .30, abs(frac(th * n) - .5)); float rim = max(max(r0 - R - .12 * tooth, R * .74 - r0), abs(v.z) - .10); float sp = max(max(abs(frac(th * 5) - .5) / 5 * TAU * r0 - .075, r0 - R * .8), abs(v.z) - .06); float g = min(min(rim, sp), hub); g = max(g, .62 - length(p.xy)); if (g < d) { d = g; k = 1 + h.x * .8 + (hub < min(rim, sp) + .01 ? 1 : 0); } } float ax = 9; return d * .68;
}
float4 clockwork(At q)
{
    ROOM(.75) float3 o = float3(.15 * sin(t * .5), .15 * cos(t * .4), t * .9), d = look_(q.p * 1.1, .25 * sin(t * .17), .16 * sin(t * .29)); SEEK(clockwork_, 78, 14, 1) float3 bg = lerp(lerp(SPARK, PALE, .35), MAIN, saturate(.25 + length(q.p) * .6)) * (.75 + .35 * low.x + .15 * hit.x), col = bg;
    [branch] if (on) { FACING(clockwork_) float lv = level((uint)(frac(k * 7.3) * 24)); float3 tint_ = k > 1.8 ? SPARK : lerp(MAIN, k > 1.4 ? PALE : SECOND, .45); col = lerp(body3(tint_, n, d, normalize(float3(-.4, .7, -.55))), sky(reflect(d, n)), .30); float r = length(p.xy); col += lerp(SPARK, PALE, .3) * (pulse3((p.z - o.z) * 1.4) * .5 + lv * .16); col = lerp(bg, col, exp(-z * z * .017)); }
    LEAVE(z * .03 + k * .15)
}
// A town of paper that folds itself up, street by street, with the beat.
float popcity_(float3 p, out float k)
{
    float2 C = float2(1.5, 1.5), c = floor(p.xz / C), v = (frac(p.xz / C) - .5) * C; float4 h = hash4(c + 41); float d = p.y; k = 0; if (abs(c.x + .5) < .9) return min(d, .75) * .8; float far = (c.y + .5) * C.y - time.x * .95 * 1.35; float up = smoothstep(17, 9, far + 3 * h.x); float e = up * (1 + .16 * sin(up * 9) * (1 - up)); float H = (.6 + 2.1 * h.y * h.y + .7 * level((uint)(h.z * 24))) * max(e, .02); float lean = (1 - up) * 1.4; float3 u = float3(v.x, p.y, v.y); u.yz = turn(float2(u.y, u.z - .5), lean) + float2(0, .5); float W = .44 + .12 * h.w; float b = box3(u - float3(0, H * .5, 0), float3(W, H * .5, W * .9)); k = 1 + h.x * .9; float roof = h.w < .5 ? max(dot(float2(abs(u.x), u.y - H - .42 * e), float2(.69, .724)), abs(u.z) - W * .98) : 9; roof = max(roof, H - .02 - u.y); if (roof < b) { b = roof; k = 2; } if (b < d) d = b; else k = 0; return min(d, .75) * .74;
}
float4 popcity(At q)
{
    ROOM(1.3) float3 o = float3(.25 * sin(t * .3), 1.35 + .2 * sin(t * .23), time.x * .95 * 1.35), d = look_(q.p, .06 * sin(t * .3), .22 * sin(t * .21)); d.y -= .08; SEEK(popcity_, 78, 22, 1) float2 s = d.xy / max(d.z, .2); float3 bg = lerp(lerp(PALE, SPARK, .22), MAIN, saturate(d.y * 1.6)); float sun = length(s - float2(-.35, .38)) - .17; bg = lerp(bg, SPARK, smoothstep(.006, -.006, sun)); [unroll] for (int j = 0; j < 3; j++) { float x = s.x * (1.2 + .5 * j) + j * 3.3 + q.t * .02 * (j + 1); float hl = .10 + .13 * j * .5 + .10 * noise(float2(x * 2.2, j)) ; float cl = min(length(float2(frac(x * .5) - .5, (s.y - .55 - .10 * j) * 1.4)) - .09, length(float2(frac(x * .5) - .40, (s.y - .53 - .10 * j) * 1.4)) - .06); bg = lerp(bg, lerp(PALE, MAIN, .06), smoothstep(.008, -.004, cl)); } float3 col = bg;
    [branch] if (on) { FACING(popcity_) float2 c = floor(p.xz / 1.5); float4 h = hash4(c + 41); float lv = level((uint)(h.z * 24)); float3 tint_ = k < .5 ? lerp(PALE, SECOND, .20) : k < 1.95 ? (h.x < .3 ? MAIN : h.x < .55 ? SPARK : h.x < .8 ? lerp(PALE, MAIN, .15) : SECOND) : lerp(SECOND, MAIN, h.y); float lit = saturate(dot(n, normalize(float3(-.55, .75, -.35)))); col = tint_ * (.48 + .60 * lit) * (.95 + .05 * noise(p.xy * 40 + p.z * 31)); if (k > .5 && k < 1.95) { float2 w = (abs(n.x) > .5 ? p.zy : p.xy) * float2(3.6, 3.0); float2 g = abs(frac(w) - .5); float win = smoothstep(.29 + .01 * z, .27, max(g.x, g.y * .85)); col = lerp(col, lerp(GROUND, lerp(PALE, SPARK, .3) * 1.1, step(.45, hash(floor(w) + c) + .35 * lv - .1)), win * saturate(1.3 - z * .06)); } if (k < .5) { col = lerp(col, lerp(MAIN, SECOND, .5), smoothstep(1.24, 1.22, abs(p.x))); col = lerp(col, PALE, smoothstep(.06, .04, abs(p.x)) * step(.45, frac(p.z * .7))); col += SPARK * pulse3(p.z - o.z) * .4; } col += SPARK * hit.x * .10 * lv; col = lerp(bg, col, exp(-z * z * .0062)); } LEAVE(z * .015 + k * .13)
}
// Within a cloud, at night, while it thunders.
float4 thunder(At q)
{
    FLAT_OUT float t = q.t * 1.5; float3 o = float3(.8 * sin(t * .2), .5 * sin(t * .27), t * 1.7), d = look_(q.p, .30 * sin(t * .19), .16 * sin(t * .23)); float3 light = 0; float left = 1; float z = .5 + .35 * hash(q.p * 311.7 + frac(time.y) * 0); float fl_ = saturate(hit.x * 1.3 + hit.y); float3 seat = float3(2.4 * sin(time.y * .7), 1.5 * cos(time.y * .53), 7); 
    [loop] for (int i = 0; i < 26; i++) { float3 p = o + d * z; float2 a = p.xz * .42 + p.y * float2(.23, -.31); float dens = noise(a + p.y * .5) * .60 + noise(a * 2.3 + p.y * 1.1 + 5) * .27 + noise(a * 5.1 - p.y * 2.3) * .13; dens = saturate((dens - .43) * 3.4) * saturate(length(p.xy - o.xy) * .9 - .2 + .13 * z); [branch] if (dens > .01) { float3 to = p - o - seat; float inner = exp(-dot(to, to) * .16); float u = saturate(.5 + .5 * d.y + .25 * (dens - .5)); float3 c = lerp(lerp(GROUND, SECOND, .55), lerp(MAIN, PALE, .22), u) * (.55 + .30 * low.x) + lerp(SPARK, PALE, .55) * inner * (.15 + 1.15 * fl_) + SPARK * exp(-sq((frac(p.z * .05 - time.y * .22) - .5) * 8)) * .22; float a2 = 1 - exp(-dens * (.30 + z * .055) * 2.2); light += left * a2 * c; left *= 1 - a2; if (left < .03) break; } z *= 1.105; z += .10; }
    float3 bg = lerp(GROUND, SECOND, .45) + lerp(MAIN, SPARK, .3) * .25 * low.x; float2 s = d.xy / max(d.z, .2); float bolt = 0; [unroll] for (int j = 0; j < 2; j++) { float seed_ = hit.w + j * 17; float4 h = hash4(float2(seed_, 7)); float x = (h.x - .5) * 1.5 + (h.y - .5) * .8 * s.y; float y = s.y * 3 + seed_; x += .16 * (noise(float2(y, 1)) - .5) * 2 + .06 * (noise(float2(y * 3.1, 5)) - .5) * 2 + .025 * (noise(float2(y * 9, 9)) - .5) * 2; float dd = abs(s.x - x); bolt += (.0035 / (dd + .0028) * .75 + exp(-dd * 9) * .28) * smoothstep(1.2, .2, abs(s.y - .1)); } light += (bg + lerp(SPARK, PALE, .75) * bolt * fl_) * left + lerp(SPARK, PALE, .6) * bolt * fl_ * .30;
    float rn = streaks(q.p, 0, q.t * .9, 60); light += PALE * rn * .10 * smoothstep(.4, 1.4, length(q.p)); return float4(any_(tame(light), z * .04), 1) * q.full;
}
// A hall whose vaults are set with a thousand small mirrors, and lamps below them.
float sheesh_(float3 p, out float k)
{
    float zc = p.z / 3.0, f = (frac(zc) - .5) * 3.0, x = abs(p.x), y = p.y; float R = length(float2(x, max(y - 1.5, 0))); float vault = 2.05 - R; k = 0; float d = min(vault, y); if (y < vault) k = 1; float dome = length(float3(p.x, y - 2.95, f)) - 1.35; d = y < vault ? d : max(vault, -(-dome)); d = min(max(vault, -dome * 0 - 9), y); d = min(vault, y);
    float3 v = float3(x, y, f - 1.5 * sign(f)); float ar = length(float2(v.x, max(v.y - 1.25, 0))); float cusp = .10 * abs(sin(atan2(v.x, max(v.y - 1.25, .001)) * 4.5)) * step(1.25, v.y); float arch = max(1.42 - ar + cusp, abs(v.z) - .17); if (arch < d) { d = arch; k = 2; } float col_ = max(length(v.xz - float2(1.62, 0)) - .19 - .05 * smoothstep(1.0, 1.25, v.y) - .06 * smoothstep(.25, .05, v.y), v.y - 1.4); if (col_ < d) { d = col_; k = 3; }
    float3 l = float3(p.x, y - 1.95 - .05 * sin(time.y + floor(zc)), f); float lamp = min(length(l * float3(1, .85, 1)) - .17, max(length(l.xz) - .012, -l.y)); if (lamp < d) { d = lamp; k = 4; } return d * .86;
}
float4 sheesh(At q)
{
    ROOM(.8) float3 o = float3(.4 * sin(t * .3), 1.15 + .1 * sin(t * .4), t * .95), d = look_(q.p, .05 * sin(t * .3), .30 * sin(t * .21)); d.yz = turn(d.yz, -.12); SEEK(sheesh_, 60, 24, 1) float3 bg = lerp(SPARK, PALE, .45) * (.8 + .3 * low.x), col = bg;
    [branch] if (on) { FACING(sheesh_) float f = (frac(p.z / 3) - .5) * 3, id = floor(p.z / 3); float3 lp = float3(0, 1.95, p.z - f), to = lp - p; float fall = 1 / (1 + dot(to, to) * .9); float lv = level((uint)(frac(id * .23) * 24)); float lamp = (.75 + .7 * lv + .4 * hit.x) * fall; float dif = saturate(dot(n, normalize(to))); float3 tint_ = k < .5 ? lerp(SECOND, MAIN, .45) : k < 1.5 ? lerp(GROUND, SECOND, .5) : k < 2.5 ? lerp(MAIN, PALE, .25) : k < 3.5 ? lerp(PALE, MAIN, .15) : lerp(SPARK, PALE, .5); col = tint_ * (.30 + 1.1 * dif * lamp + .25 * lamp);
      [branch] if (k < .5) { float2 u = float2(p.y > 1.5 ? atan2(p.x, p.y - 1.5) * 2.05 : sign(p.x) * (3.22 + 1.5 - p.y), p.z); float2 g = u * 5.2, c = floor(g), w = frac(g) - .5; float a = atan2(w.y, w.x), star = length(w) * (1 + .28 * cos(a * 8)); float4 h = hash4(c); float aa = .02 + .012 * z; float in2 = smoothstep(.40 + aa, .40 - aa, star) * saturate(1.4 - z * .055); float3 nn = normalize(n + (h.xyz - .5) * .55), r = reflect(d, nn); float gl = pow(saturate(dot(r, normalize(to))), 22); float tw = pow(saturate(.5 + .5 * sin(time.x * 1.3 + h.w * 40)), 6); col = lerp(col, sky(r) * .55 + lerp(MAIN, SPARK, h.x) * .15, in2 * .85); col += lerp(PALE, SPARK, h.y * .7) * in2 * (gl * 1.6 + tw * (.20 + 1.1 * level((uint)(h.z * 24)) * (.5 + hit.x))); float2 e = abs(w); col += SPARK * smoothstep(.45, .49, max(e.x, e.y)) * .16 * saturate(1.3 - z * .1); }
      if (k > .5 && k < 1.5) { float3 r = reflect(d, n); float2 g = p.xz * 1.25; float star = length(frac(g) - .5) * (1 + .22 * cos(atan2(frac(g.y) - .5, frac(g.x) - .5) * 8)); col = lerp(col, lerp(PALE, MAIN, .3) * (.35 + lamp), smoothstep(.02 + .01 * z, -.02, abs(star - .36) - .03) * .8); col += lerp(SPARK, PALE, .4) * exp(-(p.x * p.x * 2.2 + f * f * .8)) * (.35 + .6 * lv + .3 * hit.x); col += SPARK * pulse3(p.z - o.z) * .35; } if (k > 3.5) col = lerp(SPARK, PALE, .55) * (.9 + .6 * lv + .4 * hit.x); col += lerp(SPARK, PALE, .3) * (k > 1.5 && k < 3.5 ? pow(1 - saturate(-dot(n, d)), 3) * .4 : 0); col = lerp(bg, col, exp(-z * z * .0062)); } LEAVE(z * .02 + k * .1)
}
// From the window of a night train.
float4 nightrail(At q)
{
    FLAT_OUT float t = q.t * 1.6; float2 p = q.p * float2(1, -1); p.y += .012 * sin(time.y * 2.1) + .014 * hit.x; float3 d = normalize(float3(p.x, p.y + .10, 1.5)); float up = saturate(d.y * 1.5); float3 col = lerp(lerp(SPARK, PALE, .25), lerp(MAIN, SECOND, .55), smoothstep(0, .55, up)); col = lerp(col, lerp(SECOND, GROUND, .5), smoothstep(.45, 1.1, up)); { float2 g = p * 15 + float2(t * .02, 0); float4 h = hash4(floor(g)); col += PALE * step(.74, h.x) * exp(-length(frac(g) - .5 - (h.yz - .5) * .6) * 11) * smoothstep(.1, .5, p.y) * (.5 + .5 * sin(time.y * 2 + h.w * 30)); } float mo = length(p - float2(.62, .52)); col = lerp(col, lerp(PALE, SPARK, .12), smoothstep(.136, .13, mo)); col += PALE * exp(-mo * 5) * (.30 + .3 * low.x);
    { float2 g = float2(p.x * .9 + t * .035, p.y * 2.6); float c = fbm(g * 1.7 + 4); col = lerp(col, lerp(SPARK, PALE, .5), smoothstep(.50, .72, c) * smoothstep(-.1, .25, p.y) * smoothstep(1.0, .35, p.y) * .55); }
    // Hills, a town and trees go by, the nearer the faster.
    [unroll] for (int j = 0; j < 5; j++) { float sp = .05 * pow(2.15, j), x = p.x * (1.3 - .12 * j) + t * sp + j * 7.3, base = .10 - .115 * j; float hgt, lit = 0; float3 c = lerp(lerp(MAIN, SECOND, .5 + .1 * j), GROUND, .10 + .20 * j); if (j == 2) { float i = floor(x * 5); float4 h = hash4(float2(i, 3)); hgt = base + .05 + .14 * h.x * h.x + .11 * level((uint)(h.y * 24)); float2 w = float2(frac(x * 5) * 4, (p.y - base) * 34); float4 u = hash4(floor(w) + i * 3); lit = step(.48, u.x) * step(.22, frac(w.x)) * step(.3, frac(w.y)) * step(p.y, hgt - .012) * (.45 + .8 * level((uint)(u.y * 24))); } else if (j == 4) { float i = floor(x * 1.7); float4 h = hash4(float2(i, 9)); float2 v = float2((frac(x * 1.7) - .5) / 1.7, p.y - base); float tr = 0; hgt = base + .03 * noise(float2(x * 9, 1)) + .26 * h.x * step(.35, h.y) * sqrt(saturate(1 - sq(v.x / .17))) * (.82 + .18 * noise(p * 26 + t * float2(sp, 0) * 20)); } else hgt = base + (.15 - .02 * j) * noise(float2(x * 2.1, j)) + .035 * noise(float2(x * 9, j + 5)); float aa = .003 + .004 * j; col = lerp(col, c, smoothstep(aa, -aa, p.y - hgt)); col += lerp(SPARK, PALE, .4) * lit; if (j == 1) col += lerp(SPARK, PALE, .2) * .16 * exp(-abs(p.y - base + .02) * 14); }
    // The water beside the line, with the light of everything in it, then wires and poles.
    float wat = smoothstep(-.46, -.47, p.y); { float r = noise(float2(p.x * 3 + t * .9, p.y * 40)); float3 w = lerp(lerp(MAIN, SPARK, .3), lerp(SECOND, GROUND, .4), saturate((-.46 - p.y) * 1.8)); w += PALE * exp(-abs(p.x - .62 + .10 * (r - .5)) * 7) * .45 * step(.45, r) + lerp(SPARK, PALE, .3) * smoothstep(.70, .95, r) * (.25 + .6 * low.x); col = lerp(col, w, wat); } float px_ = frac(p.x * .42 + t * .62) - .5, sag = .16 * (1 - 4 * px_ * px_ * 0) * sq(abs(px_) * 2) * 1.0; [unroll] for (int w = 0; w < 3; w++) { float y = .60 + .075 * w + .13 * sq(px_ * 2) + .010 * hit.x * sin(px_ * 40 + time.y * 30 * 0); col = lerp(col, INK, smoothstep(.0055, .002, abs(p.y - y)) * .85); } float pole = min(abs((px_ > 0 ? px_ - .5 : px_ + .5)) / .42 - .014, 9); col = lerp(col, INK, smoothstep(.02, .0, pole) * .9 * step(-.5, p.y)); float arm = max(abs((px_ > 0 ? px_ - .5 : px_ + .5)) / .42 - .10, abs(p.y - .80) - .012); col = lerp(col, INK, smoothstep(.01, 0, arm) * .9);
    // The frame, and lamps of the line that sweep over it.
    float fl_ = exp(-sq((frac(p.x * .11 + t * .31) - .5) * 9)); col += lerp(PALE, SPARK, .4) * fl_ * (.10 + .20 * hit.x); float2 b = float2(view.z - .10, .90) - .12; float fr = length(max(abs(q.p) - b, 0)) - .12; float3 wood = lerp(lerp(GROUND, SECOND, .45), MAIN, .15) * (.6 + 1.0 * fl_ + .25 * low.x); wood += lerp(SPARK, PALE, .3) * smoothstep(.022, .0, abs(fr - .02)) * (.35 + .6 * hit.x); col = lerp(col, wood, smoothstep(-.004, .004, fr)); return float4(any_(tame(col), p.x * .1 + p.y * .25), 1) * q.full;
}
// A cube of cubes that turns itself about, a slice with every beat.
float slices_(float3 p, out float k)
{
    float n = time.x * .85, i = floor(n), ax = fmod(i, 3), s = fmod(floor(i / 3) + i, 3) - 1, P = .84 * (1 + .10 * hit.x), a = smoothstep(.15, .75, frac(n)) * TAU / 4; float3 e = ax < .5 ? float3(1, 0, 0) : ax < 1.5 ? float3(0, 1, 0) : float3(0, 0, 1), u = p; const float3 N = float3(1, 3, 9);
    // The two slices that rest, and the one that turns, each as if the other were not there.
    float3 g = clamp(floor(p / P + .5), -1, 1); if (abs(dot(g, e) - s) < .5) { float on_ = dot(p, e) > s * P ? 1 : -1; if (abs(s + on_) > 1.5) on_ = -on_; g += e * on_; } float d = box3(p - g * P, .325); k = dot(g + 1, N);
    if (ax < .5) u.yz = turn(u.yz, a); else if (ax < 1.5) u.xz = turn(u.xz, a); else u.xy = turn(u.xy, a); g = clamp(floor(u / P + .5), -1, 1); g += e * (s - dot(g, e)); float d2 = box3(u - g * P, .325); if (d2 < d) { d = d2; k = dot(g + 1, N); } return (d - .065) * .9;
}
float4 slices(At q)
{
    ROOM(.6) float a = t * .33, b = .45 * sin(t * .29); float3 o = float3(0, 0, -5.4), d = normalize(float3(q.p.x, -q.p.y, 1.85)); float r0 = length(q.p); o.yz = turn(o.yz, b + .35); d.yz = turn(d.yz, b + .35); o.xz = turn(o.xz, a); d.xz = turn(d.xz, a); float3 bg = lerp(lerp(MAIN, SECOND, .35), GROUND, saturate(r0 * .62)) * (.80 + .3 * low.x); { float2 g = turn(q.p, .5) * 2.4 + float2(q.t * .12, 0); float4 h = hash4(floor(g)); float2 e = abs(frac(g) - .5); bg += lerp(MAIN, SPARK, h.x) * smoothstep(.40, .37, max(e.x, e.y)) * (.05 + .30 * sq(level((uint)(h.y * 24)))) * step(.35, h.z); } bg += lerp(SPARK, PALE, .3) * fronts(r0, 5) * .4; float3 col = bg; float bb = dot(o, d), cc = dot(o, o) - 6.2; [branch] if (bb * bb > cc) { z = -bb - sqrt(bb * bb - cc); [loop] for (int i = 0; i < 64; i++) { p = o + d * z; m = slices_(p, k); if (m < .003) { on = true; break; } z += m; if (z > 8.2) break; } }
    [branch] if (on) { FACING(slices_) float id = floor(k + .5); float lv = level((uint)(frac(id * .37) * 24)); float3 w = abs(n); float3 tint_ = w.x > max(w.y, w.z) ? (n.x > 0 ? MAIN : SPARK) : w.y > w.z ? (n.y > 0 ? PALE : SECOND) : (n.z > 0 ? lerp(MAIN, PALE, .5) : lerp(SPARK, SECOND, .4)); col = lerp(body3(tint_, n, d, normalize(mul(float3x3(1, 0, 0, 0, 1, 0, 0, 0, 1), float3(-.3, .8, -.5)))), sky(reflect(d, n)), .28); col += tint_ * lv * .55 + PALE * pow(max(max(w.x, w.y), w.z), 1) * 0 + lerp(SPARK, PALE, .4) * smoothstep(.985, .80, max(max(w.x, w.y), w.z)) * (.18 + .7 * hit.x); } LEAVE(r0 * .2 + k * .03 * on)
}
// An alley at night after the rain, with signs over it.
float alley_(float3 p, out float k)
{
    float s = p.x > 0 ? 1 : 0, x = abs(p.x), zc = p.z / 2.1 + s * .4, id = floor(zc), f = (frac(zc) - .5) * 2.1; float4 h = hash4(float2(id, s * 7 + 5)); float wall = 1.75 + .22 * h.x - x; float d = min(wall, p.y); k = p.y < wall ? 1 : 0; float step_ = 0; float3 v = float3(x - 1.25, p.y - 1.55 - .9 * h.y, f); float sign_ = box3(v, h.z < .5 ? float3(.36, .24, .035) : float3(.17, .55, .035)) - .02; if (h.w > .18 && sign_ < d) { d = sign_; k = 2 + h.z * .9; } float aw = max(box3(float3(x - 1.55, p.y - 1.12 - .25 * (1.75 - x), f), float3(.34, .02, .72)), -9); if (h.y > .45 && aw < d) { d = aw; k = 3; } float box_ = box3(float3(x - 1.62, p.y - .24, f - .4), float3(.20, .24, .26)); if (h.x > .5 && box_ < d) { d = box_; k = 4; } float w = (frac(p.z / 1.4) - .5) * 1.4; float wire = length(float2(p.y - 3.0 - .22 * p.x * p.x + .1 * sin(floor(p.z / 1.4) * 2), w)) - .015; if (wire < d) { d = wire; k = 5; } return d * .82;
}
float4 alley(At q)
{
    ROOM(.8) float3 o = float3(.28 * sin(t * .3), 1.05 + .04 * abs(sin(t * 2.2)), t * 1.05), d = look_(q.p, .05 * sin(t * .3), .20 * sin(t * .23)); float3 col = 0; float keep_ = 1; float3 fog = lerp(lerp(MAIN, SPARK, .35), SECOND, .45) * (.72 + .4 * low.x);
    [loop] for (int go = 0; go < 2; go++) { z = .03; on = false; [loop] for (int i = 0; i < (go ? 40 : 66); i++) { p = o + d * z; m = alley_(p, k); if (m < .0018 * z + .0008) { on = true; break; } z += m; if (z > 24) break; } float3 c = fog; [branch] if (on) { FACING(alley_) float s = p.x > 0 ? 1 : 0, zc = p.z / 2.1 + s * .4, id = floor(zc), f = (frac(zc) - .5) * 2.1; float4 h = hash4(float2(id, s * 7 + 5)); float lv = level((uint)(h.y * 24)); float3 neon_ = h.x < .4 ? SPARK : h.x < .75 ? lerp(MAIN, PALE, .15) : lerp(PALE, SPARK, .2); float near_ = exp(-(sq(p.y - 1.55 - .9 * h.y) + f * f) * .8) * (.4 + .9 * lv + .3 * hit.x) * step(.18, h.w); float3 tint_ = k < .5 ? lerp(GROUND, SECOND, .55) : k < 1.5 ? lerp(GROUND, SECOND, .25) : k < 3.5 ? lerp(MAIN, SECOND, h.w) : lerp(SECOND, GROUND, .3); c = body3(tint_, n, d, normalize(float3(-p.x * .4, .8, -.2))) * .7 + neon_ * near_ * (k > 1.9 && k < 2.95 ? 0 : .55); if (k < .5) { float2 w = float2(p.z * 1.9, p.y * 1.6); float2 g = abs(frac(w) - .5); float4 u = hash4(floor(w) + s * 50); c = lerp(c, lerp(SPARK, PALE, u.y) * (.30 + .7 * level((uint)(u.z * 24))), smoothstep(.32, .29, max(g.x, g.y)) * step(.66, u.x) * step(1.2, p.y)); }
        if (k > 1.9 && k < 2.95) { float2 u = h.z < .5 ? float2(p.x - (s * 2 - 1) * 1.25, p.y - 1.55 - .9 * h.y) / float2(.36, .24) : float2(p.x - (s * 2 - 1) * 1.25, p.y - 1.55 - .9 * h.y) / float2(.17, .55); float2 g = u * (h.z < .5 ? float2(2.5, 1) : float2(1, 2.5)); float2 w = frac(g * .5 + .5) - .5; float4 r = hash4(floor(g * .5 + .5) + id * 3); float gl = r.x < .33 ? abs(length(w) - .27) : r.x < .66 ? abs(max(abs(w.x), abs(w.y)) - .26) : min(abs(w.x + w.y * (r.y - .5) * 2), abs(w.y - .1)); gl = max(gl, max(abs(w.x), abs(w.y)) - .38); float edge = max(abs(u.x), abs(u.y)); c = lerp(INK, neon_, .16) + neon_ * (smoothstep(.09, .03, gl) * step(edge, .84) + smoothstep(.05, .02, abs(edge - .93))) * (.75 + 1.0 * lv + .5 * hit.x) + neon_ * exp(-gl * 6) * .25; } if (k > 2.96 && k < 3.5) c = lerp(c, PALE, step(.5, frac(p.z * 2.4)) * .4); c = lerp(fog, c, exp(-z * z * .0085)); if (go == 0 && k > .5 && k < 1.5) { float r = noise(p.xz * float2(3.2, 2.4)); float pud = smoothstep(.36, .56, r); float2 rg = p.xz * 2.4; float4 ra = hash4(floor(rg) + 3); float ag = frac(time.y * (.8 + .4 * ra.x) + ra.y); float rp = exp(-sq((length(frac(rg) - .5) - ag * .42) * 22)) * (1 - ag) * step(.5, ra.z); float fr = .42 + .5 * pow(1 - abs(d.y), 3); col += keep_ * c * (1 - fr * (.45 + .55 * pud)); keep_ *= fr * (.45 + .55 * pud); o = p + float3(0, .01, 0); d = normalize(float3(d.x + (r - .5) * .05 + rp * .06, abs(d.y) + rp * .05, d.z)); continue; } } col += keep_ * c; keep_ = 0; break; } col += fog * keep_; float rn = streaks(q.p * float2(1, .4), 0, 0, 1) * 0; { float2 g = float2(q.p.x * 26 + q.p.y * 2, q.p.y * 1.1 - q.t * 3.2); float4 h = hash4(floor(float2(g.x, g.y + hash(float2(floor(g.x), 2)) * 9))); float y = frac(g.y + hash(float2(floor(g.x), 2)) * 9); col += PALE * step(.72, h.x) * smoothstep(.12, 0, abs(frac(g.x) - .5)) * smoothstep(0, .5, y) * smoothstep(1, .5, y) * .13; } LEAVE(z * .02 + k * .1)
}
// Inside a stone that is full of crystals.
float geode_(float3 p, out float k)
{
    float2 w = float2(.35 * sin(p.z * .5), .3 * cos(p.z * .43)); p.xy -= w; float r = length(p.xy), a = atan2(p.y, p.x); float zc = p.z / .62, row = floor(zc); float N = 11, th = a / TAU * N + .5 * fmod(abs(row), 2), c = floor(th); c -= N * floor(c / N); float d = (1.95 - r + .12 * sin(a * 5 + p.z * 2)) * .8; k = 0; [unroll] for (int j = 0; j < 2; j++) { float rr = row + j * (frac(zc) > .5 ? 1 : -1), t2 = a / TAU * N + .5 * fmod(abs(rr), 2), cc = floor(t2), f = frac(t2) - .5; cc -= N * floor(cc / N); float4 h = hash4(float2(cc, rr) + 13); float3 v = float3(f * TAU / N * max(r, .7), 1.98 - r, p.z - (rr + .5) * .62); v.xz -= (h.xy - .5) * float2(.16, .2); v.xy = turn(v.xy, (h.z - .5) * .9); v.zy = turn(v.zy, (h.w - .5) * .9); float L = .45 + .62 * h.x * h.x + .20 * level((uint)(h.y * 24)), R = .085 + .11 * h.z; float2 u = abs(v.xz); float hx = max(u.x * .866 + u.y * .5, u.y) - R; hx = max(hx, (hx + R + (v.y - L) * .62) * .85); if (hx < d) { d = hx; k = 1 + h.w * .95; } } return max(d, .55 - r) * .74;
}
float4 geode(At q)
{
    ROOM(.7) float3 o = float3(.35 * sin(t * .5), .3 * cos(t * .43), t), d = look_(q.p * 1.1, .2 * sin(t * .2), .20 * sin(t * .31)); SEEK(geode_, 72, 13, 1) float3 bg = lerp(SPARK, PALE, .5) * (.9 + .4 * hit.x), col = bg; [branch] if (on) { FACING(geode_) float lv = level((uint)(frac(k * 5.7) * 24)); float3 tint_ = k < .5 ? lerp(GROUND, SECOND, .45) : k < 1.4 ? MAIN : k < 1.75 ? SPARK : lerp(PALE, MAIN, .25); if (k > .5) { float f = pow(1 - saturate(-dot(n, d)), 3); float3 r = refract(d, n, .72); float in2 = .5 + .5 * sin(dot(r, float3(7, 9, 5)) + k * 9); col = tint_ * (.30 + .55 * saturate(dot(n, normalize(float3(-.4, .6, -.6)))) + .40 * in2 + .75 * lv * (.5 + .7 * hit.x)); col = lerp(col, sky(reflect(d, n)), .22 + .4 * f); col += PALE * pow(saturate(dot(reflect(d, n), normalize(float3(-.4, .6, -.65)))), 30) * .9; } else col = body3(tint_, n, d, normalize(float3(0, .4, -.9))) + MAIN * .2 * low.x; col += lerp(SPARK, PALE, .3) * pulse3((p.z - o.z) * 1.4) * .5; col = lerp(bg, col, exp(-z * z * .019)); } LEAVE(z * .03 + k * .3)
}
// A tower of terraces like lotus leaves, each turning against the next.
float vimana_(float3 p, out float k)
{
    k = 0; float out_ = max(length(p.xz) - 2.3, p.y - 2.4); if (out_ > .3) { k = 5; return min(out_, (p.y + 1.72) * .9); }
    float d = .5; float near_ = clamp((p.y + 1.45 - .22) / .52, 0, 5); [unroll] for (int i = 0; i < 2; i++) { float j = clamp(floor(near_) + i, 0, 5); float R = 1.95 - .30 * j, Y = -1.45 + .52 * j + .03 * band((uint)min(j, 4)); float3 v = p; v.y -= Y; v.xz = turn(v.xz, time.x * (fmod(j, 2) > .5 ? .30 : -.24) + j * .4); float N = 16 - 2 * floor(j / 2), a = atan2(v.z, v.x) / TAU * N, f = (frac(a) - .5) / N * TAU; float r = length(v.xz); float2 u = float2(r * cos(f), r * sin(f)); float lift = .30 * sq(saturate((u.x - R * .62) / (R * .5))); float wd = .34 * R * 6.28 / N * 1.45 * sqrt(saturate((R * 1.12 - u.x) / (R * .55))); float leaf = max(max(abs(v.y - lift) - .045, abs(u.y) - wd), max(u.x - R * 1.12, R * .30 - u.x)); float drum = max(r - R * .66, abs(v.y - .24) - .26); float win = .0; if (leaf < d) { d = leaf; k = 1 + fmod(j, 3) * .4; } if (drum < d) { d = drum; k = 3; } } float top_ = length((p - float3(0, 1.98, 0)) * float3(1, .72, 1)) - .24 - .05 * hit.x; if (top_ < d) { d = top_; k = 4; } float gr = p.y + 1.72; if (gr < d) { d = gr; k = 5; } return d * .60;
}
float4 vimana(At q)
{
    ROOM(.7) float b = t * .22; float3 o = float3(5.6 * sin(b), .7 + .9 * sin(t * .27), -5.6 * cos(b)), f = normalize(float3(0, .25, 0) - o), s = normalize(cross(float3(0, 1, 0), f)), d = normalize(f * 1.75 + s * q.p.x - cross(f, s) * q.p.y); SEEK(vimana_, 80, 19, 1) float2 u = q.p + float2(0, .22); float r0 = length(u), a0 = atan2(u.y, u.x); float3 bg = lerp(lerp(SPARK, PALE, .25), lerp(MAIN, SECOND, .5), saturate(r0 * .85)) * (.78 + .3 * low.x); float ray = step(.5, frac(a0 / TAU * 24 + q.t * .05)); bg *= .86 + .22 * ray; float hal = abs(frac(r0 * 3.2 - q.t * .10) - .5); bg += lerp(SPARK, PALE, .4) * smoothstep(.12, .05, hal) * .20 * (.5 + hit.x) * smoothstep(1.3, .3, r0); float3 col = bg;
    [branch] if (on) { FACING(vimana_) float r = length(p.xz), a = atan2(p.z, p.x), lv = level((uint)(saturate((p.y + 1.7) / 3.8) * 23)); float3 tint_ = k > 4.5 ? lerp(GROUND, SECOND, .5) : k > 3.5 ? lerp(SPARK, PALE, .45) : k > 2.5 ? lerp(SECOND, MAIN, .35) : k < 1.2 ? MAIN : k < 1.6 ? SPARK : lerp(PALE, MAIN, .15); col = lerp(body3(tint_, n, d, normalize(float3(-.45, .75, -.4))), sky(reflect(d, n)), k > 4.5 ? .30 : .14); if (k > 2.5 && k < 3.5) { float2 g = float2(a / TAU * 28, 0); float w = smoothstep(.27, .22, abs(frac(g.x) - .5)); col = lerp(col, lerp(SPARK, PALE, .5) * (.55 + 1.0 * lv + .3 * hit.x), w * .9); } if (k < 2.5) col += lerp(SPARK, PALE, .3) * lv * .32; if (k > 3.5 && k < 4.5) col *= 1.1 + .6 * hit.x; if (k > 4.5) { float rn = frac(r * .42 - time.y * .22); col += lerp(SPARK, PALE, .3) * (exp(-sq((rn - .5) * 10)) * (.25 + .7 * hit.x) * exp(-r * .12)); float pt = abs(r * (1 + .06 * cos(a * 16)) - 3.1); col = lerp(col, PALE * .8, smoothstep(.07, .04, pt) * .7); } col = lerp(bg, col, exp(-z * z * .0042)); } LEAVE(k * .1 + z * .015)
}
// His: a shopping arcade that has been shut for years, and the music still plays.
float mall_(float3 p, out float k)
{
    float s = p.x > 0 ? 1 : 0, x = abs(p.x), zc = p.z / 2.8, id = floor(zc), f = (frac(zc) - .5) * 2.8; float4 h = hash4(float2(id, s * 3 + 61)); float d = min(p.y, 2.9 - p.y); k = p.y < 1.4 ? 0 : 1; float wall = 2.3 - x; float shop = box3(float3(x - 2.9, p.y - .95, f), float3(1.1, .90, 1.05)); float w2 = max(wall, -shop); float back = 3.7 - x; w2 = min(max(w2, wall), max(back, wall * 0 - 9)); if (w2 < d) { d = w2; k = wall > -.12 ? 2 : 3; } float pil = box3(float3(x - 2.1, p.y - 1.45, f - 1.4 * sign(f)), float3(.16, 1.45, .16)); if (pil < d) { d = pil; k = 4; } float3 v = float3(x - 2.75, p.y, f - .2 * (h.x - .5)); float body_ = max(length(v.xz * float2(1, 1.25)) - .17 - .05 * sin(v.y * 4 + 1), abs(v.y - .85) - .42); float hd = chunk((v - float3(0, 1.45, 0)) * float3(1, .85, 1)) - .12; float mq = min(min(body_, hd), max(length(v.xz) - .035, v.y - .5)); if (h.y > .25 && mq < d) { d = mq; k = 5; } float3 pl = float3(p.x, p.y, (frac(p.z / 5.6) - .5) * 5.6); float pot = max(max(abs(pl.x), abs(pl.z)) - .32 - .08 * pl.y, pl.y - .42); float a = atan2(pl.z, pl.x), r = length(pl.xz); float palm = max(abs(pl.y - 1.75 - .30 * sin(r * 2.6)) - .025, max(r - .95, abs(frac(a / TAU * 7 + .1 * sin(time.y * .6)) - .5) * r * .9 - .11 * (1.05 - r))); palm = min(palm, max(r - .055, pl.y - 1.8)); if (pot < d) { d = pot; k = 4; } if (palm < d) { d = palm; k = 6; } return d * .74;
}
float4 mall(At q)
{
    ROOM(.8) float3 o = float3(1.05 * sin(t * .19), 1.25 + .035 * abs(sin(t * 2.2)), t * 1.05), d = look_(q.p, .05 * sin(t * .3), .32 * sin(t * .21)); SEEK(mall_, 78, 24, 1) float3 fog = lerp(lerp(MAIN, SPARK, .30), SECOND, .30) * (.70 + .35 * low.x), col = fog;
    [branch] if (on) { FACING(mall_) float s = p.x > 0 ? 1 : 0, id = floor(p.z / 2.8), f = (frac(p.z / 2.8) - .5) * 2.8; float4 h = hash4(float2(id, s * 3 + 61)); float lv = level((uint)(h.z * 24)); float open_ = step(.25, h.y); float3 neon_ = h.x < .5 ? SPARK : MAIN; float fz = (frac(p.z / 1.4) - .5) * 1.4; float2 fl2 = floor(float2(p.x, p.z) * 1.6); float3 tint_ = k < .5 ? lerp(PALE, SECOND, fmod(abs(fl2.x + fl2.y), 2) * .75 + .1) : k < 1.5 ? lerp(PALE, SECOND, .45) : k < 2.5 ? lerp(MAIN, PALE, .30) : k < 3.5 ? lerp(SECOND, neon_, .35) : k < 4.5 ? lerp(PALE, SPARK, .2) : k < 5.5 ? PALE : lerp(SECOND, MAIN, .5); col = old3(tint_, p * .9, n, z, normalize(float3(-p.x * .3, .85, -.35))) * .72; float dead = step(.22, hash(float2(floor(p.z / 1.4), 77))), fk = dead * (.55 + .8 * level((uint)(frac(floor(p.z / 1.4) * .19) * 24)) + .3 * hit.x);
      if (k > .5 && k < 1.5) { float lt = max(abs(p.x) - .75, abs(fz) - .16); col = lerp(col, lerp(PALE, SPARK, .15) * (.25 + 1.0 * fk), smoothstep(.02, -.01, lt)); } if (k < .5) { col += lerp(PALE, SPARK, .3) * steps3(exp(-(max(abs(p.x) - .75, 0) * 1.6 + abs(fz) * 1.1))) * fk * .28; float3 r = d; r.y = -r.y; col = lerp(col, fog * 1.15, .30 * pow(1 - abs(d.y), 3)); col += neon_ * exp(-max(2.3 - abs(p.x), 0) * 1.5) * open_ * (.18 + .45 * lv); } if (k > 1.5 && k < 2.5) { float2 u = float2(f, p.y - 2.25); float2 g = u * float2(3.4, 4); float2 w = frac(g) - .5; float4 r = hash4(floor(g) + id * 3 + s * 5); float gl = r.x < .5 ? abs(length(w) - .26) : min(abs(w.x + .15), abs(w.y - .15)); gl = max(gl, max(abs(w.x), abs(w.y)) - .36); float in2 = step(abs(u.x), .88) * step(abs(u.y), .125); col = lerp(col, neon_ * (.35 + 1.2 * lv * open_ + .4 * hit.x * open_), smoothstep(.10, .05, gl) * in2); col += neon_ * exp(-max(abs(u.x) - .9, 0) * 4 - abs(u.y) * 5) * open_ * (.15 + .5 * lv); if (open_ < .5) col = lerp(col, lerp(SECOND, GROUND, .4) * (.7 + .5 * step(.5, frac(p.y * 9))), step(max(abs(f) - 1.05, abs(p.y - .95) - .90), 0)); } if (k > 2.6 && k < 5.6) col += neon_ * open_ * (.10 + .5 * lv) * (k < 3.5 ? 1 : .5); if (k > 4.6 && k < 5.6) col = lerp(col, INK, smoothstep(.22, .10, abs(dot(n, d))) * saturate(1.4 - z * .12)); col += SPARK * pulse3(p.z - o.z) * .22; col = mist(col, fog, z, .0070); } LEAVE(z * .02 + k * .1)
}
// And that album's: off the line, with everything it has.
float launch_(float3 p, out float k)
{
    float d = p.y; k = 10; float x = abs(p.x); float wall = max(abs(x - 3.3) - .10, p.y - .62); if (wall < d) { d = wall; k = 11; } float f = (frac(p.z / 7) - .5) * 7; float gan = min(max(max(abs(x - 3.55), abs(f)) - .09, p.y - 3.3), box3(float3(p.x, p.y - 3.3, f), float3(3.6, .16, .10))); if (gan < d) { d = gan; k = 12; } float Z = time.x * 6.2 + 4.0; float3 u = p - float3(-.95 + .05 * sin(time.y * 9), .0, Z + .45 * sin(time.x * .5)); float kk; float lift = .055 * (.5 + .5 * sin(time.x * 1.3)); u.yz = turn(u.yz, -lift); [branch] if (dot(u, u) < 8) { float e = car3(u, kk); if (e < d) { d = e; k = kk; } } else d = min(d, length(u) - 2.4); float3 w = p - float3(.95, .0, Z + .8 - .9 * sin(time.x * .37)); [branch] if (dot(w, w) < 8) { float e = car3(w, kk); if (e < d) { d = e; k = kk + 20; } } else d = min(d, length(w) - 2.4); return d * .86;
}
float4 launch(At q)
{
    ROOM(1) float Z = t * 6.2; float3 o = float3(.35 * sin(t * .41), .72 + .25 * sin(t * .27) + .02 * hit.x * sin(time.y * 60) * 0, Z), at_ = float3(.15 * sin(t * .3), .62, Z + 5), f = normalize(at_ - o), s = normalize(cross(float3(.07 * sin(t * .5), 1, 0), f)), d = normalize(f * 1.02 + s * q.p.x - cross(f, s) * q.p.y); SEEK(launch_, 78, 52, 1) float3 bg = lerp(lerp(SPARK, MAIN, .45), lerp(SECOND, GROUND, .55), pow(saturate(d.y * 1.6 + .06), .5)); { float X = atan2(d.x, d.z) * 16; float2 g = float2(X * 2.4 + Z * .0, d.y * 60); float4 h = hash4(floor(g)); bg = lerp(bg, lerp(GROUND, SECOND, .3) + lerp(SPARK, PALE, h.y) * step(.55, h.x) * smoothstep(.42, .2, length(frac(g) - .5)) * (.3 + .9 * level((uint)(h.z * 24))), step(d.y, .13 + .03 * noise(float2(X, 1))) * step(.045, abs(d.x))); } float3 col = bg;
    [branch] if (on) { FACING(launch_) [branch] if (k < 9.5 || k > 19) { bool two = k > 19; float3 u = two ? p - float3(.95, 0, Z + 4.8 - .9 * sin(t * .37)) : p - float3(-.95, 0, Z + 4 + .45 * sin(t * .5)); col = lacquer(two ? k - 20 : k, u, n, d, t * 21); if (two && k < 20.5) col = lerp(col, SPARK * .9, .45); float run = exp(-sq((frac(p.z / 7) - .5) * 6)); col += PALE * run * saturate(n.y) * .4; } else { float lv = level((uint)(frac(floor(p.z / 7) * .17) * 24)); if (k < 10.5) { float ru = noise(p.xz * float2(9, .35)); col = lerp(GROUND, SECOND, .32) * (.65 + .4 * ru); float gr = exp(-sq((abs(p.x) - .95) * 2.2)); col = lerp(col, INK * 1.5, gr * .55); float aa = .012 + .006 * z; float ln2 = smoothstep(.05 + aa, .035, abs(p.x)) + smoothstep(.06 + aa, .045, abs(abs(p.x) - 2.2)); col = lerp(col, PALE * .95, saturate(ln2) * .9); col += lerp(SPARK, PALE, .4) * exp(-sq((frac(p.z / 7) - .5) * 5)) * (.15 + .4 * lv); float2 b = abs(p.xz - float2(p.x > 0 ? .95 : -.95, Z + 4.3)); col += lerp(SPARK, MAIN, .3) * exp(-2.6 * max(max(b.x - .6, b.y - 1.7), 0)) * (.25 + .9 * hit.x); } else if (k < 11.5) col = lerp(lerp(SECOND, MAIN, .4), PALE, step(.5, frac(p.z * .22 + .5 * step(.31, p.y))) * .7) * .8 + SPARK * smoothstep(.05, .02, abs(p.y - .60)) * (.4 + 1.0 * lv); else { float bulb = length(frac(float2(p.x * 2.4, p.y * 6.2)) - .5); col = lerp(SECOND, GROUND, .3) + lerp(SPARK, PALE, .4) * smoothstep(.34, .24, bulb) * step(3.1, p.y) * (.35 + 1.1 * level((uint)(abs(p.x) * 6.5))); } col += SPARK * pulse3(p.z - o.z) * .22; } col = lerp(bg, col, exp(-z * z * .0012)); }
    // Rubber burns behind both of them, and fire comes out below.
    [unroll] for (int j = 0; j < 2; j++) { float3 w = float3(j ? .95 : -.95, .25, Z + (j ? 4.8 - .9 * sin(t * .37) : 4 + .45 * sin(t * .5)) - 1.9) - o; float3 v = float3(dot(w, s), dot(w, cross(f, s)), dot(w, f)); if (v.z < .2) continue; float2 c = v.xy / v.z * 1.02; float2 u = q.p * float2(1, -1) - c; float r = length(u * float2(1, 1.5)) * v.z; float sm = fbm(u * v.z * 1.6 + float2(0, -q.t * .9) + j * 5); float sm2 = saturate(sm * 1.7 - .35 - r * .42) * step(z, v.z + 60); col = lerp(col, lerp(lerp(PALE, MAIN, .35), SPARK, .25 * low.x), sm2 * .42); float fl2 = exp(-length(u * v.z * float2(2.2, 4) + float2(0, .2)) * 2.6); col += lerp(SPARK, PALE, .4) * fl2 * (.25 + 1.5 * hit.x); }
    float sp = streaks(q.p, 0, q.t * 1.5, 50); col += lerp(PALE, SPARK, .4) * sp * .30 * smoothstep(.5, 1.5, length(q.p)) * (.5 + hit.x); LEAVE(z * .012 + (k > 19 ? .3 : k * .03))
}
// ---- From one to the next ----
// Nothing here has an edge: what goes and what comes lie over each other for a good while, and most ways bend both of them
// alike, so that one seems to turn into the other. What goes sets out unbent, what comes arrives unbent.
// 0 fades, 1 melts, 2 opens from the middle, 3 slants across, 4 swirls, 5 rushes through, 6 clears like mist, 7 follows a
// ripple, 8 lets the light come first, 9 drifts, 10 follows the arms of a spiral, 11 comes in waves, 12 opens like a flower,
// 13 comes in blocks and 15 in honeycombs, each of which grows out of its middle, 14 rushes in along lines of speed, 16 bleeds
// like ink, 17 is scribbled over, 18 shoots past, 19 rises like exhaust, and 20 is blown in like petals.
float2 moved(float2 at)
{
    // In the bar it is the upper right corner of what will be on the screen, a good deal smaller.
    // What stands at the foot of the screen is shown from there, smaller still, and goes on beside itself.
    [branch] if (high.z > 0)
    {
        BAR = at; [branch] if (SEED < .5) return float2(view.x - (high.w - at.x) * high.z, at.y * high.z);
        LESS = 3.4; float z = high.z * LESS, x = (high.w - at.x) * z / view.x; return float2(view.x * (1 - abs(x - 2 * round(x * .5))), view.y + min(at.y * z - view.y * .19, 0));
    }
    [branch] if (ROLE < .5) return at;
    float2 mid = view.xy * .5, p = (at / view.xy * 2 - 1) * float2(view.z, 1); float bent = ROLE > 1.5 ? COME - 1 : COME, side = SEED < .5 ? 1 : -1, much = view.w > .5 ? 1 : .35, unit = view.y * .5;
    if (WAY == 1) { float2 g = p * 1.15 + SEED * 40; return at + (float2(noise(g), noise(g + 17.3)) - .5) * bent * .85 * much * unit; }
    if (WAY == 4) { float a = side * 1.5 * bent * sq(saturate(1 - length(p) / (view.w > .5 ? 1.7 : 1))); return mid + turn(p, a) * unit; }
    if (WAY == 5) return mid + (at - mid) / (1 + bent * (bent > 0 ? .42 : .20) * much);
    if (WAY == 7) { float far = length(p), ring_ = exp(-sq((far / length(float2(view.z, 1)) - COME * 1.7 + .35) * 4.5)); return at - p / (far + .45) * ring_ * .20 * much * unit; }
    if (WAY == 9) return at + float2(side * .42, .10) * bent * much * unit;
    if (WAY == 10) { float far = length(p); return mid + turn(p, side * .55 * bent * exp(-far * .9)) * unit / (1 + bent * .16 * much); }
    if (WAY == 11) return at + float2(0, sin(p.x * 2.3 + SEED * 6 + COME * 4)) * bent * .16 * much * unit;
    if (WAY == 12) { float far = length(p); return mid + turn(p, side * .30 * bent * exp(-far * .8)) * unit / (1 + bent * .20 * much); }
    if (WAY == 14) return mid + (at - mid) / (1 + bent * (bent > 0 ? .62 : .30) * much);
    if (WAY == 16) { float2 g = p * 1.9 + SEED * 30; return at + (float2(noise(g), noise(g + 11.7)) - .5) * bent * .34 * much * unit; }
    if (WAY == 17) return at + float2(side * .10, .05 * sin(p.x * 3)) * bent * much * unit;
    if (WAY == 18) return mid + (at - mid) * float2(1 / (1 + abs(bent) * .55 * much), 1) + float2(side * .55 * bent * much * unit, 0);
    if (WAY == 19) return at + float2(.10 * sin(p.y * 2.6 + SEED * 8 + COME * 3), .20) * bent * much * unit;
    if (WAY == 20) return at + float2(side * .22, -.12 + .05 * sin(p.x * 3 + SEED * 5)) * bent * much * unit;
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
    else if (WAY == 12) { soft = .95; float r = length(p) / length(float2(half_, 1)), a = atan2(p.y, p.x); far = .72 * r + .28 * (.5 - .5 * cos(a * (r < .30 ? 8 : 16) + side * COME * 2)) * smoothstep(0, .22, r) * (.6 + .4 * cos((r - .30) * 9)); }
    else if (WAY == 13) { soft = .95; float2 g = p * 4.6 + SEED * 20, f = frac(g) - .5, e = abs(f); float rim = smoothstep(.5, .05, max(e.x, e.y)); far = .42 * length(p) / length(float2(half_, 1)) + .58 * (.95 - rim * lerp(.35, .95, hash(floor(g)))); }
    else if (WAY == 14) { soft = .85; float r = length(p) / length(float2(half_, 1)), a = atan2(p.y, p.x) / TAU; far = .55 * (1 - r) + .45 * round_(frac(a) * 46, 46, 3 + floor(SEED * 9)); }
    else if (WAY == 15) { soft = .95; float e; float2 id = cell6(p * 2.7 + SEED * 9, e); far = .45 * ((side * p.x + .3 * p.y) / (half_ + .3) * .5 + .5) + .55 * (.95 - smoothstep(0, .45, e) * lerp(.35, .95, hash(id))); }
    else if (WAY == 16) { soft = .55; float2 g = p * 1.25 + SEED * 40; g += .55 * (float2(noise(g * 2.1), noise(g * 2.1 + 9)) - .5); far = .62 * noise(g) + .26 * noise(g * 2.9 + 4) + .12 * length(p) / length(float2(half_, 1)); }
    else if (WAY == 17) { soft = .5; float z = p.y * 3.1 + SEED * 5 + .25 * noise(float2(p.x * 3, p.y * 2)), tri = abs(frac(z) - .5) * 2; far = .60 * (.5 - .5 * p.y) + .40 * abs(tri - (fmod(floor(z), 2) < 1 ? 1 : 0) * .0 - (.5 + .5 * side * p.x / half_)); }
    else if (WAY == 18) { soft = .8; far = .55 * (.5 - .5 * side * p.x / half_) + .45 * (.6 * noise(float2(p.x * .5 + COME * 2 * side, p.y * 8 + SEED * 30)) + .4 * noise(float2(p.x * .9 + 3, p.y * 19))); }
    else if (WAY == 19) { soft = .9; float2 g = p * 1.35 + float2(SEED * 30, COME * 1.4); far = .55 * (.62 * noise(g + .5 * noise(g * 2.2)) + .38 * noise(g * 2.7 + 3)) + .45 * (.5 - .5 * p.y); }
    else if (WAY == 20) { soft = .75; float2 g = turn(p, .55 * side) * float2(2.0, 4.6) + float2(-COME * 1.5 * side, SEED * 20); far = .55 * ((side * p.x - .4 * p.y) / (half_ + .4) * .5 + .5) + .45 * smoothstep(.2, .8, noise(g)); }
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
        float ends, thick = ribbon(1 - BAR.x / high.w, ends), y = BAR.y / high.w * 320;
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
#define BEGIN Out o; o.c = 0; o.much = 0; float2 m = there(at.xy); [branch] if (ROLE > 1.5 ? m.x < .004 : ROLE > .5 && m.x > .996) return o; At q = place(moved(at.xy) + shift.xy);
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
ART(114, rangoli) ART(115, paisley) ART(116, jali) ART(117, diyas) ART(118, peacock) ART(119, lotus) ART(120, chakra) ART(121, bandhani) ART(122, lorry)
ART(123, henna) ART(124, yantra) ART(125, kolam) ART(126, invaders) ART(127, falling) ART(128, maze) ART(129, platform) ART(130, barrage) ART(131, pixelfire)
ART(132, highway) ART(133, pinball) ART(134, speed) ART(135, sakura) ART(136, aura) ART(137, sigil) ART(138, blades) ART(139, summer) ART(140, wave)
ART(141, clash) ART(142, comet) ART(143, cockpit) ART(144, panels) ART(145, spirits) ART(146, truchet) ART(147, mosaic) ART(148, flips) ART(149, spiro)
ART(150, papercut) ART(151, coral) ART(152, weave) ART(153, kaleido) ART(154, bubbles) ART(155, vortex) ART(156, moths) ART(157, crows) ART(158, candles)
ART(159, stacks) ART(160, ghosts) ART(161, graves) ART(162, eruption) ART(163, hypno) ART(164, boom) ART(165, hearts) ART(166, skulls) ART(167, spiders)
ART(168, drip) ART(169, worms) ART(170, sets) ART(171, barbed) ART(172, brain) ART(173, masks) ART(174, tentacles) ART(175, saucers) ART(176, bottles)
ART(177, labor) ART(178, burnout) ART(179, staging) ART(180, motor) ART(181, grinder) ART(182, rims) ART(183, molecule) ART(184, coils) ART(185, globe)
ART(186, reactor) ART(187, boost) ART(188, traffic) ART(189, garage) ART(190, skid) ART(191, burner) ART(192, gears) ART(193, hotrod) ART(194, palace)
ART(195, dungeon) ART(196, voxels) ART(197, trails) ART(198, sponge) ART(199, linked) ART(200, cave) ART(201, dunes) ART(202, canyon) ART(203, underpass)
ART(204, stepwell) ART(205, garlands) ART(206, asteroids) ART(207, coaster) ART(208, arcade) ART(209, shrine) ART(210, isles) ART(211, dragon) ART(212, basalt)
ART(213, gyro) ART(214, reef) ART(215, mirrors) ART(216, apollo) ART(217, skylamps) ART(218, jelly) ART(219, twist) ART(220, monoliths) ART(221, trench)
ART(222, cellar) ART(223, maw) ART(224, bigtop) ART(225, engine) ART(226, overpass) ART(227, tank) ART(228, suburb) ART(229, fingers) ART(230, stare)
ART(231, pile) ART(232, inktown) ART(233, ossuary) ART(234, widow) ART(235, carousel) ART(236, chase) ART(237, rack) ART(238, stage) ART(239, tyres)
ART(240, distil) ART(241, koi) ART(242, clockwork) ART(243, popcity) ART(244, thunder) ART(245, sheesh) ART(246, nightrail) ART(247, slices) ART(248, alley)
ART(249, geode) ART(250, vimana) ART(251, mall) ART(252, launch)
// The bar in the upper right corner while somebody works: a ribbon that hangs from the edge, the bass in the corner and the
// treble where it ends. Everything is in units of its height, 44 of them.
Out p253(float4 at : SV_Position)
{
    Out o; o.much = 1; float x = 1 - at.x / high.w, y = at.y / high.w * 320, ends; float thick = ribbon(x, ends), below = y - thick, ink = smoothstep(.8, -.8, below) * smoothstep(0, .06, ends);
    float3 c = pal(x * .22 + WILD); c = lerp(c, tone[4].rgb, .35 * saturate(1 - y / max(thick, 1)) * low.x); float glow = exp(-max(below, 0) * .20) * ends * (.22 + .40 * low.x + .15 * hit.x);
    // A breath of shadow, so that it can be told from a white window too.
    float dark = .20 * exp(-max(below, 0) * .16) * ends, a = saturate(max(ink, glow * .75 + dark)); o.c = float4(tame(c * max(ink, glow)), a); return o;
}
// Goes over the finished picture and takes the steps out of its edges: where brightness changes at once it is mixed along the
// edge, and everywhere else it stays as it is.
Texture2D<float4> drawn : register(t0);
SamplerState soft_ : register(s0);
float4 p254(float4 at : SV_Position) : SV_Target0
{
    const float3 W = float3(.30, .59, .11); float2 one = 1 / view.xy, uv = at.xy * one; float4 mid = drawn.SampleLevel(soft_, uv, 0);
    float m = dot(mid.rgb, W), a = dot(drawn.SampleLevel(soft_, uv + float2(-.75, -.75) * one, 0).rgb, W), b = dot(drawn.SampleLevel(soft_, uv + float2(.75, -.75) * one, 0).rgb, W), c = dot(drawn.SampleLevel(soft_, uv + float2(-.75, .75) * one, 0).rgb, W), d = dot(drawn.SampleLevel(soft_, uv + float2(.75, .75) * one, 0).rgb, W);
    float low_ = min(m, min(min(a, b), min(c, d))), top = max(m, max(max(a, b), max(c, d)));
    [branch] if (top - low_ < max(.035, top * .11)) return mid;
    float2 way = float2(c + d - a - b, a + c - b - d); way = clamp(way / (min(abs(way.x), abs(way.y)) + max((a + b + c + d) * .03, .008)), -4, 4) * one;
    float4 near = .5 * (drawn.SampleLevel(soft_, uv - way / 6, 0) + drawn.SampleLevel(soft_, uv + way / 6, 0)), far = .5 * near + .25 * (drawn.SampleLevel(soft_, uv - way * .5, 0) + drawn.SampleLevel(soft_, uv + way * .5, 0));
    float l = dot(far.rgb, W); return l < low_ || l > top ? near : far;
}
