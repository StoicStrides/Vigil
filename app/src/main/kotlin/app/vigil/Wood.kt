package app.vigil

import android.content.res.AssetManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.BitmapShader
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.RenderNode
import android.graphics.RuntimeShader
import android.graphics.Shader
import android.os.Handler
import android.os.Looper
import kotlin.concurrent.thread

/**
 * A wall of trees by moonlight, in three rows so that things can walk between them. Anything with eyes lights the bark
 * on either side of it.
 *
 * Each row was painted beforehand under the moon, with a light to its left, and with a light to its right. The phone only
 * has to mix them. It keeps what it mixed, and does it again only when somebody has moved far enough for it to show.
 */
class Wood(private val assets: AssetManager, private val ready: () -> Unit) {
    private var rows: List<Bitmap> = emptyList()
    private var wanted = false; private var coming = false
    private val main = Handler(Looper.getMainLooper())
    private val shaders = List(3) { RuntimeShader(MIX) }; private val paint = Paint()
    private val nodes = List(3) { RenderNode("trees $it").apply { setUseCompositingLayer(true, null) } }; private val made = Array(3) { IntArray(KEY) { -1 } }; private val key = IntArray(KEY)

    // Who's giving off light: where, how much on each row, and what colour.
    private var n = 0; private val x = FloatArray(MOST); private val y = FloatArray(MOST); private val power = Array(3) { FloatArray(MOST) }; private val tint = IntArray(MOST)
    private val at = FloatArray(MOST * 3); private val hue = FloatArray(MOST * 3)
    private var far = false; private var near = false; private var moon = 0f; private var sky = 0

    val here get() = rows.isNotEmpty()

    fun keep(on: Boolean) {
        wanted = on
        if (!on) { if (here) { rows = emptyList(); nodes.forEach { it.discardDisplayList() }; made.forEach { it.fill(-1) } }; return }
        if (here || coming) return
        coming = true
        thread(name = "trees") { val r = ROWS.map(::load); main.post { coming = false; if (wanted) { rows = r; ready() } } }
    }

    /** Four grey pictures become one: moonlight, light from the left, light from the right, and where the trees are. */
    private fun load(row: String): Bitmap {
        fun grey(what: String) = assets.open("forest/${row}_$what.webp").use { BitmapFactory.decodeStream(it)!! }
        val moon = grey("moon"); val left = grey("left"); val right = grey("right"); val cover = if (row == ROWS[0]) null else grey("cover"); val w = moon.width; val lines = 16
        val out = Bitmap.createBitmap(w, moon.height, Bitmap.Config.ARGB_8888); val a = IntArray(w * lines); val b = IntArray(w * lines); val c = IntArray(w * lines); val d = IntArray(w * lines) { 255 }
        for (top in 0 until moon.height step lines) {
            val h = minOf(lines, moon.height - top); moon.getPixels(a, 0, w, 0, top, w, h); left.getPixels(b, 0, w, 0, top, w, h); right.getPixels(c, 0, w, 0, top, w, h); cover?.getPixels(d, 0, w, 0, top, w, h)
            for (i in 0 until w * h) a[i] = (d[i] and 255 shl 24) or (a[i] and 255 shl 16) or (b[i] and 255 shl 8) or (c[i] and 255)
            out.setPixels(a, 0, w, 0, top, w, h)
        }
        listOf(moon, left, right, cover).forEach { it?.recycle() }
        return out.copy(Bitmap.Config.HARDWARE, false).also { out.recycle() }
    }

    /** Starts again with nobody there. [far] and [near] are whether anyone's behind the middle row, or the front one. */
    fun begin(moon: Float, sky: Int, far: Boolean, near: Boolean) { n = 0; this.moon = moon; this.sky = sky; this.far = far; this.near = near }

    fun add(px: Float, py: Float, colour: Int, strength: Float, behind: Boolean) {
        if (n == MOST || strength < .01f) return
        x[n] = px; y[n] = py; tint[n] = colour
        // Hardly any falls on what's behind it, or there'd seem to be nobody there.
        power[0][n] = strength * if (behind) .62f else .34f; power[1][n] = strength * .8f; power[2][n] = strength * if (behind) .6f else 1f; n++
    }

    /** Draws what's behind the far ones (0), what's between them and the near ones (1), or what's in front of everybody (2). Rows with nobody between them go together. */
    fun draw(c: Canvas, part: Int, K: Float, wide: Float, shift: Float) {
        if (!here || !c.isHardwareAccelerated) return
        val first = when (part) { 0 -> 0; 1 -> if (far) 1 else 3; else -> if (near) 2 else 3 }; val last = when (part) { 0 -> if (far) 0 else if (near) 1 else 2; 1 -> if (near) 1 else 2; else -> 2 }
        if (first > last) return
        val node = nodes[part]; val w = (wide * K + .5f).toInt(); val h = (TALL * K + .5f).toInt(); var i = 0; grain = K
        key[i++] = first * 4 + last; key[i++] = w; key[i++] = h; key[i++] = (moon * 250).toInt(); key[i++] = sky; key[i++] = (shift * 8).toInt(); key[i++] = n
        for (q in 0 until n) { key[i++] = (x[q] * 1.25f).toInt() * 4096 + (y[q] * .8f).toInt(); key[i++] = (power[2][q] * 90).toInt(); key[i++] = tint[q] }
        while (i < KEY) key[i++] = 0
        if (!node.hasDisplayList() || !key.contentEquals(made[part])) {
            key.copyInto(made[part]); node.setPosition(0, 0, w, h); val r = node.beginRecording(w, h); r.scale(K, K)
            for (row in first..last) mix(r, row, wide, shift)
            node.endRecording()
        }
        c.save(); c.scale(1 / K, 1 / K); c.drawRenderNode(node); c.restore()
    }

    private val place = Matrix(); private var grain = 1f
    private fun mix(c: Canvas, row: Int, wide: Float, shift: Float) {
        val s = shaders[row]; val b = rows[row]; place.setScale(TALL / b.height, TALL / b.height); place.postTranslate(wide / 2 - MIDDLE + shift, 0f)
        s.setInputShader("tree", BitmapShader(b, Shader.TileMode.CLAMP, Shader.TileMode.CLAMP).apply { setLocalMatrix(place); filterMode = BitmapShader.FILTER_MODE_LINEAR })
        for (q in 0 until n) { at[q * 3] = x[q]; at[q * 3 + 1] = y[q]; at[q * 3 + 2] = power[row][q]; hue[q * 3] = Color.red(tint[q]) / 255f; hue[q * 3 + 1] = Color.green(tint[q]) / 255f; hue[q * 3 + 2] = Color.blue(tint[q]) / 255f }
        s.setFloatUniform("moon", Color.red(sky) / 255f * moon, Color.green(sky) / 255f * moon, Color.blue(sky) / 255f * moon); s.setFloatUniform("at", at); s.setFloatUniform("tint", hue); s.setIntUniform("n", n); s.setFloatUniform("grain", grain)
        paint.shader = s; c.drawRect(0f, 0f, wide, TALL, paint)
    }

    companion object {
        /** How far the trees can go each way before you'd see where they end. */
        fun room(wide: Float) = (MIDDLE - wide / 2 - 1).coerceIn(0f, 30f)
        const val MOST = 8; private const val KEY = 7 + MOST * 3; private const val MIDDLE = 480f
        private val ROWS = listOf("back", "mid", "front")
        private const val MIX = """
            uniform shader tree; uniform float3 moon; uniform float3 at[8]; uniform float3 tint[8]; uniform int n; uniform float grain;
            half4 main(float2 p) {
                half4 t = tree.eval(p); if (t.a < .004) return half4(0);
                float3 lit = float(t.r) * moon;
                for (int i = 0; i < 8; i++) {
                    if (i >= n) break;
                    float2 d = p - at[i].xy; float side = clamp(d.x / 32 + .5, 0, 1); d.y /= 1.5; float q = dot(d, d);
                    if (q < 24964) { float far = clamp((sqrt(q) / 158 - .55) / .45, 0, 1); lit += mix(float(t.b), float(t.g), side) * tint[i] * at[i].z * pow(1 + q / 2116, -.909) * (1 - far * far * (3 - 2 * far)); }
                }
                float n = fract(52.9829189 * fract(dot(floor(p * grain), float2(.06711056, .00583715)))) - .5; float top = max(lit.r, max(lit.g, lit.b)); if (top > 0) lit = max(lit + n / 255 * min(1, top * 500), 0);
                return half4(half3(min(lit, float3(t.a))), t.a);
            }"""
    }
}
