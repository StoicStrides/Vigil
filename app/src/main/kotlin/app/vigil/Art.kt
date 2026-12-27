package app.vigil

import android.content.res.AssetManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.os.Handler
import android.os.Looper
import java.util.concurrent.Executors
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.pow
import kotlin.math.sign
import kotlin.math.sin

private fun picture(assets: AssetManager, path: String): Bitmap =
    assets.open(path).use { BitmapFactory.decodeStream(it, null, BitmapFactory.Options().apply { inPreferredConfig = Bitmap.Config.HARDWARE })!! }

/** One moving part of a creature, lit from each direction in turn. */
class Part(val name: String, val x: Float, val y: Float, val w: Float, val h: Float, val lit: List<Bitmap>) {
    val across = max(2, (w / 9).toInt()); val down = max(2, (h / 9).toInt())
    val points = FloatArray((across + 1) * (down + 1) * 2)
}

/**
 * The creatures. tools/art has already worked out every wrinkle and highlight, which takes minutes. All that's left for
 * the phone is to bend the finished pictures as they swim, which costs it next to nothing however detailed they are.
 */
class Art(private val assets: AssetManager, private val ready: () -> Unit) {
    private val list = assets.open("art/parts.txt").bufferedReader().readLines().map { it.split(" ") }
    private val loaded = mutableMapOf<Kind, List<Part>>()
    private val coming = mutableSetOf<Kind>()
    private val to = FloatArray(2)
    private val main = Handler(Looper.getMainLooper())

    fun has(kind: Kind) = kind in loaded

    /** Gets these ready in the background, and forgets any that aren't in the sea. */
    fun keep(kinds: Set<Kind>) {
        loaded.keys.retainAll(kinds)
        for (kind in kinds) if (kind !in loaded && coming.add(kind)) loader.execute {
            val parts = list.filter { it[0] == kind.id }.map { l -> Part(l[1], l[2].toFloat(), l[3].toFloat(), l[4].toFloat(), l[5].toFloat(), List(l[6].toInt()) { picture(assets, "art/${kind.id}_${l[1]}_$it.webp") }) }
            main.post { loaded[kind] = parts; coming -= kind; ready() }
        }
    }

    /**
     * Draws it at the middle of the canvas. [light] is where the light is, in degrees: 0 is ahead of it, 90 is above.
     * [body] fades everything except the anglerfish's lure.
     */
    fun draw(c: Canvas, kind: Kind, t: Float, light: Float, alpha: Float, body: Float, paint: Paint) {
        val turn = light.mod(360f) / 60; val one = turn.toInt() % 6; val between = turn - turn.toInt()
        for (p in loaded[kind] ?: return) {
            val a = alpha * if (p.name == "lure") 1f else body
            if (a < .008f) continue
            var i = 0
            for (r in 0..p.down) for (q in 0..p.across) { bend(kind, p.name, p.x + p.w * q / p.across, p.y + p.h * r / p.down, t); p.points[i++] = to[0]; p.points[i++] = to[1] }
            paint.alpha = (a * 255).toInt()
            c.drawBitmapMesh(p.lit[one % p.lit.size], p.across, p.down, p.points, 0, null, 0, paint)
            // The light is between two of the pictures, so the second is laid over the first by however far it has got.
            if (p.lit.size > 1 && between > .03f) { paint.alpha = (a * between * 255).toInt(); c.drawBitmapMesh(p.lit[(one + 1) % 6], p.across, p.down, p.points, 0, null, 0, paint) }
        }
    }

    private fun turn(x: Float, y: Float, cx: Float, cy: Float, a: Float) { val s = sin(a); val k = cos(a); to[0] = cx + (x - cx) * k - (y - cy) * s; to[1] = cy + (x - cx) * s + (y - cy) * k }

    /** Where a point of the drawing has moved to, [t] seconds in. */
    private fun bend(kind: Kind, part: String, x: Float, y: Float, t: Float) {
        to[0] = x; to[1] = y
        when (kind) {
            Kind.JELLY -> {
                val k = squeeze(t); val sx = (52 - 8 * k) / 50.4f; val sy = (43 + 8 * k) / 44.6f
                if (part == "bell") { to[0] = x * sx * (1 - .07f * k * unit((y + 20) / 30)); to[1] = 5 + (y - 5) * sy }
                else { val v = unit((y + 5) / 118); to[0] = x * lerp(sx * .95f, 1f, v) + sin(t * 1.1f - v * 4 + x * .05f) * v * 9 + sin(t * .6f - v * 2.2f) * v * 6; to[1] = 5 + (y - 5) * (1 + .07f * squeeze(t - .5f)) }
            }
            Kind.MANTA -> {
                val a = unit(abs(y) / 80); val f = sin(t * .95f - a * .5f)
                to[1] = y * (1 + (if (y < 0) .13f else -.18f) * f * a); to[0] = x - a * a * 7 * cos(t * .95f - a * .5f)
                if (x < -46) { val v = (-46 - x) / 96; to[1] += sin(t * .95f - v * 4) * v * 10 }
            }
            Kind.ANGLER -> when (part) {
                "pect" -> { turn(x, y, -4f, 12f, sin(t * 2.2f) * .2f); to[1] = 12 + (to[1] - 12) * (1 + .12f * sin(t * 2.2f + 1)) }
                "lure" -> { val far = unit((x - 24) / 62); to[0] = x + 5 * sin(t * .7f) * far; to[1] = y + 6 * sin(t * 1.1f) * far; if (y > -32) to[0] += sin(t * 1.9f + y * .3f) * (y + 32) * .12f }
                else -> if (x < -58) { val u = (-58 - x) / 40; to[0] = -58 + (x + 58) * (.85f + .15f * cos(t * 1.3f)); to[1] = y * (1 + .05f * sin(t * 1.3f) * u) }
                    else if (x > 20 && y > 9) to[1] = y + 3.5f * sin(t * .55f).coerceAtLeast(-.3f) * unit((x - 20) / 50) * unit((y - 9) / 8)
            }
            Kind.SQUID -> {
                val k = jet(t)
                if (part == "arms") { val v = unit((-24 - x) / 178); to[1] = y * (1 - .4f * k * unit(v * 3)) + sin(t * 1.05f - v * 5.2f) * v * 11 * (1 - .6f * k); to[0] = -24 + (x + 24) * (1 + .07f * k) }
                else { to[1] = y * (1 - .13f * k * unit((x + 4) / 30)); if (x > 54 && abs(y) > 13) to[1] += sign(y) * sin(t * 1.7f + x * .07f) * 5 * unit((abs(y) - 13) / 18) * (1 - .8f * k) }
            }
            Kind.TURTLE -> when (part) {
                "far" -> oar(x, y, 27f, -21f, -1f, t); "near" -> oar(x, y, 23f, 21f, 1f, t)
                "rear1" -> turn(x, y, -36f, -17f, sin(t * 1.15f + 2) * .16f); "rear2" -> turn(x, y, -36f, 19f, -sin(t * 1.15f + 2) * .16f)
                else -> if (x > 44) to[1] = y + 2.4f * sin(t * .4f) * unit((x - 44) / 32)
            }
            Kind.WHALE -> if (part == "fin") turn(x, y, 38f, 18f, sin(t * .5f) * .17f + .08f * sin(t * .5f - 1) * unit((y - 18) / 40))
                else if (x < 10) { val k = (10 - x) / 120; to[1] = y + sin(t * .75f - k * 1.5f) * k.pow(2) * 15 }
        }
    }

    private fun oar(x: Float, y: Float, cx: Float, cy: Float, side: Float, t: Float) { val out = unit((abs(x - cx) + abs(y - cy)) / 80); turn(x, y, cx, cy, side * (sin(t * 1.15f) * .36f + out * .3f * sin(t * 1.15f - 1.1f))) }

    companion object { private val loader = Executors.newSingleThreadExecutor { Thread(it, "art").apply { priority = Thread.MIN_PRIORITY + 1; isDaemon = true } } }
}

/** The clock's numbers, rendered as lit glass by tools/art/digits.py. */
class Numbers(private val assets: AssetManager) {
    private class One(val x: Float, val y: Float, val w: Float, val h: Float, val step: Float, val path: String) { var picture: Bitmap? = null }
    private val all = assets.open("clock/digits.txt").bufferedReader().readLines().map { it.split(" ") }.associate { l -> (l[0].toInt() to l[1][0]) to One(l[2].toFloat(), l[3].toFloat(), l[4].toFloat(), l[5].toFloat(), l[6].toFloat(), "clock/${l[0]}_${if (l[1] == ":") "colon" else l[1]}.webp") }
    private val box = RectF()

    fun step(weight: Int, ch: Char) = (all[weight to ch]?.step ?: .3f) - .02f
    /** [x] is the left of its space and [y] is the line that it stands on. */
    fun draw(c: Canvas, weight: Int, ch: Char, x: Float, y: Float, size: Float, paint: Paint) {
        val o = all[weight to ch] ?: return; val p = o.picture ?: picture(assets, o.path).also { o.picture = it }
        box.set(x + o.x * size, y + o.y * size, x + (o.x + o.w) * size, y + (o.y + o.h) * size); c.drawBitmap(p, null, box, paint)
    }
}
