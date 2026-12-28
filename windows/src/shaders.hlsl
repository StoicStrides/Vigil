// Everything on the screen is one of four things: a picture, a plain shape, a row of trees, or light falling on them.

cbuffer Now : register(b0) {
    float4 red, green, blue;    // how a picture's colours become the screen's
    float4 ink;                 // a shape's colour, or the moon's, or a lamp's, and how solid
    float4 shape;               // half its size across and down, how round its corners are, how thick its line is
    float4 screen;              // the screen's size, how bright everything is, and how many dots there are to a unit
    float4 lamp;                // where it is, how strong, and whether a shape is an oval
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
    if (lamp.w > .5) {
        far = (length(d.here / shape.xy) - 1) * min(shape.x, shape.y);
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
