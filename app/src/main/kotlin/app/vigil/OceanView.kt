package app.vigil

import android.content.Context
import android.content.SharedPreferences
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Shader
import android.graphics.Typeface
import android.os.Build
import android.os.SystemClock
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import android.text.TextUtils
import android.text.format.DateFormat
import android.view.MotionEvent
import android.view.VelocityTracker
import android.view.View
import android.view.ViewConfiguration
import java.util.Date
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sign
import kotlin.math.sin

/**
 * The time, and everybody who's waiting, on a screen that's otherwise switched off. It only draws when something has
 * changed: with nobody waiting and the clock at rest, that's once a minute.
 */
class OceanView(context: Context, private val demo: Boolean = false) : View(context) {
    private class One(var mail: Mail, val swim: Swimmer) {
        var read = 0f; var drag = 0f; var held = false
        var flip = swim.dir.toFloat(); var tagX = Float.NaN; var tag = 0f
        /** Swiped away, or dealt with somewhere else. */
        var swiped = 0; var leaving = false; var out = 0f
        var sx = 0f; var sy = 0f
    }

    private val store = Store.of(context)
    private val art = Art(context.assets)
    private val ones = mutableListOf<One>()
    private var waiting = 0
    private var reading: One? = null
    private var openedAt = 0L
    private var page: StaticLayout? = null
    private var scroll = 0f
    var onDark: (() -> Unit)? = null
    /** Set by whoever knows how dark the room is. */
    var dark = false; set(v) { if (field != v) { field = v; wake() } }
    private var night = 0f

    private var K = 1f; private var wide = 880f
    private var last = 0L; private var noticed = SystemClock.uptimeMillis(); private var started = false
    private var amp = 1f; private var phase = .4f; private var high = 195f
    private val faces = mapOf(200 to R.font.saira_200, 300 to R.font.saira_300, 400 to R.font.saira_400, 500 to R.font.saira_500).mapValues { resources.getFont(it.value) }
    private val clock = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER; letterSpacing = -.02f }
    private val small = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER; typeface = faces[400] }
    private val body = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { typeface = faces[300] }
    private val pic = Paint(Paint.FILTER_BITMAP_FLAG or Paint.ANTI_ALIAS_FLAG)
    private val again = Runnable { invalidate() }
    private val changed = SharedPreferences.OnSharedPreferenceChangeListener { _, _ -> noticed = SystemClock.uptimeMillis(); settle(); wake() }
    private val arrived: () -> Unit = { sync() }

    /** How many times it has drawn, so that a test can check that it rests. */
    var drawn = 0; private set

    init { contentDescription = "Clock"; setBackgroundColor(Color.BLACK) }

    override fun onAttachedToWindow() { super.onAttachedToWindow(); store.listen(changed); if (!demo) Inbox.watch(arrived); settle() }
    override fun onDetachedFromWindow() { store.ignore(changed); Inbox.unwatch(arrived); removeCallbacks(again); super.onDetachedFromWindow() }
    override fun onVisibilityAggregated(visible: Boolean) { super.onVisibilityAggregated(visible); if (visible) { last = 0; wake() } else removeCallbacks(again) }
    override fun onSizeChanged(w: Int, h: Int, ow: Int, oh: Int) { K = h / TALL; wide = w / K; if (h > 0) { ones.clear(); started = false; sync() } }

    private fun settle() { if (Build.VERSION.SDK_INT >= 35) requestedFrameRate = store.frames.toFloat() }
    fun wake() { removeCallbacks(again); invalidate() }

    // Who's here

    var samples: List<Mail> = emptyList(); set(v) { field = v; sync() }

    private fun sync() {
        if (height == 0) return
        val all = (if (demo) samples else Inbox.mail).mapNotNull { m -> kindOf(m)?.let { m to it } }
        val shown = all.takeLast(MOST); waiting = all.size - shown.size
        for (o in ones) if (!o.leaving && o.swiped == 0 && shown.none { it.first.key == o.mail.key }) { o.leaving = true; if (reading == o) reading = null }
        for ((i, p) in shown.withIndex()) {
            val (m, kind) = p
            val here = ones.firstOrNull { it.mail.key == m.key && !it.leaving && it.swiped == 0 }
            if (here != null && here.swim.kind == kind) { if (here.mail != m) { if (m.lines != here.mail.lines) noticed = SystemClock.uptimeMillis(); here.mail = m; if (reading == here) lay() }; continue }
            if (here != null) here.leaving = true
            val s = Swimmer(kind, wide); val others = ones.filter { !it.leaving }.map { it.swim }
            if (started) { s.arrive(others); noticed = SystemClock.uptimeMillis() } else s.scatter(others, (i + .7f) / (shown.size + .4f))
            ones += One(m, s)
        }
        started = true; art.keep(ones.map { it.swim.kind }.toSet()); wake()
    }

    private fun kindOf(m: Mail) = if (m.key.startsWith("sample:")) Kind.entries.first { it.id == m.key.substringAfter(':') } else store.creature(m.key, m.name)

    private fun dismiss(o: One, way: Int) { o.swiped = way; o.held = false; if (reading == o) reading = null; if (demo) samples = samples.filter { it.key != o.mail.key } else Inbox.clear(o.mail); wake() }
    private fun open(o: One?) { reading = o; scroll = 0f; openedAt = SystemClock.uptimeMillis(); if (o != null) lay(); wake() }

    private fun lay() {
        val o = reading ?: return
        val hide = store.namesOnly || (dark && store.night && store.nightShow != "same")
        val text = if (hide) "Hidden while only names are showing." else o.mail.lines.joinToString("\n")
        val w = (wide * .49f * K).toInt()
        for (size in listOf(32f, 27f, 23f, 20f)) {
            body.textSize = size * K
            val l = StaticLayout.Builder.obtain(text, 0, text.length, body, w).setLineSpacing(0f, 1.22f).setIncludePad(false).setBreakStrategy(Layout.BREAK_STRATEGY_BALANCED).build()
            page = l; if (l.height <= 236 * K) break
        }
    }

    // Drawing

    private fun ease(a: Float, b: Float, dt: Float, k: Float) = (a + (b - a) * min(1f, dt * k)).let { if (abs(it - b) < .004f) b else it }

    override fun onDraw(c: Canvas) {
        val now = SystemClock.uptimeMillis(); val dt = if (last == 0L) 0f else min(.15f, (now - last) / 1000f); last = now; drawn++
        if (reading != null && now - openedAt > 45_000) reading = null
        val awake = now - noticed < 20_000
        val want = when (store.pulse) { "always" -> 1f; "off" -> 0f; else -> if (awake) 1f else 0f }
        amp = ease(amp, want, dt, .9f); phase += dt / store.breath * amp
        night = ease(night, if (dark && store.night) 1f else 0f, dt, 1.2f)
        val open = ones.fold(0f) { a, o -> max(a, o.read) }

        // The clock's colour and how bright it is.
        val hues = store.colours; val i = floor(phase).toInt(); val f = phase - i; val off = store.pulse == "off"
        val wave = .5f - .5f * cos(f * 2 * PI.toFloat()); val lo = store.darkest / 100f; val hi = max(store.darkest, store.brightest) / 100f
        val lit = lo + (hi - lo) * wave
        var level = if (off) lerp(store.brightest / 100f, lit, amp) else lo + (hi - lo) * wave * amp
        level *= lerp(1f, lerp(.3f, 1f, store.nightLevel / 100f), night)
        val turning = 1 - (1 - unit(f / .22f)).let { it * it * it }
        val tone = if (off) hues.last() else blend(hues[(i - 1).mod(hues.size)], hues[i.mod(hues.size)], turning)
        val hue = blend(tone, store.nightColour, night)

        high = ease(high, if (ones.any { !it.leaving && it.swiped == 0 }) 150f else 195f, dt, .8f)
        // It never sits in quite the same place for two minutes running, which protects the screen.
        val minute = System.currentTimeMillis() / 60_000
        val cx = lerp(wide / 2 + 11 * sin(minute * .7f), wide - 74, open); val cy = lerp(high + 7 * cos(minute * .43f), 50f, open)

        for (o in ones.toList()) {
            val here = reading == o
            if (!o.held && !here && store.moving && open < .02f || o.swim.laps == 0 && open < .02f && !store.moving && entering(o)) o.swim.step(dt, store.speed / 100f, ones.map { it.swim })
            else if (here) o.swim.idle(dt)
            o.read = ease(o.read, if (here) 1f else 0f, dt, 2.8f)
            if (!o.held && o.swiped == 0) o.drag = ease(o.drag, 0f, dt, 6f)
            if (o.swiped != 0) { o.out += dt / 1.3f; o.drag += o.swiped * dt * (200 + 900 * o.out) } else if (o.leaving) o.out += dt / 2.5f
            if (o.out >= 1) { ones -= o; continue }
            o.flip = ease(o.flip, if (here || o.read > .5f) 1f else o.swim.dir.toFloat(), dt, 3.2f)
        }

        val by = if (store.tint == "clock") max(night, 1f) else night
        pic.colorFilter = if (by > 0) tinted(hue, by) else null
        for (o in ones) if (o.swim.near < 1) creature(c, o, cx, cy, level, open, hue)
        time(c, cx, cy, hue, level, open)
        for (o in ones) if (o.swim.near >= 1) creature(c, o, cx, cy, level, open, hue)
        for (o in ones) tag(c, o, level, open, hue, dt)
        if (waiting > 0 && open < 1) { small.textSize = 17 * K; small.color = hue; small.alpha = (130 * (1 - open)).toInt(); c.drawText("+$waiting more", (wide - 60) * K, 26 * K, small) }
        reading?.let { if (it.read > .3f) letter(c, it, hue, unit((it.read - .3f) / .5f)) }

        val busy = want > 0 || amp > 0 || (store.moving && ones.isNotEmpty()) || (night > 0) != (dark && store.night) || night in .001f.. .999f || abs(high - (if (ones.isEmpty()) 195f else 150f)) > .5f ||
            ones.any { it.held || it.leaving || it.swiped != 0 || it.drag != 0f || it.read != (if (it == reading) 1f else 0f) || (!store.moving && entering(it)) || it.tag < 1 } || reading != null
        removeCallbacks(again)
        postDelayed(again, if (busy) 1000L / store.frames else 60_020 - System.currentTimeMillis() % 60_000)
    }

    private fun entering(o: One) = o.swim.let { it.x < it.kind.back * it.size || it.x > wide - it.kind.back * it.size || it.y > TALL - 100 && it.kind == Kind.JELLY }

    private fun creature(c: Canvas, o: One, cx: Float, cy: Float, level: Float, open: Float, hue: Int) {
        val s = o.swim; val r = o.read; val e = r * r * (3 - 2 * r)
        val goal = if (s.kind == Kind.JELLY) 150f else 205f
        o.sx = lerp(s.x, wide * .215f, e) + o.drag; o.sy = lerp(s.y, goal, e)
        var a = lerp(.5f + .5f * level, 1f, e) * lerp(lerp(.72f, 1f, (s.near - .74f) / .26f), 1f, e) * (1 - unit((open - r) * 1.3f)) * (1 - o.out)
        if (store.nightShow == "nothing") a *= 1 - night
        a *= lerp(1f, lerp(.45f, 1f, store.nightLevel / 100f), night)
        if (a < .01f) return
        val far = hypot(cx - o.sx, cy - o.sy).coerceAtLeast(1f)
        val light = lerp((cx - o.sx) / far * sign(o.flip.let { if (it == 0f) 1f else it }), .3f, e)
        val size = s.size * lerp(1f, 1.55f * s.kind.size / s.size, e) * K
        c.save(); c.translate(o.sx * K, o.sy * K); c.scale(o.flip * size, size); c.rotate(s.pitch * (1 - e))
        art.draw(c, s.kind, s.t, light, a, pic)
        c.restore()
    }

    private fun tag(c: Canvas, o: One, level: Float, open: Float, hue: Int, dt: Float) {
        val s = o.swim; small.textSize = 19 * K; small.letterSpacing = .01f
        val name = TextUtils.ellipsize(o.mail.name, small, 210 * K, TextUtils.TruncateAt.END).toString(); val half = small.measureText(name) / 2 / K
        // While a creature is off the edge its name waits there, so you never miss that somebody's written.
        val x = o.sx.coerceIn(half + 14, wide - half - 14); val y = (o.sy + s.kind.tag * lerp(1f, s.near, .6f) + 6).coerceIn(22f, TALL - 10)
        if (o.tagX.isNaN() || abs(x - o.tagX) > wide / 2 && !o.held) o.tag = 0f
        o.tagX = x; o.tag = min(1f, o.tag + dt / 1.4f)
        var a = (.7f + .3f * level) * (1 - unit(open * 2)) * (1 - o.out) * o.tag * lerp(1f, lerp(.4f, 1f, store.nightLevel / 100f), night)
        if (store.nightShow == "nothing") a *= 1 - night
        if (a < .01f) return
        small.color = blend(if (store.tint == "clock") hue else s.kind.ink, hue, night); small.alpha = (a * 255).toInt()
        c.drawText(name, x * K, y * K, small)
    }

    private fun time(c: Canvas, x: Float, y: Float, hue: Int, level: Float, open: Float) {
        val twentyFour = DateFormat.is24HourFormat(context); val now = Date()
        val text = DateFormat.format(if (twentyFour) "HH:mm" else "h:mm", now).toString()
        val size = lerp(172f * store.clockSize / 100f, 50f, open)
        val k = lerp(level, max(level, .7f * lerp(1f, .6f, night)), open); val white = 1 - night
        clock.typeface = faces[store.weight] ?: faces[200]; clock.textSize = size * K
        clock.shader = LinearGradient(0f, (y - size * .38f) * K, 0f, (y + size * .38f) * K, intArrayOf(blend(hue, Color.WHITE, lerp(.08f, .42f * k, white)), blend(hue, Color.WHITE, .06f * white), blend(hue, Color.BLACK, .42f)), floatArrayOf(0f, .45f, 1f), Shader.TileMode.CLAMP)
        clock.alpha = (k * 255).toInt()
        c.drawText(text, x * K, (y + size * .35f) * K, clock)
        if (store.date && open < 1) {
            small.textSize = 20 * K; small.color = hue; small.alpha = (k * 215 * (1 - open)).toInt()
            c.drawText(DateFormat.format(DateFormat.getBestDateTimePattern(resources.configuration.locales[0], "EEEEdMMMM"), now).toString(), x * K, (y + size * .35f + 34) * K, small)
        }
    }

    private fun letter(c: Canvas, o: One, hue: Int, a: Float) {
        val p = page ?: return; val left = wide * .445f; val room = 236 * K; val h = min(room, p.height.toFloat())
        val top = (TALL * K - h) / 2 + 12 * K; scroll = scroll.coerceIn(0f, max(0f, p.height - room))
        small.textAlign = Paint.Align.LEFT; small.typeface = faces[500]; small.textSize = 23 * K; small.color = blend(o.swim.kind.ink, hue, night); small.alpha = (a * 255).toInt()
        c.drawText(TextUtils.ellipsize(o.mail.name, small, wide * .36f * K, TextUtils.TruncateAt.END).toString(), left * K, top - 16 * K, small)
        small.typeface = faces[400]; small.textAlign = Paint.Align.CENTER
        body.color = blend(0xFFD3DADE.toInt(), hue, night); body.alpha = (a * lerp(255f, 200f, night)).toInt()
        c.save(); c.clipRect(left * K, top - 4 * K, wide * K, top + h + 4 * K); c.translate(left * K, top - scroll); p.draw(c); c.restore()
    }

    private fun blend(a: Int, b: Int, k: Float) = Color.rgb(lerp(Color.red(a).toFloat(), Color.red(b).toFloat(), k).toInt(), lerp(Color.green(a).toFloat(), Color.green(b).toFloat(), k).toInt(), lerp(Color.blue(a).toFloat(), Color.blue(b).toFloat(), k).toInt())

    /** Redraws a creature in one colour, by how bright each part of it is. Black stays black. */
    private fun tinted(hue: Int, by: Float): ColorMatrixColorFilter {
        val m = FloatArray(20); val lum = floatArrayOf(.36f, .42f, .22f); val to = floatArrayOf(Color.red(hue) / 255f, Color.green(hue) / 255f, Color.blue(hue) / 255f)
        for (r in 0..2) for (q in 0..2) m[r * 5 + q] = (if (r == q) 1 - by else 0f) + by * 1.3f * to[r] * lum[q]
        m[18] = 1f
        return ColorMatrixColorFilter(ColorMatrix(m))
    }

    // Touch

    private val slop = ViewConfiguration.get(context).scaledTouchSlop
    private var from: One? = null; private var downX = 0f; private var downY = 0f; private var lastY = 0f; private var moved = 0
    private var speed: VelocityTracker? = null

    private fun under(px: Float, py: Float): One? {
        if (store.nightShow == "nothing" && night > .5f) return null
        val x = px / K; val y = py / K
        return ones.filter { it.swiped == 0 && !it.leaving }.mapNotNull { o ->
            val s = o.swim; val z = s.size; val l = if (s.dir > 0) s.kind.back else s.kind.front; val r = if (s.dir > 0) s.kind.front else s.kind.back
            val inBody = x in o.sx - l * z - 14..o.sx + r * z + 14 && y in o.sy - s.kind.up * z - 14..o.sy + s.kind.down * z + 14
            val inName = abs(x - o.tagX) < 70 && abs(y - (o.sy + s.kind.tag).coerceIn(22f, TALL - 10)) < 26
            if (inBody || inName) o to hypot(x - o.sx, y - o.sy) else null
        }.minByOrNull { it.second }?.first
    }

    override fun performClick(): Boolean { super.performClick(); return true }

    override fun onTouchEvent(e: MotionEvent): Boolean {
        if (speed == null) speed = VelocityTracker.obtain(); speed?.addMovement(e)
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN -> { downX = e.x; downY = e.y; lastY = e.y; moved = 0; from = reading ?: under(e.x, e.y) }
            MotionEvent.ACTION_MOVE -> {
                if (moved == 0 && hypot(e.x - downX, e.y - downY) > slop) { moved = if (abs(e.x - downX) > abs(e.y - downY)) 1 else 2; if (moved == 1) from?.held = true }
                if (moved == 1) from?.let { it.drag = (e.x - downX) / K; wake() }
                if (moved == 2 && reading != null) { scroll -= e.y - lastY; openedAt = SystemClock.uptimeMillis(); wake() }
                lastY = e.y
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                val o = from; speed?.computeCurrentVelocity(1000); val v = (speed?.xVelocity ?: 0f) / K; speed?.recycle(); speed = null; o?.held = false; from = null
                if (e.actionMasked == MotionEvent.ACTION_UP) when {
                    moved == 1 && o != null && (abs(o.drag) > 90 || abs(v) > 420 && v * o.drag > 0) -> dismiss(o, if (o.drag > 0) 1 else -1)
                    moved == 0 -> { performClick(); when { reading != null -> open(null); o != null -> open(o); else -> onDark?.invoke() } }
                }
                wake()
            }
        }
        return true
    }

    companion object {
        const val MOST = 8
        val SAMPLES = listOf(
            Mail("sample:jelly", "Alex", listOf("Are you still up for Thursday?"), emptyList(), 0),
            Mail("sample:whale", "Family group", listOf("Mum: Who has the big casserole dish?", "Sam: Asking for a friend who may have broken theirs."), emptyList(), 0),
            Mail("sample:angler", "Calendar", listOf("Dentist\nTomorrow at 10:15"), emptyList(), 0),
            Mail("sample:turtle", "Parcels", listOf("Your parcel is out for delivery and should arrive before noon."), emptyList(), 0),
            Mail("sample:manta", "Sam", listOf("Found your charger, it was in my coat the whole time"), emptyList(), 0),
            Mail("sample:squid", "Library", listOf("Two of your books are due back on Friday."), emptyList(), 0),
        )
    }
}
