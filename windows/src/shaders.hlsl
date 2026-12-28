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
SamplerState smooth : register(s0);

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
    return float4(c * a * screen.z, a);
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
    return float4(min(t.r * ink.rgb, t.a) * screen.z, t.a);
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
    return float4(min(lit, t.a) * screen.z, 0);
}

// A picture of nothing but light, which is added to whatever's there.
float4 glow(Dot d) : SV_TARGET {
    return float4(ink.rgb * picture.Sample(smooth, d.on).r * ink.a * screen.z, 0);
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
    float y = lamp.y / 1.25 - 50 - (q.y - 284) * .92 + 2.5 * sin(q.x * .07 + t);
    return sheet((float2(q.x + x, y) + float2(0, 50)) * 1.25) * lamp.z * (.22 + .78 * gap * gap) * saturate((q.y - 272) / 10);
}

float rnd(float2 p) { return frac(sin(dot(p, float2(12.9898, 78.233))) * 43758.5453); }
float4 dust(Dot d) : SV_TARGET {
    float2 g = floor(d.here * 1.7);
    float e = saturate(lamp.x * 1.5 - rnd(g) * .5 - .02);
    float2 o = float2(30 * (rnd(g + 7) - .3), -40 * rnd(g + 3)) * e * e;
    return sheet(d.here - o) * (1 - smoothstep(.35, 1, e));
}
