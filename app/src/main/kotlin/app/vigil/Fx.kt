package app.vigil

import android.graphics.Canvas
import android.graphics.RenderEffect
import android.graphics.RenderNode
import android.graphics.RuntimeShader
import android.graphics.Bitmap
import android.graphics.BitmapShader
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Shader

/** A sheet to draw on that the graphics chip then bends, for the things that ordinary drawing can't do. */
class Sheet(name: String, code: String) {
    private val node = RenderNode(name); val shader = RuntimeShader(code)
    /** Draws whatever [fill] does, in the scene's own units, and puts it through the shader on its way to [c], which has to be in the same units. */
    fun draw(c: Canvas, K: Float, wide: Float, fill: (Canvas) -> Unit) {
        if (!c.isHardwareAccelerated) { fill(c); return }
        val w = (wide * K + .5f).toInt(); val h = (TALL * K + .5f).toInt(); node.setPosition(0, 0, w, h)
        val r = node.beginRecording(w, h); r.scale(K, K); fill(r); node.endRecording()
        shader.setFloatUniform("K", K); node.setRenderEffect(RenderEffect.createRuntimeShaderEffect(shader, "img"))
        c.save(); c.scale(1 / K, 1 / K); c.drawRenderNode(node); c.restore()
    }
    fun forget() = node.discardDisplayList()
}

/**
 * Draws pictures that are hardly there. A screen only has 256 steps from black to white, and in the dark each one is
 * easy to see, so anything fading would show up as patches with hard edges. This works the light out exactly, then
 * settles each point up or down at random by less than a step, which the eye takes as smooth. Black stays black.
 */
class Soft {
    private val shader = RuntimeShader(Fx.SOFT); private val paint = Paint(); private val place = Matrix()
    private val made = mutableMapOf<Bitmap, BitmapShader>(); private var turn = 0
    /** For anything that adds its light to what's there already. */
    private val plus = Paint().apply { blendMode = android.graphics.BlendMode.PLUS }

    fun next() { turn = (turn + 1) % 61 }
    /** [rows] is how the picture's red, green and blue become the screen's. [curve] undoes how the picture was squeezed to keep more of what's dark. */
    fun draw(c: Canvas, b: Bitmap, box: RectF, rows: FloatArray, alpha: Float, scale: Float, curve: Float = 1f, add: Boolean = false) {
        if (alpha < .0015f) return; if (made.size > 12) made.clear()
        val s = made.getOrPut(b) { BitmapShader(b, Shader.TileMode.CLAMP, Shader.TileMode.CLAMP).apply { filterMode = BitmapShader.FILTER_MODE_LINEAR } }
        place.setScale(box.width() / b.width, box.height() / b.height); place.postTranslate(box.left, box.top); s.setLocalMatrix(place)
        shader.setInputShader("img", s); shader.setFloatUniform("r", rows[0], rows[1], rows[2]); shader.setFloatUniform("g", rows[3], rows[4], rows[5]); shader.setFloatUniform("b", rows[6], rows[7], rows[8])
        shader.setFloatUniform("alpha", alpha); shader.setFloatUniform("scale", scale); shader.setFloatUniform("turn", turn * 5.588238f); shader.setFloatUniform("curve", curve); shader.setIntUniform("mono", if (b.config == Bitmap.Config.ALPHA_8) 1 else 0)
        val p = if (add) plus else paint; p.shader = shader; c.drawRect(box, p)
    }
    fun forget() = made.clear()
}

object Fx {
    /** How strongly the black hole bends light, as the square of the ring that it would bend a star into. */
    const val PULL = 11000f

    /**
     * What gravity does to anything seen past the black hole. Light that arrives at one place on the screen set out from
     * another, nearer the middle, and close in it comes from the far side, so everything's seen twice.
     */
    const val BEND = """
        uniform shader img; uniform float K; uniform float2 hole; uniform float much;
        half4 main(float2 p) {
            float2 d = p / K - hole; float r = dot(d, d); if (r < 9216) return half4(0);
            float k = 1 - much / r; half4 c = img.eval((hole + d * k) * K);
            return c * smoothstep(9216, 10800, r);
        }"""

    /** Rings spreading on the surface of a pond, which move whatever's seen in it. Each is where, when it began, and how strong. */
    const val RIPPLE = """
        uniform shader img; uniform float K; uniform float4 ring[6]; uniform int n;
        half4 main(float2 p) {
            float2 q = p / K; float2 o = float2(0);
            for (int i = 0; i < 6; i++) { if (i >= n) break;
                float2 e = q - ring[i].xy; float d = length(e) + 1; float t = ring[i].z; float f = t * 74 - 24; float w = (d - f) / 34;
                if (abs(w) < 3) o += e / d * 7.5 * ring[i].w * exp(-w * w) * sin((d - f) * .16) * (1 - t / 4.5);
            }
            return img.eval((q + o) * K);
        }"""

    /** The time, seen in a rough sea. */
    const val SWELL = """
        uniform shader img; uniform float K; uniform float t; uniform float foot; uniform float much; uniform float alive;
        half4 main(float2 p) {
            float2 q = p / K; if (q.y < 272) return half4(0);
            float d = (q.y - 268) / 132;
            float x = sin(q.y * .55 / (.5 + d) + t * 1.5) * (1.2 + 6 * d) + sin(q.y * .21 + q.x * .012 - t * .9) * (1 + 5 * d) + sin(q.x * .05 + q.y * .8 - t * 2.1) * 1.6 * d;
            x *= mix(.12, 1, alive); float gap = .5 + .5 * sin(q.y * 1.1 / (.55 + d) + 2 * sin(q.x * .021 + t * .6) + 2 * sin(q.y * .13 + t * .5) - t * 1.1);
            gap = mix(.62, gap, alive); // With nobody there the sea goes calm, instead of stopping part-way through a wave.
            float y = foot - (q.y - 284) * .92 + 2.5 * sin(q.x * .07 + t) * alive;
            return img.eval(float2(q.x + x, y) * K) * much * (.22 + .78 * gap * gap) * clamp((q.y - 272) / 10, 0, 1);
        }"""

    /** Numbers turning to dust. [gone] is how much of them has blown away. */
    const val DUST = """
        uniform shader img; uniform float K; uniform float gone;
        float rnd(float2 p) { return fract(sin(dot(p, float2(12.9898, 78.233))) * 43758.5453); }
        half4 main(float2 p) {
            float2 q = p / K; float2 g = floor(q * 1.7); float r = rnd(g); float e = clamp((gone * 1.5 - r * .5 - .02) , 0, 1);
            float2 o = float2(26 * (rnd(g + 7) - .3), -34 * rnd(g + 3)) * e * e;
            return img.eval((q - o) * K) * (1 - smoothstep(.35, 1, e));
        }"""

    /** Noise that's spread as evenly as it can be, for less than one step of brightness. */
    private const val GRAIN = """
        float grain(float2 p, float turn) { return fract(52.9829189 * fract(dot(floor(p) + turn, float2(.06711056, .00583715)))) - .5; }"""

    const val SOFT = GRAIN + """
        uniform shader img; uniform float3 r; uniform float3 g; uniform float3 b; uniform float alpha; uniform float scale; uniform float turn; uniform float curve; uniform int mono;
        half4 main(float2 p) {
            half4 t = img.eval(p); float3 v = mono == 1 ? float3(t.a) : float3(t.rgb); if (curve != 1) v = pow(v, float3(curve));
            float3 o = clamp(float3(dot(r, v), dot(g, v), dot(b, v)) * alpha, 0, 1); float top = max(o.r, max(o.g, o.b));
            if (top > 0) o = max(o + grain(p * scale, turn) / 255 * min(1, top * 500), 0);
            float a = mono == 1 ? max(o.r, max(o.g, o.b)) : float(t.a) * alpha; return half4(half3(min(o, float3(a))), a);
        }"""

    /**
     * The gas round the black hole, which really does go round, faster the nearer it is. [glow] is how bright the disc is
     * at each point of the picture, seen directly, seen round the back, and again after that. [where] is which part of the
     * disc each point sees. [gas] is the disc from above, unrolled, at four sizes.
     *
     * It's in rings, narrow enough not to show, and each turns at a speed of its own for ever, fading into the next. They
     * all go round a whole number of times in [Places.ROUND], so starting again is no different from carrying on. They're
     * mixed so that it's just as bright, and just as streaky, all the way across.
     */
    const val GAS = GRAIN + """
        uniform shader glow; uniform shader where; uniform shader gas; uniform float2 at; uniform float zoom; uniform float K; uniform float t; uniform float alpha; uniform float3 hue; uniform float3 white; uniform float turn;
        const float RINGS = 16; const float ROUND = 1152;
        float2 one(float a, float v, float top, float n) { return float2(gas.eval(float2(fract(a) * 2048, top + clamp(v, 0, 1) * n)).rg) * 1.5; }
        float2 size(float a, float v, float l) { return l < .5 ? one(a, v, 4, 512) : l < 1.5 ? one(a, v, 524, 256) : l < 2.5 ? one(a, v, 788, 128) : one(a, v, 924, 64); }
        float streaks(float2 c, float2 e) {
            float R = length(c) + .001; float ph = atan(c.y, c.x) / 6.2831853; float v = (R - 5.7) / 9.8;
            float dr = abs(dot(c, e)) / R; float da = abs(e.x * c.y - e.y * c.x) / (R * R) * 325.95; float sum = 0; float n = 0; float mid = 0;
            float l = clamp(log2(max(max(dr * 52.2, da * .5), 1)), 0, 3); float lo = min(floor(l), 2);
            for (int i = 0; i < 2; i++) {
                float x = clamp(v, 0, 1) * RINGS + float(i) * .5; float j = floor(x); float k = cos(3.14159265 * (x - j - .5)); k *= k;
                float turns = floor(.05 * pow(5.7 / (5.7 + 9.8 * (j + .5 - float(i) * .5) / RINGS), 1.5) * ROUND + .5);
                float a = ph - fract(t / ROUND * turns) - fract((j * 2 + float(i)) * .381966); float2 z = mix(size(a, v, lo), size(a, v, lo + 1), l - lo);
                sum += (z.y - z.x) * k; n += k * k; mid = z.x;
            }
            return pow(max(mid + sum / sqrt(n), 0), 3.1) * 3.4;
        }
        half4 main(float2 p) {
            float2 q = (p - at) / zoom; float3 lit = float3(glow.eval(q * 4.5).rgb); if (lit.r + lit.g + lit.b < .01) return half4(0);
            lit = pow(lit, float3(2.5)) * 9; float4 a = float4(where.eval(q * 1.5)); float4 b = float4(where.eval((q + float2(0, 1 / (K * zoom))) * 1.5)) - a;
            float sum = 0; float hot = 0; float through = 1;
            if (lit.r > .0005) {
                float g = streaks(a.xy, b.xy); float e = g * lit.r; sum = e; hot = max(0, e - .8) * .55;
                float R = length(a.xy); float f = (1 - exp(-max(R - 5.7, 0) * 1.5)) * pow(clamp(1 - (R - 5.7) / 9.8, 0, 1), 1.5); through = 1 - clamp(g * f * 2.4, 0, 1) * .92;
            }
            if (lit.g > .0005) { float e = streaks(a.zw, b.zw) * lit.g * through; sum += e; hot += max(0, e - .8) * .55; }
            sum += .617 * lit.b * through;
            float2 o = clamp((pow(float2(sum * .62 / (1 + sum * .62), hot * .34 / (1 + hot * .34)), float2(.5263)) - .045) / .955, 0, 1);
            float3 col = clamp((hue * o.x + white * o.y) * alpha, 0, 1); float top = max(col.r, max(col.g, col.b)); if (top > 0) col = max(col + grain(p * K, turn) / 255 * min(1, top * 500), 0);
            float cover = max(max(o.x, o.y) * alpha, max(col.r, max(col.g, col.b))); return half4(half3(col), min(cover, 1));
        }"""
}
