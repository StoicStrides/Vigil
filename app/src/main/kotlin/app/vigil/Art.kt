package app.vigil

import android.content.res.AssetManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Paint
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.pow
import kotlin.math.sign
import kotlin.math.sin

/**
 * The creatures, drawn once in detail by tools/art and then bent as they swim. Bending a picture costs the phone next
 * to nothing, where drawing all that detail again for every frame would keep it busy.
 */
class Part(val kind: Kind, val name: String, val x: Float, val y: Float, val w: Float, val h: Float, val top: Bitmap, val ahead: Bitmap?, val behind: Bitmap?) {
    val across = max(2, (w / 9).toInt()); val down = max(2, (h / 9).toInt())
    val points = FloatArray((across + 1) * (down + 1) * 2)
}

class Art(private val assets: AssetManager) {
    private val list = assets.open("art/parts.txt").bufferedReader().readLines().map { it.split(" ") }
    private val loaded = mutableMapOf<Kind, List<Part>>()
    private val to = FloatArray(2)

    fun parts(kind: Kind) = loaded.getOrPut(kind) {
        list.filter { it[0] == kind.id }.map { l ->
            val lit = l[6] == "3"
            Part(kind, l[1], l[2].toFloat(), l[3].toFloat(), l[4].toFloat(), l[5].toFloat(), pic(kind, l[1], "top"), if (lit) pic(kind, l[1], "ahead") else null, if (lit) pic(kind, l[1], "behind") else null)
        }
    }

    /** Forgets any creature that isn't in the sea at the moment. */
    fun keep(kinds: Set<Kind>) { loaded.keys.retainAll(kinds) }

    private fun pic(k: Kind, part: String, light: String): Bitmap =
        assets.open("art/${k.id}_${part}_$light.webp").use { BitmapFactory.decodeStream(it, null, BitmapFactory.Options().apply { inPreferredConfig = Bitmap.Config.HARDWARE })!! }

    /** Draws at the middle of the canvas. [light] is where the clock is: 1 is straight ahead, -1 is behind. */
    fun draw(c: Canvas, kind: Kind, t: Float, light: Float, alpha: Float, paint: Paint) {
        for (p in parts(kind)) {
            var i = 0
            for (r in 0..p.down) for (q in 0..p.across) { bend(kind, p.name, p.x + p.w * q / p.across, p.y + p.h * r / p.down, t); p.points[i++] = to[0]; p.points[i++] = to[1] }
            paint.alpha = (alpha * 255).toInt()
            c.drawBitmapMesh(p.top, p.across, p.down, p.points, 0, null, 0, paint)
            val side = if (light > 0) p.ahead else p.behind
            if (side != null && abs(light) > .04f) { paint.alpha = (alpha * abs(light) * 255).toInt(); c.drawBitmapMesh(side, p.across, p.down, p.points, 0, null, 0, paint) }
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
            Kind.ANGLER -> when {
                part == "pect" -> { turn(x, y, -4f, 12f, sin(t * 2.2f) * .2f); to[1] = 12 + (to[1] - 12) * (1 + .12f * sin(t * 2.2f + 1)) }
                x < -58 -> { val u = (-58 - x) / 40; to[0] = -58 + (x + 58) * (.85f + .15f * cos(t * 1.3f)); to[1] = y * (1 + .05f * sin(t * 1.3f) * u) }
                else -> {
                    val rod = unit((x - 24) / 62) * unit((-46 + (x - 26) * 1.05f - y - 2) / 10)
                    if (x > 24 && rod > 0) { to[0] = x + 5 * sin(t * .7f) * rod; to[1] = y + 6 * sin(t * 1.1f) * rod }
                    else if (x > 20 && y > 9) to[1] = y + 3.5f * sin(t * .55f).coerceAtLeast(-.3f) * unit((x - 20) / 50) * unit((y - 9) / 8)
                }
            }
            Kind.SQUID -> {
                val k = jet(t)
                if (part == "arms") { val v = unit((-24 - x) / 178); to[1] = y * (1 - .4f * k * unit(v * 3)) + sin(t * 1.05f - v * 5.2f) * v * 11 * (1 - .6f * k); to[0] = -24 + (x + 24) * (1 + .07f * k) }
                else { to[1] = y * (1 - .13f * k * unit((x + 4) / 30)); if (x > 54 && abs(y) > 13) to[1] += sign(y) * sin(t * 1.7f + x * .07f) * 5 * unit((abs(y) - 13) / 18) * (1 - .8f * k) }
            }
            Kind.TURTLE -> {
                val f = sin(t * 1.15f)
                fun oar(cx: Float, cy: Float, side: Float) { val out = unit((abs(x - cx) + abs(y - cy)) / 80); turn(x, y, cx, cy, side * (f * .36f + out * .3f * sin(t * 1.15f - 1.1f))) }
                when (part) {
                    "far" -> oar(27f, -21f, -1f); "near" -> oar(23f, 21f, 1f)
                    "rear1" -> turn(x, y, -36f, -17f, sin(t * 1.15f + 2) * .16f); "rear2" -> turn(x, y, -36f, 19f, -sin(t * 1.15f + 2) * .16f)
                    else -> if (x > 44) to[1] = y + 2.4f * sin(t * .4f) * unit((x - 44) / 32)
                }
            }
            Kind.WHALE -> if (part == "fin") turn(x, y, 38f, 18f, sin(t * .5f) * .17f + .08f * sin(t * .5f - 1) * unit((y - 18) / 40))
                else if (x < 10) { val k = (10 - x) / 120; to[1] = y + sin(t * .75f - k * 1.5f) * k.pow(2) * 15 }
        }
    }
}
