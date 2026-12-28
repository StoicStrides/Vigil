package app.vigil

import android.graphics.Canvas
import android.graphics.RenderEffect
import android.graphics.RenderNode
import android.graphics.RuntimeShader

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
        uniform shader img; uniform float K; uniform float t; uniform float foot; uniform float much;
        half4 main(float2 p) {
            float2 q = p / K; if (q.y < 272) return half4(0);
            float d = (q.y - 268) / 132;
            float x = sin(q.y * .55 / (.5 + d) + t * 1.5) * (1.2 + 6 * d) + sin(q.y * .21 + q.x * .012 - t * .9) * (1 + 5 * d) + sin(q.x * .05 + q.y * .8 - t * 2.1) * 1.6 * d;
            float gap = .5 + .5 * sin(q.y * 1.1 / (.55 + d) + 2 * sin(q.x * .021 + t * .6) + 2 * sin(q.y * .13 + t * .5) - t * 1.1);
            float y = foot - (q.y - 284) * .92 + 2.5 * sin(q.x * .07 + t);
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
}
