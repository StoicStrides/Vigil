package app.vigil

import android.content.res.AssetManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.os.Handler
import android.os.Looper
import kotlin.concurrent.thread
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.sin

/** What's behind everything in the two scenes that have something there: a planet's edge, and a black hole. */
class Places(private val assets: AssetManager, private val ready: () -> Unit) {
    private var world: World? = null
    private var pictures: List<Bitmap> = emptyList()
    private val box = RectF(); private val black = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.BLACK }
    private val main = Handler(Looper.getMainLooper())

    fun show(w: World) {
        if (w == world) return
        world = w; pictures = emptyList()
        val names = when (w) { World.ORBIT -> listOf("orbit_towns", "orbit_air"); World.HOLE -> List(6) { "hole_$it" }; else -> return }
        thread(name = "scene") { val p = names.map { picture(assets, "scene/$it.webp") }; main.post { if (world == w) { pictures = p; ready() } } }
    }

    /** [plain] is an ordinary paint, and [tint] is one that turns the picture into the clock's colour. */
    fun draw(c: Canvas, wide: Float, t: Float, dx: Float, dy: Float, level: Float, alpha: Float, flipped: Boolean, cities: Float, plain: Paint, tint: Paint) {
        if (pictures.isEmpty() || alpha < .01f) return
        if (world == World.ORBIT) {
            val w = max(1000f, wide + 104); val h = w * .124f; box.set((wide - w) / 2 + dx, 284 + dy * .4f, (wide + w) / 2 + dx, 284 + dy * .4f + h)
            val r = w; c.drawCircle((wide) / 2 + dx, box.top + w * .008f + r, r, black)
            // The lights come on as it gets dark, and the air is brighter while it isn't.
            plain.alpha = (alpha * lerp(.10f, 1f, cities) * lerp(.5f, .85f, level) * 255).toInt(); c.drawBitmap(pictures[0], null, box, plain)
            tint.alpha = (alpha * lerp(1f, .86f, cities) * lerp(.45f, 1f, level) * 255).toInt(); c.drawBitmap(pictures[1], null, box, tint)
        } else {
            // Anything that passes behind it is gone.
            val x = wide / 2 + dx; val y = 192 + dy; black.alpha = 255; if (alpha > .5f) c.drawCircle(x, y, 114f, black)
            c.save(); if (flipped) c.scale(-1f, 1f, x, y); box.set(x - 389.4f, y - 224.2f, x + 389.4f, y + 224.2f); val f = (t / 3.2f).mod(6f); val i = f.toInt(); val k = f - i; val a = alpha * lerp(.34f, .80f, level) * 255
            tint.alpha = a.toInt(); c.drawBitmap(pictures[i], null, box, tint); if (k > .02f) { tint.alpha = (a * k).toInt(); c.drawBitmap(pictures[(i + 1) % 6], null, box, tint) }
            c.restore()
        }
    }
}

/** The animals in the forest. Until one steps forward, there's nothing to see but its eyes. */
class Faces(private val assets: AssetManager, private val ready: () -> Unit) {
    private class One(val eye: Bitmap, val dark: Bitmap, val body: Bitmap, val face: List<Bitmap>, val at: FloatArray)
    private val table = assets.open("forest/faces.txt").bufferedReader().readLines().associate { l -> l.split(" ").let { it[0] to it.drop(1).map(String::toFloat).toFloatArray() } }
    private val loaded = mutableMapOf<Kind, One>(); private val coming = mutableSetOf<Kind>()
    private val main = Handler(Looper.getMainLooper())
    private val box = RectF(); private val black = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.BLACK }; private val glint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.WHITE }; private val cover = Paint(Paint.FILTER_BITMAP_FLAG)

    fun has(k: Kind) = k in loaded
    fun keep(kinds: Set<Kind>) {
        loaded.keys.retainAll(kinds)
        for (k in kinds) if (k !in loaded && coming.add(k)) thread(name = "face") {
            val one = One(picture(assets, "forest/${k.id}_eye.webp"), picture(assets, "forest/${k.id}_dark.webp"), picture(assets, "forest/${k.id}_body.webp"), if (k == Kind.OTHER) emptyList() else List(2) { picture(assets, "forest/${k.id}_face_$it.webp") }, table.getValue(k.id))
            main.post { loaded[k] = one; coming -= k; ready() }
        }
    }

    /** How much of the iris each pupil covers, across and down, when it's at its smallest. */
    private fun pupil(k: Kind) = when (k) { Kind.FOX -> .17f to .74f; Kind.WOLF -> .30f to .30f; Kind.LYNX -> .24f to .24f; Kind.STAG -> .62f to .30f; Kind.OWL -> .34f to .34f; else -> .10f to .62f }

    /** The rest of it, which only shows by what it hides. */
    fun body(c: Canvas, k: Kind, alpha: Float) { val one = loaded[k] ?: return; cover.alpha = (alpha * 255).toInt(); box.set(-110f, -170f, 110f, 160f); c.drawBitmap(one.body, null, box, cover) }

    /** [seen] is how far it has come out of the dark, and [right] is how much of the light comes from the right. */
    fun draw(c: Canvas, s: Swimmer, alpha: Float, shine: Float, seen: Float, right: Float, paint: Paint) {
        val one = loaded[s.kind] ?: return; val ex = one.at[8]; val ey = one.at[9]; val ew = one.at[10]; val eh = one.at[11]; val r = max(ew, eh) * .99f; val (pw, ph) = pupil(s.kind); val w = s.wideEyed
        for (side in EYES) {
            // One of these isn't quite in time with itself.
            val shut = if (s.kind == Kind.OTHER && side < 0) unit(s.shut * 1.5f - .4f) else s.shut
            val x = side * ex; val gx = x + s.lookX * r * .20f; val gy = ey + s.lookY * r * .14f
            paint.alpha = (alpha * 255).toInt(); box.set(gx - r, gy - r, gx + r, gy + r); c.drawBitmap(one.eye, null, box, paint)
            val px = r * lerp(pw, if (s.kind == Kind.OTHER) .22f else max(pw, .58f), w * w); val py = r * lerp(ph, max(ph, .66f), w * w); c.drawOval(gx - px, gy - py, gx + px, gy + py, black)
            glint.alpha = (alpha * shine * 235 * (1 - unit(shut * 2))).toInt(); c.drawCircle(x - r * .34f + s.lookX, ey - r * .34f, r * .105f, glint); glint.alpha = (alpha * shine * 70 * (1 - unit(shut * 2))).toInt(); c.drawCircle(x + r * .30f, ey + r * .36f, r * .07f, glint)
            if (shut > .02f) { val h = max(eh, r * .8f) * 1.08f; if (seen > .1f) black.color = LID[s.kind.ordinal - Kind.FOX.ordinal].let { Color.rgb((Color.red(it) * seen).toInt(), (Color.green(it) * seen).toInt(), (Color.blue(it) * seen).toInt()) }; c.drawRect(x - r * 1.2f, ey - h * 1.2f, x + r * 1.2f, ey - h + h * 1.62f * shut, black); c.drawRect(x - r * 1.2f, ey + h - h * .40f * shut, x + r * 1.2f, ey + h * 1.2f, black); black.color = Color.BLACK }
        }
        cover.alpha = (alpha * 255).toInt(); box.set(one.at[4], one.at[5], one.at[4] + one.at[6], one.at[5] + one.at[7]); c.drawBitmap(one.dark, null, box, cover)
        if (seen > .01f && one.face.isNotEmpty()) {
            box.set(one.at[0], one.at[1], one.at[0] + one.at[2], one.at[1] + one.at[3]); paint.alpha = (seen * 255).toInt(); c.drawBitmap(one.face[if (right > .5f) 0 else 1], null, box, paint)
            val k = 1 - abs(right * 2 - 1); if (k > .04f) { paint.alpha = (seen * k * 127).toInt(); c.drawBitmap(one.face[if (right > .5f) 1 else 0], null, box, paint) }
        }
    }

    private companion object { val EYES = floatArrayOf(-1f, 1f); val LID = intArrayOf(0xFF2A130A.toInt(), 0xFF2A1D12.toInt(), 0xFF151516.toInt(), 0xFF241A10.toInt(), 0xFF1E120A.toInt(), 0xFF000000.toInt()) }
}
