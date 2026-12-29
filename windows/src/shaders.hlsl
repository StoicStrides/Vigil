// Everything on the screen is a picture, a plain shape, a line, some light, or a sheet of those with something done to it.

cbuffer Now : register(b0) {
    float4 red, green, blue;    // how a picture's colours become the screen's
    float4 ink;                 // a shape's colour, or the moon's, or a lamp's, and how solid
    float4 shape;               // half its size across and down, how round its corners are, how thick its line is
    float4 screen;              // the screen's size, how bright everything is, and how many dots there are to a unit
    float4 lamp;                // where it is, how strong, and which kind of shape it is
    float4 rings[6];            // on a pond: where each one began, how long ago, and how strong it is
};
Texture2D picture : register(t0);
Texture2D where : register(t1);
Texture2D gas : register(t2);
SamplerState smooth : register(s0);
SamplerState around : register(s1);

// A screen only has 256 steps from black to white, and in the dark each one is easy to see, so anything fading would show up as
// patches with hard edges. So the light's worked out exactly, then each point settles up or down by less than a step, which the
// eye takes as smooth. Black stays black.
float3 grain(float3 c, float2 at) {
    float top = max(c.r, max(c.g, c.b));
    float n = frac(52.9829189 * frac(dot(floor(at), float2(.06711056, .00583715)))) - .5;
    return max(c + n / 255 * min(1, top * 500), 0);
}

struct Corner { float2 at : POSITION; float2 on : TEXCOORD0; float2 here : TEXCOORD1; };
struct Dot { float4 at : SV_POSITION; float2 on : TEXCOORD0; float2 here : TEXCOORD1; };

Dot corner(Corner c) {
    Dot d;
    d.at = float4(c.at.x / screen.x * 2 - 1, 1 - c.at.y / screen.y * 2, 0, 1);
    d.on = c.on;
    d.here = c.here;
    return d;
}

float4 pic(Dot d) : SV_TARGET {
    float4 p = picture.Sample(smooth, d.on);
    if (shape.x > .5) p.a = max(p.r, p.g);      // it's all light, so that's all the cover there is
    float3 c = p.rgb / max(p.a, 1e-4);
    c = saturate(float3(dot(c, red.rgb), dot(c, green.rgb), dot(c, blue.rgb)));
    float a = p.a * ink.a;
    return float4(min(grain(c * a * screen.z, d.at.xy), max(a, 1e-6)), a);
}

// Words keep their own colours if they have any, as some little pictures among them do.
float4 words(Dot d) : SV_TARGET {
    float4 p = picture.Sample(smooth, d.on);
    return float4(p.rgb * ink.rgb * ink.a * screen.z, p.a * ink.a);
}

float4 plain(Dot d) : SV_TARGET {
    float far;
    if (lamp.w > 2.5) {
        return float4(ink.rgb * screen.z, 1) * lerp(shape.z, shape.w, saturate(d.here.y / shape.y * .5 + .5)) * ink.a;
    } else if (lamp.w > 1.5) {
        float a = saturate(.5 - (length(d.here) - shape.x) * screen.w) * saturate(.5 + (length(d.here - lamp.xy) - lamp.z) * screen.w) * ink.a;
        return float4(ink.rgb * a * screen.z, a);
    } else if (lamp.w > .5) {
        // Not quite how far away the edge of an oval is, but close enough near to it.
        float f = length(d.here / shape.xy);
        far = shape.x == shape.y ? length(d.here) - shape.x : f * (f - 1) / max(length(d.here / (shape.xy * shape.xy)), 1e-6);
        if (shape.w > 0) far = abs(far) - shape.w / 2;
        float a = saturate(.5 - far * screen.w) * ink.a;
        return float4(ink.rgb * a * screen.z, a);
    } else {
        float2 q = abs(d.here) - shape.xy + shape.z;
        far = length(max(q, 0)) + min(max(q.x, q.y), 0) - shape.z;
    }
    if (shape.w > 0) far = abs(far + shape.w / 2) - shape.w / 2;
    float a = saturate(.5 - far * screen.w) * ink.a;
    return float4(ink.rgb * a * screen.z, a);
}

// Each picture of trees has moonlight in red, light from the left in green, light from the right in blue, and where the trees are.
float4 moon(Dot d) : SV_TARGET {
    float4 t = picture.Sample(smooth, d.on);
    return float4(min(grain(min(t.r * ink.rgb, t.a) * screen.z, d.at.xy), t.a), t.a);
}

float4 shine(Dot d) : SV_TARGET {
    float2 to = d.here - lamp.xy;
    float side = saturate(to.x / 32 + .5);
    to.y /= 1.5;
    float q = dot(to, to);
    if (q > 24964) discard;
    float4 t = picture.Sample(smooth, d.on);
    float far = saturate((sqrt(q) / 158 - .55) / .45);
    float3 lit = lerp(t.b, t.g, side) * ink.rgb * lamp.z * pow(1 + q / 2116, -.909) * (1 - far * far * (3 - 2 * far));
    return float4(grain(min(lit, t.a) * screen.z, d.at.xy + 31), 0);
}

// A picture of nothing but light, which is added to whatever's there. It was squeezed to keep more of what's dark than of what's
// bright, so that comes undone first.
float4 glow(Dot d) : SV_TARGET {
    return float4(grain(ink.rgb * pow(picture.Sample(smooth, d.on).r, 1.6667) * ink.a * screen.z, d.at.xy), 0);
}

// A line: how far across it this is comes with it.
float4 thread(Dot d) : SV_TARGET {
    float a = saturate(.5 + (shape.x - abs(d.here.x)) * screen.w) * ink.a;
    return float4(ink.rgb * a * screen.z, a);
}

// The rest take a sheet that's already been drawn on. [red] says where each unit of the stage is on it.
float4 sheet(float2 q) { return picture.SampleLevel(smooth, q * red.xy + red.zw, 0); }

float4 bend(Dot d) : SV_TARGET {
    float2 e = d.here - lamp.xy;
    float r = dot(e, e);
    if (r < 13271) discard;
    return sheet(lamp.xy + e * (1 - lamp.z / r)) * smoothstep(13271, 15552, r);
}

float4 ripple(Dot d) : SV_TARGET {
    float2 o = 0;
    for (int i = 0; i < (int)lamp.x; i++) {
        float2 e = d.here - rings[i].xy;
        float l = length(e) + 1, t = rings[i].z, f = t * 88 - 28, w = (l - f) / 40;
        if (abs(w) < 3) o += e / l * 9 * rings[i].w * exp(-w * w) * sin((l - f) * .136) * (1 - t / 4.5);
    }
    return sheet(d.here + o);
}

// Worked out in the phone's units, where the horizon's at 268.
float4 swell(Dot d) : SV_TARGET {
    float2 q = d.here / 1.25 - float2(0, 50);
    if (q.y < 272) discard;
    float t = lamp.x, a = (q.y - 268) / 132;
    float x = sin(q.y * .55 / (.5 + a) + t * 1.5) * (1.2 + 6 * a) + sin(q.y * .21 + q.x * .012 - t * .9) * (1 + 5 * a) + sin(q.x * .05 + q.y * .8 - t * 2.1) * 1.6 * a;
    float gap = .5 + .5 * sin(q.y * 1.1 / (.55 + a) + 2 * sin(q.x * .021 + t * .6) + 2 * sin(q.y * .13 + t * .5) - t * 1.1);
    // With nobody there the sea goes calm, instead of stopping part-way through a wave.
    x *= lerp(.12, 1, lamp.w);
    gap = lerp(.62, gap, lamp.w);
    float y = lamp.y / 1.25 - 50 - (q.y - 284) * .92 + 2.5 * sin(q.x * .07 + t) * lamp.w;
    return sheet((float2(q.x + x, y) + float2(0, 50)) * 1.25) * lamp.z * (.22 + .78 * gap * gap) * saturate((q.y - 272) / 10);
}

float rnd(float2 p) { return frac(sin(dot(p, float2(12.9898, 78.233))) * 43758.5453); }
float4 dust(Dot d) : SV_TARGET {
    float2 g = floor(d.here * 1.7);
    float e = saturate(lamp.x * 1.5 - rnd(g) * .5 - .02);
    float2 o = float2(30 * (rnd(g + 7) - .3), -40 * rnd(g + 3)) * e * e;
    return sheet(d.here - o) * (1 - smoothstep(.35, 1, e));
}

// The gas round the black hole, which really does go round, faster the nearer it is. [picture] is how bright the disc is at each
// point: seen directly, seen round the back, and again after that. [where] is which part of the disc each point sees. [gas] is the
// disc from above, unrolled, at four sizes. This follows Fx.kt in the phone's version, which says more about it.
float2 one(float a, float v, float top, float n) { return gas.SampleLevel(around, float2(a, (top + saturate(v) * n) / 992), 0).rg * 1.5; }
float2 streak(float a, float v, float l) {
    static const float tops[4] = {4, 524, 788, 924}, sizes[4] = {512, 256, 128, 64};
    int i = (int)(l + .5);
    return one(a, v, tops[i], sizes[i]);
}
// It's in rings, each turning for ever at a speed of its own and fading into the next. They all go round a whole number of times in
// 1152 seconds, so starting again is no different from carrying on.
float streaks(float2 c, float2 e) {
    float r = length(c) + .001, angle = atan2(c.y, c.x) / 6.2831853, v = (r - 5.7) / 9.8;
    float dr = abs(dot(c, e)) / r, da = abs(e.x * c.y - e.y * c.x) / (r * r) * 325.95, sum = 0, n = 0, mid = 0;
    float l = clamp(log2(max(max(dr * 52.2, da * .5), 1)), 0, 3), low = min(floor(l), 2);
    for (int i = 0; i < 2; i++) {
        float x = saturate(v) * 16 + i * .5, j = floor(x), k = cos(3.14159265 * (x - j - .5));
        k *= k;
        float turns = floor(.05 * pow(abs(5.7 / (5.7 + 9.8 * (j + .5 - i * .5) / 16)), 1.5) * 1152 + .5);
        float a = angle - frac(lamp.x / 1152 * turns) - frac((j * 2 + i) * .381966);
        float2 z = lerp(streak(a, v, low), streak(a, v, low + 1), l - low);
        sum += (z.y - z.x) * k;
        n += k * k;
        mid = z.x;
    }
    return pow(max(mid + sum / sqrt(n), 0), 3.1) * 3.4;
}
float4 hole(Dot d) : SV_TARGET {
    float3 lit = picture.SampleLevel(smooth, d.on, 0).rgb;
    // Where the next point down sees, for how finely the streaks can be drawn. This has to be worked out for every point.
    float4 a = where.SampleLevel(smooth, d.on, 0), b = where.SampleLevel(smooth, d.on + float2(0, shape.x), 0) - a;
    if (lit.r + lit.g + lit.b < .01) discard;
    lit = pow(lit, 2.5) * 9;
    float sum = 0, hot = 0, through = 1;
    if (lit.r > .0005) {
        float g = streaks(a.xy, b.xy), e = g * lit.r, r = length(a.xy);
        sum = e;
        hot = max(0, e - .8) * .55;
        through = 1 - saturate(g * (1 - exp(-max(r - 5.7, 0) * 1.5)) * pow(saturate(1 - (r - 5.7) / 9.8), 1.5) * 2.4) * .92;
    }
    if (lit.g > .0005) {
        float e = streaks(a.zw, b.zw) * lit.g * through;
        sum += e;
        hot += max(0, e - .8) * .55;
    }
    sum += .617 * lit.b * through;
    float2 o = saturate((pow(float2(sum * .62 / (1 + sum * .62), hot * .34 / (1 + hot * .34)), .5263) - .045) / .955);
    float3 c = grain(saturate((red.rgb * o.x + green.rgb * o.y) * ink.a) * screen.z, d.at.xy);
    return float4(c, min(max(max(o.x, o.y) * ink.a, max(c.r, max(c.g, c.b))), 1));
}
