package app.vigil

import android.content.res.AssetManager
import android.graphics.BlendMode
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.os.Handler
import android.os.Looper
import java.util.concurrent.Executors
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.sin
import kotlin.random.Random

/** The moths, the pond and the storm: everything about them that has to be drawn, but not where any of them are. */
class Wild(private val assets: AssetManager, private val ready: () -> Unit) {
    private val main = Handler(Looper.getMainLooper()); private val loaded = mutableMapOf<String, Fine>(); private var wanted = setOf<String>(); private val coming = mutableSetOf<String>()
    private val box = RectF(); private val black = Paint(Paint.FILTER_BITMAP_FLAG).apply { colorFilter = ColorMatrixColorFilter(floatArrayOf(0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 1f, 0f)) }

    /** Loads what this scene and these creatures need, in the background, and lets go of the rest. */
    fun keep(world: World, kinds: Set<Kind>, sky: Set<String>) {
        val need = mutableSetOf<String>()
        when (world) {
            World.MOTHS -> for (k in kinds) { need += "moth/${k.id}_wing"; need += "moth/${k.id}_body" }
            World.GREAT -> need += listOf("moth/great_wing", "moth/great_body", "moth/eyef", "moth/eyeh")
            World.KOI -> { for (k in kinds) need += "pond/koi_${k.id}"; need += listOf("pond/pad0", "pond/pad1", "pond/pad2", "pond/lily") }
            World.MARKS -> for (k in kinds) need += "pond/mark_${k.id}"
            else -> Unit
        }
        need += sky
        wanted = need; loaded.keys.retainAll(need)
        for (n in need) if (n !in loaded && coming.add(n)) loader.execute { val b = runCatching { Fine(assets, "$n.webp", n.startsWith("storm")) }.getOrNull(); main.post { coming -= n; if (b != null && n in wanted) { loaded[n] = b; ready() } } }
    }
    /** Pixels to a unit. */
    var K = 1f
    private fun get(n: String, units: Float) = loaded[n]?.at(units * K)
    fun has(n: String) = n in loaded
    fun ready(world: World, k: Kind) = when (world) { World.MOTHS -> has("moth/${k.id}_wing") && has("moth/${k.id}_body"); World.GREAT -> has("moth/great_wing"); World.KOI -> has("pond/koi_${k.id}"); World.MARKS -> has("pond/mark_${k.id}"); else -> true }

    // Moths

    /** One moth from above, facing up, with its middle where the canvas is. A hundred to each wing. */
    fun moth(c: Canvas, k: Kind, open: Float, z: Float, paint: Paint) {
        val w = get("moth/${k.id}_wing", 116 * z) ?: return; val b = get("moth/${k.id}_body", 62 * z) ?: return
        for (s in SIDES) { c.save(); c.scale(s * open, 1f); box.set(-3f, -86f, 113f, 106f); c.drawBitmap(w, null, box, paint); c.restore() }
        box.set(-31f, -44f, 31f, 61.8f); c.drawBitmap(b, null, box, paint)
    }

    /** The great moth itself, with the same scale. */
    fun great(c: Canvas, breath: Float, z: Float, wings: Paint, body: Paint) {
        val w = get("moth/great_wing", 116 * z) ?: return; val b = get("moth/great_body", 62 * z) ?: return
        for (s in SIDES) { c.save(); c.scale(s * breath, 1f); box.set(-3f, -86f, 113f, 106f); c.drawBitmap(w, null, box, wings); c.restore() }
        box.set(-31f, -44f, 31f, 61.8f); c.drawBitmap(b, null, box, body)
    }

    /** An eye on its wing, lit up. [seen] is 0 while it's asleep. */
    fun eye(c: Canvas, slot: Int, x: Float, y: Float, z: Float, lookX: Float, lookY: Float, shut: Float, paint: Paint, level: Float, glint: Int) {
        val b = get(if (slot < 2) "moth/eyef" else "moth/eyeh", .28f * z) ?: return; val h = .14f * z; c.save(); c.translate(x, y); c.scale(if (slot % 2 == 0) -1f else 1f, 1f); box.set(-h, -h, h, h); c.drawBitmap(b, null, box, paint); c.restore()
        val r = z * .0212f; val a = paint.alpha; dot.color = Color.BLACK; dot.alpha = a; val px = x + lookX * r * .55f; val py = y + lookY * r * .45f; c.drawCircle(px, py, r * (1.05f - .25f * shut), dot)
        dot.color = glint; dot.alpha = (a * level * (1 - shut)).toInt(); c.drawCircle(x - r * .62f, y - r * .66f, r * .19f, dot); dot.alpha = (a * level * .35f * (1 - shut)).toInt(); c.drawCircle(x + r * .5f, y + r * .62f, r * .10f, dot)
    }
    private val dot = Paint(Paint.ANTI_ALIAS_FLAG)

    // The pond

    private val points = FloatArray((ALONG + 1) * (ACROSS + 1) * 2)
    /** Bends the straight picture of a koi along its spine. It points along [heading] and is [long] from its nose to the end of its tail. */
    fun koi(c: Canvas, k: Kind, marks: Boolean, x: Float, y: Float, heading: Float, long: Float, curve: Float, sway: Float, much: Float, paint: Paint) {
        val b = loaded["pond/${if (marks) "mark" else "koi"}_${k.id}"] ?: return; val step = long / ALONG; val tall = long * b.shape
        var px = x + cos(heading) * long * .34f; var py = y + sin(heading) * long * .34f
        for (i in 0..ALONG) {
            val d = i / ALONG.toFloat(); val a = heading - curve * d + much * (.10f + 1.15f * d * d) * sin(sway - d * 4.6f) * if (d < .12f) .7f else 1f; val column = ALONG - i
            for (r in 0..ACROSS) { val v = (r / ACROSS.toFloat() - .5f) * tall; val n = (r * (ALONG + 1) + column) * 2; points[n] = px - sin(a) * v; points[n + 1] = py + cos(a) * v }
            px -= cos(a) * step; py -= sin(a) * step
        }
        c.drawBitmapMesh(b.at(long * K), ALONG, ACROSS, points, 0, null, 0, paint)
    }

    /** What floats on top. [push] says how far the ripples move something. */
    fun pads(c: Canvas, wide: Float, t: Float, dx: Float, dy: Float, paint: Paint, flower: Paint, push: (Float, Float) -> Pair<Float, Float>) {
        for ((i, p) in PADS.withIndex()) {
            val b = get("pond/pad${p[4].toInt()}", p[2] * 2) ?: continue; val x0 = if (p[0] < 440) p[0] else wide - 880 + p[0]; val w = push(x0, p[1]); val r = p[2]
            c.save(); c.translate(x0 + 7 * sin(t / 23 + i * 2) + w.first + dx * (.35f + .1f * (i % 3)), p[1] + 5 * cos(t / 31 + i * 3) + w.second + dy * .4f); c.rotate(p[3] * 57.3f + 6 * sin(t / 27 + i)); box.set(-r, -r, r, r); c.drawBitmap(b, null, box, black); c.drawBitmap(b, null, box, paint); c.restore()
        }
        get("pond/lily", 72f)?.let { val w = push(96f, 86f); c.save(); c.translate(96 + 6 * sin(t / 26) + w.first + dx * .45f, 86 + 5 * cos(t / 34) + w.second + dy * .4f); c.rotate(11 * sin(t / 40)); box.set(-36f, -36f, 36f, 36f); c.drawBitmap(it, null, box, black); c.drawBitmap(it, null, box, flower); c.restore() }
    }

    // The storm

    private val flash = Paint(Paint.FILTER_BITMAP_FLAG).apply { blendMode = BlendMode.PLUS }; private val tint = ColorMatrix(); private var tinted = 0; private val bolt = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE; strokeJoin = Paint.Join.ROUND }; private val path = Path()
    /** Lights up the clouds from inside, with whatever's in them at [x]. */
    fun storm(c: Canvas, name: String, x: Float, ink: Int, power: Float) {
        val b = loaded[name]?.at(1e6f) ?: return; if (power < .01f) return
        if (tinted != ink) { tinted = ink; tint.setScale(lerp(Color.red(ink) / 255f, 1f, .10f), lerp(Color.green(ink) / 255f, 1f, .10f), lerp(Color.blue(ink) / 255f, 1f, .10f), 1f); flash.colorFilter = ColorMatrixColorFilter(tint) }
        flash.alpha = (power.coerceAtMost(1f) * 255).toInt(); box.set(x - 710, 0f, x + 690, TALL); c.drawBitmap(b, null, box, flash)
    }
    /** A crooked line from the clouds to the water, with a few that don't get there. */
    fun bolt(c: Canvas, x: Float, seed: Int, ink: Int, a: Float) {
        if (a < .02f) return; val r = Random(seed)
        fun go(x0: Float, y0: Float, to: Float, w: Float, lean: Float, much: Float, kids: Boolean) {
            path.rewind(); path.moveTo(x0, y0); var px = x0; var py = y0; val more = mutableListOf<FloatArray>()
            while (py < to) { val s = 4 + 8 * r.nextFloat(); py += s; px += (r.nextFloat() - .5f) * 15 + lean * s; path.lineTo(px, py); if (kids && r.nextFloat() < .15f) more += floatArrayOf(px, py, py + 24 + 60 * r.nextFloat(), (r.nextFloat() - .5f) * 2.2f) }
            bolt.color = ink; bolt.alpha = (a * much * 255).toInt(); bolt.strokeWidth = w; c.drawPath(path, bolt); for (k in more) go(k[0], k[1], minOf(k[2], 268f), .6f, k[3], much * .5f, false)
        }
        go(x, 56f, 268f, 1.4f, 0f, 1f, true)
    }

    companion object {
        private val loader = Executors.newSingleThreadExecutor { Thread(it, "wild").apply { priority = Thread.MIN_PRIORITY + 1; isDaemon = true } }
        private val SIDES = floatArrayOf(-1f, 1f); private const val ALONG = 40; private const val ACROSS = 4
        /** Where they are, how big, which way round, and which picture. Those on the right are measured from the right. */
        private val PADS = listOf(floatArrayOf(62f, 52f, 88f, .4f, 0f), floatArrayOf(176f, 8f, 58f, 2.1f, 1f), floatArrayOf(18f, 344f, 78f, 4.2f, 2f), floatArrayOf(122f, 398f, 52f, 1.1f, 0f), floatArrayOf(838f, 338f, 100f, 3f, 1f), floatArrayOf(728f, 398f, 58f, 5.2f, 2f), floatArrayOf(806f, 26f, 66f, .9f, 0f), floatArrayOf(700f, -8f, 44f, 3.6f, 1f))
        /** Where the great moth's eyes are on its wings, from its middle, when it's one unit big. */
        val EYES = listOf(-.44f to -.142f, .44f to -.142f, -.388f to .192f, .388f to .192f)

        /** How brightly a flash shows, [t] seconds after it began: two soft swells and a slow fade, never a strobe. */
        fun glow(t: Float) = when {
            t < 0 -> 0f
            t < .16f -> ease(t / .16f) * .62f
            t < .42f -> lerp(.62f, .36f, ease((t - .16f) / .26f))
            t < .68f -> lerp(.36f, 1f, ease((t - .42f) / .26f))
            else -> exp(-(t - .68f) * .85f)
        }
        private fun ease(v: Float) = unit(v).let { it * it * (3 - 2 * it) }
        /** How long until there's nothing left of a flash. */
        const val DARK = 6.2f
    }
}
