package app.vigil

import android.content.Context
import android.content.SharedPreferences
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.Paint
import android.graphics.PorterDuff
import android.graphics.PorterDuffColorFilter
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
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.floor
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sign
import kotlin.math.sin

/**
 * The time, and everybody who's waiting, on a screen that's otherwise switched off.
 *
 * It only draws when something has changed. With nobody waiting and the clock at rest that's once a minute, and the
 * screen is asked to slow right down in between. Everything lively is a reaction to something, and then it stops.
 */
class NightView(context: Context, private val demo: Boolean = false) : View(context) {
    private class One(var mail: Mail, val swim: Swimmer) {
        val kind get() = swim.kind
        var read = 0f; var push = 0f
        /** How far it has been dragged, and how fast it's springing back. */
        var drag = 0f; var spring = 0f; var held = false; var past = false
        var flip = swim.dir.toFloat(); var tagX = Float.NaN; var tag = 0f
        /** Swiped away, or dealt with somewhere else. */
        var sent = 0; var leaving = false; var out = 0f
        /** Just been touched, which it notices. */
        var poke = 0f
        /** The anglerfish keeps to the dark at first, so that all you see is its light. */
        var body = 1f
        var x = 0f; var y = 0f
        /** Where it was last seen, and how clearly, for the light that it gives off. */
        var lampX = 0f; var lampY = 0f; var lamp = 0f
        /** Its name, in one line or two, and how big and how wide that is. */
        var name = ""; var rest = ""; var point = 19f; var half = 0f; var named: Mail? = null
        val tint = Tint()
    }

    private val store = Store.of(context)
    private var look = Look(store)
    private val feel = Feel(context)
    private val art = Art(context.assets) { wake() }
    private val faces = Faces(context.assets) { wake() }
    private val wood = Wood(context.assets) { wake() }; private var grown = 0f
    private val places = Places(context.assets) { wake() }
    private val numbers = Numbers(context.assets)
    private val ones = mutableListOf<One>(); private val swimmers = mutableListOf<Swimmer>()
    private var waiting = 0
    private var reading: One? = null; private var openedAt = 0L; private var page: StaticLayout? = null; private var scroll = 0f
    var onDark: (() -> Unit)? = null
    /** Told how many times a second the screen needs to change, whenever that changes. 0 is hardly ever. */
    var onPace: ((Int) -> Unit)? = null
    /** Set by whoever knows how dark the room is. */
    var dark = false; set(v) { if (field != v) { field = v; wake() } }
    private var night = 0f

    private var K = 1f; private var wide = 880f
    private var last = 0L; private var noticed = SystemClock.uptimeMillis(); private var touched = 0L; private var started = false
    private var amp = 1f; private var phase = look.colours.size - .6f; private var high = 1f; private var place = 0f
    /** Lighting up, and the light that runs across the numbers when something happens. */
    private var lit = 0f; private var sweep = 2f; private var sweepWay = 1
    private var minute = -1L; private var text = ""; private var before = ""; private var change = 1f; private var today = ""
    private var pace = -1

    private val small = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER; typeface = resources.getFont(R.font.saira_400); letterSpacing = .01f }
    private val medium = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { typeface = resources.getFont(R.font.saira_500) }
    private val body = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { typeface = resources.getFont(R.font.saira_300) }
    private val pic = Paint(Paint.FILTER_BITMAP_FLAG or Paint.ANTI_ALIAS_FLAG); private val plain = Paint(Paint.FILTER_BITMAP_FLAG); private val glass = Paint(Paint.FILTER_BITMAP_FLAG)
    private val cover = Paint(Paint.FILTER_BITMAP_FLAG).apply { colorFilter = PorterDuffColorFilter(Color.BLACK, PorterDuff.Mode.SRC_IN) }; private var solid = false
    /** How far the time has wandered, and which way round the black hole is. */
    private var dx = 0f; private var dy = 0f; private var side = false
    private var glassHue = 0; private var glassGain = -1f; private val scenery = Tint()
    private val again = Runnable { invalidate() }
    private val changed = SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
        if (key != "who" && key != "session") { val was = look; look = Look(store); if (look.world != was.world) { ones.clear(); reading = null; started = false; lit = 0f; phase = look.colours.size - .6f; sync() }; if (demo) { shimmer(1); noticed = SystemClock.uptimeMillis() } }
        wake()
    }
    private val arrived: () -> Unit = { sync() }

    /** How many times it has drawn, so that a test can check that it rests. */
    var drawn = 0; private set

    init { contentDescription = "Clock"; setBackgroundColor(Color.BLACK) }

    override fun onAttachedToWindow() { super.onAttachedToWindow(); look = Look(store); store.listen(changed); if (!demo) Inbox.watch(arrived) }
    override fun onDetachedFromWindow() { store.ignore(changed); Inbox.unwatch(arrived); removeCallbacks(again); super.onDetachedFromWindow() }
    override fun onVisibilityAggregated(visible: Boolean) { super.onVisibilityAggregated(visible); if (visible) { last = 0; pace = -1; if (isAttachedToWindow) sync(); wake() } else removeCallbacks(again) }
    override fun onSizeChanged(w: Int, h: Int, ow: Int, oh: Int) { K = h / TALL; if (h > 0) { wide = w / K; ones.clear(); started = false; sync() } }

    /** Draws as soon as the screen is ready for another picture. */
    fun wake() { removeCallbacks(again); postInvalidateOnAnimation() }
    private fun shimmer(way: Int) { sweep = -.25f; sweepWay = way }

    // Who's here

    var samples: List<Mail> = emptyList(); set(v) { field = v; sync() }

    private fun sync() {
        if (height == 0) return
        places.show(look.world); wood.keep(look.world == World.FOREST)
        val all = (if (demo) samples else Inbox.mail).mapNotNull { m -> kindOf(m)?.let { m to it } }
        val shown = all.takeLast(MOST); waiting = all.size - shown.size
        for (o in ones) if (!o.leaving && o.sent == 0 && shown.none { it.first.key == o.mail.key }) { o.leaving = true; if (reading == o) reading = null }
        for ((i, p) in shown.withIndex()) {
            val (m, kind) = p; val here = ones.firstOrNull { it.mail.key == m.key && !it.leaving && it.sent == 0 }
            if (here != null && here.kind == kind) { if (here.mail != m) { if (m.lines != here.mail.lines) { notice(here); here.poke = .6f }; here.mail = m; if (reading == here) lay() }; continue }
            here?.leaving = true
            val s = Swimmer(kind, look.world, wide); if (minute >= 0) s.trees = trees(); val others = ones.filter { !it.leaving && it.sent == 0 }.map { it.swim }; val o = One(m, s)
            if (started) { s.arrive(others); if (kind == Kind.ANGLER) o.body = 0f; notice(o); feel.arrive(kind) } else s.scatter(others, (i + .7f) / (shown.size + .4f))
            o.flip = s.dir.toFloat(); ones += o
        }
        started = true; val kinds = ones.map { it.kind }.toSet(); art.keep(kinds.filter { it.habitat != Habitat.WOOD }.toSet()); faces.keep(kinds.filter { it.habitat == Habitat.WOOD }.toSet()); wake()
    }

    private fun notice(o: One) { noticed = SystemClock.uptimeMillis(); shimmer(if (o.swim.x < wide / 2) 1 else -1); for (q in ones) if (q !== o) q.swim.watch(if (o.swim.dir > 0) 0f else wide, 200f) }
    private fun kindOf(m: Mail) = if (m.key.startsWith("sample:")) look.world.kinds[m.key.substringAfter(':').toInt() % 6] else store.creature(m.key, m.name, look.world.habitat)

    private fun dismiss(o: One, way: Int) {
        o.sent = way; o.held = false; o.swim.face(way); if (reading == o) reading = null; feel.leave(o.kind); touched = SystemClock.uptimeMillis()
        if (demo) samples = samples.filter { it.key != o.mail.key } else Inbox.clear(o.mail); wake()
    }

    private fun open(o: One?) {
        touched = SystemClock.uptimeMillis(); openedAt = touched; scroll = 0f
        if (o != null) { feel.meet(o.kind); o.poke = 1f; reading = o; lay(); shimmer(-1) } else { feel.back(); reading = null }
        wake()
    }

    /** For trying it out: opens one of the examples as though it had been tapped. */
    fun peek(i: Int) { ones.getOrNull(i)?.let { open(it) } }

    private fun lay() {
        val o = reading ?: return
        val hide = look.namesOnly || (dark && look.night && look.nightShow != "same")
        val words = if (hide) "Hidden while only names are showing." else o.mail.lines.joinToString("\n"); val w = (wide * .49f * K).toInt()
        for (size in SIZES) { body.textSize = size * K; page = StaticLayout.Builder.obtain(words, 0, words.length, body, w).setLineSpacing(0f, .87f).setIncludePad(false).setBreakStrategy(Layout.BREAK_STRATEGY_BALANCED).build(); if (page!!.height <= 236 * K) break }
    }

    // Drawing

    private fun ease(a: Float, b: Float, dt: Float, k: Float) = (a + (b - a) * (1 - exp(-dt * k))).let { if (abs(it - b) < .003f) b else it }
    private fun soft(v: Float) = unit(v).let { it * it * (3 - 2 * it) }

    override fun onDraw(c: Canvas) {
        val now = SystemClock.uptimeMillis(); val dt = if (last == 0L) 0f else min(.1f, (now - last) / 1000f); last = now; drawn++
        if (reading != null && now - openedAt > 45_000) reading = null
        val want = when (look.pulse) { "always" -> 1f; "off" -> 0f; else -> if (now - noticed < 20_000) 1f else 0f }
        amp = ease(amp, want, dt, .9f); phase += dt / look.breath * amp
        night = ease(night, if (dark && look.night) 1f else 0f, dt, 1.2f); lit = min(1f, lit + dt / 1.9f); if (sweep < 1.4f) sweep += dt * 1.15f
        var open = 0f; for (o in ones) open = max(open, o.read)

        // The clock's colour and how bright it is.
        val hues = look.colours; val i = floor(phase).toInt(); val f = phase - i; val off = look.pulse == "off"
        val lift = look.darkest + (look.brightest - look.darkest) * (.5f - .5f * cos(f * 2 * PI.toFloat()))
        var level = if (off) lerp(look.steady, lift, amp) else lerp(look.darkest, lift, amp)
        level *= lerp(1f, lerp(.5f, 1f, look.nightLevel), night)
        // At rest it settles back to the colour that it's known by.
        val tone = if (off) hues.last() else blend(hues.last(), blend(hues[(i - 1).mod(hues.size)], hues[i.mod(hues.size)], 1 - (1 - unit(f / .22f)).let { it * it * it }), amp)
        val hue = blend(tone, look.nightColour, night)

        val company = ones.any { !it.leaving && it.sent == 0 }; high = ease(high, if (company || look.world.clock.second < 100 || look.world == World.ORBIT || look.world == World.FOREST) 0f else 1f, dt, 1.4f)
        val stamp = System.currentTimeMillis() / 60_000; if (stamp != minute) tell(stamp, dt > 0 && pace > 0)
        change = min(1f, change + dt / .7f)
        // It wanders, too slowly to see, which protects the screen.
        val hole = look.world.clock.second < 100; dx = Roam.x(minute) * if (hole) 40 else 48; dy = Roam.y(minute) * if (hole) 18 else 22
        val home = look.world.clock; val cx = lerp(wide / 2 + dx, wide - 78, soft(open)); val cy = lerp(lerp(home.first, 196f, high) + dy, 52f, soft(open)); val size = lerp(home.second * if (home.second < 100) min(1.04f, look.clockSize) else look.clockSize, 52f, soft(open))

        swimmers.clear(); for (o in ones) if (!o.leaving && o.sent == 0) swimmers += o.swim
        var n = 0
        while (n < ones.size) { val o = ones[n]; if (live(o, dt, open)) n++ else ones.removeAt(n) }

        c.save(); c.scale(K, K); solid = ones.isNotEmpty() || hole || look.world == World.ORBIT || look.world == World.FOREST
        val by = if (look.matching) 1f else night; val shown = soft((lit - .25f) / .6f)
        if (look.world.clock.second < 100 || look.world == World.ORBIT) { if (want > 0 || amp > 0 || look.moving && company) place += dt; tintGlass(hue, 0f); pic.colorFilter = scenery.of(hue, by, 0f, 1f); places.draw(c, wide, place, dx, dy, level, (1 - soft(open)) * shown, side, pic, glass) }
        // Everybody passes behind the time, names and all, so there's always a clock to read.
        if (look.world == World.FOREST) { forest(c, dt, cx, cy, level, hue, by, shown, open); for (o in ones) if (o.read >= .02f) { draw(c, o, cx, cy, level, hue, by, shown); tag(c, o, level, open, hue, dt, shown) } }
        else { for (o in ones) if (o.swim.near < .8f) draw(c, o, cx, cy, level, hue, by, shown); for (o in ones) if (o.swim.near >= .8f) draw(c, o, cx, cy, level, hue, by, shown); for (o in ones) tag(c, o, level, open, hue, dt, shown) }
        time(c, cx, cy, size, hue, level, open)
        c.restore()
        if (waiting > 0 && open < 1) { small.textSize = 17 * K; small.color = hue; small.alpha = (130 * (1 - open)).toInt(); c.drawText("+$waiting more", (wide - 84 + dx * .5f) * K, (32 + dy * .4f) * K, small) }
        reading?.let { if (it.read > .25f) letter(c, it, hue, unit((it.read - .25f) / .75f)) }
        next(want, company, now)
    }

    private val veil = Paint()
    private fun trees() = Roam.x(minute) * Wood.room(wide)
    /** The trees, whoever's between them, and the light from their eyes on the bark. Names go in and out of the trees with the eyes that they belong to. */
    private fun forest(c: Canvas, dt: Float, cx: Float, cy: Float, level: Float, hue: Int, by: Float, shown: Float, open: Float) {
        if (wood.here) grown = min(1f, grown + dt / 1.6f)
        var far = false; var near = false; for (o in ones) if (o.read < .02f) if (o.kind.behind) far = true else near = true
        val dim = lerp(1f, lerp(.5f, 1f, look.nightLevel), night); wood.begin(look.moon * dim, blend(MOONLIGHT, look.nightColour, night), far, near)
        for (o in ones) if (o.read < .02f) wood.add(o.lampX, o.lampY, blend(if (look.eyeLight == "plain") PLAIN else o.kind.ink, hue, by), o.lamp * (1 - .88f * o.swim.shut) * (1 + .5f * o.poke) * dim * if (o.kind == Kind.OTHER) .45f else .84f, o.kind.behind)
        val shift = trees()
        wood.draw(c, 0, K, wide, shift); for (o in ones) if (o.read < .02f && o.kind.behind) { draw(c, o, cx, cy, level, hue, by, shown); tag(c, o, level, open, hue, dt, shown) }
        wood.draw(c, 1, K, wide, shift); for (o in ones) if (o.read < .02f && !o.kind.behind) { draw(c, o, cx, cy, level, hue, by, shown); tag(c, o, level, open, hue, dt, shown) }
        wood.draw(c, 2, K, wide, shift)
        val hidden = 1 - soft(grown) * shown * (1 - .72f * soft(open)); if (hidden > .004f) { veil.color = Color.argb((hidden * 255).toInt(), 0, 0, 0); c.drawRect(0f, 0f, wide, TALL, veil) }
    }

    /** Works out how soon to draw again, and lets the screen slow down when there's nothing to draw. */
    private fun next(want: Float, company: Boolean, now: Long) {
        var lively = now - touched < 1500 || reading != null && now - openedAt < 2500 || sweep < 1.4f || lit < 1 || change < 1 || wood.here && grown < 1
        for (o in ones) lively = lively || o.held || o.leaving || o.sent != 0 || o.drag != 0f || o.poke > 0 || o.read != (if (o === reading) 1f else 0f)
        val going = want > 0 || amp > 0 || night != (if (dark && look.night) 1f else 0f) || high > .003f && high < .997f || look.moving && company || reading != null || ones.any { it.tag < 1 || !look.moving && entering(it) }
        val p = if (lively) 120 else if (going) look.frames else 0
        if (p != pace) { pace = p; if (Build.VERSION.SDK_INT >= 35) requestedFrameRate = if (p == 0) REQUESTED_FRAME_RATE_CATEGORY_NO_PREFERENCE else p.toFloat(); onPace?.invoke(p) }
        removeCallbacks(again)
        when { p >= 120 -> postInvalidateOnAnimation(); p > 0 -> postDelayed(again, max(1L, 1000L / p - 5)); else -> postDelayed(again, 60_015 - System.currentTimeMillis() % 60_000) }
    }

    private fun entering(o: One) = o.swim.let { it.x < it.kind.back * it.size || it.x > wide - it.kind.back * it.size || it.y > TALL - 100 && it.kind == Kind.JELLY }

    /** Moves it on by a moment. False once it's gone for good. */
    private fun live(o: One, dt: Float, open: Float): Boolean {
        val here = o === reading; val s = o.swim
        if (o.sent != 0 || o.leaving) { o.out += dt / if (o.sent != 0) AWAY[o.kind.ordinal] else 2.4f; if (o.out >= 1) return false; s.idle(dt * if (o.sent != 0) 2.4f else 1f) }
        else if (here || o.held) s.idle(dt)
        else if (open < .02f && (look.moving || entering(o) && s.laps == 0)) s.step(dt * (1 + 2.2f * o.poke), look.speed, swimmers)
        o.poke = max(0f, o.poke - dt / 1.1f)
        o.read = ease(o.read, if (here) 1f else 0f, dt, if (here) 3.4f else 4.2f); o.push = ease(o.push, if (reading != null && !here) 1f else 0f, dt, 3.6f)
        if (o.kind == Kind.ANGLER) o.body = if (here) min(1f, o.body + dt * .8f) else if (entering(o)) o.body else min(1f, o.body + dt / 5)
        // Let go, and it swings back into place.
        if (!o.held && o.sent == 0 && (o.drag != 0f || o.spring != 0f)) { o.spring += (-90 * o.drag - 11 * o.spring) * dt; o.drag += o.spring * dt; if (abs(o.drag) < .3f && abs(o.spring) < 4) { o.drag = 0f; o.spring = 0f } }
        o.flip = ease(o.flip, if (!o.kind.turns) 1f else if (o.sent != 0) o.sent.toFloat() else if (here || o.read > .5f) 1f else s.dir.toFloat(), dt, 4f)
        return true
    }

    private fun draw(c: Canvas, o: One, cx: Float, cy: Float, level: Float, hue: Int, by: Float, shown: Float) {
        val s = o.swim; val k = o.kind; val e = soft(o.read); val wood = k.habitat == Habitat.WOOD
        val goalY = when (k) { Kind.JELLY -> 148f; Kind.STAG -> 252f; Kind.OWL, Kind.FOX -> 222f; Kind.WOLF, Kind.LYNX -> 214f; else -> 205f }
        // The others move aside while you read.
        val aside = if (o.push > 0) sign(s.x - wide * .3f).let { if (it == 0f) 1f else it } * 120 * o.push * o.push else 0f
        val still = !look.moving && !wood; o.x = lerp(s.x + aside + if (still) dx else 0f, wide * .215f + when (k) { Kind.COMET -> 118f; Kind.SQUID -> 34f; else -> 0f }, e) + o.drag; o.y = lerp(s.y + if (still) dy else 0f, goalY, e) - abs(o.drag) * .05f
        // Dimmer ones are darker, not see-through.
        val shine = if (wood) lerp(1.45f, 1f, e) * lerp(1f, lerp(.45f, 1f, look.nightLevel), night) else lerp(.52f + .48f * level, 1f, e) * lerp(lerp(.72f, 1f, unit((s.near - .74f) / .26f)), 1f, e) * lerp(1f, lerp(.45f, 1f, look.nightLevel), night)
        var a = shown * (1 - soft(o.push)); var tilt = s.pitch; var x = o.x; var y = o.y; var bodyA = o.body
        if (o.sent != 0 || o.leaving) {
            val q = o.out; val w = if (o.sent != 0) o.sent else 0; a *= 1 - soft((q - .55f) / .45f)
            if (o.sent != 0) when (k) {
                Kind.WHALE -> { x += w * 190 * q; y += 260 * q * q; tilt += 38 * soft(q * 1.4f) }
                Kind.MANTA -> { x += w * 640 * q * q; y -= 170 * q * q; tilt -= 26 * soft(q * 1.5f) }
                Kind.SQUID -> x += w * 1500 * q * q
                Kind.JELLY -> { x += w * 70 * q; y -= 60 * q + 380 * q * q }
                Kind.TURTLE -> { x += w * 560 * q * q; y += 50 * q; tilt += 9 * q }
                // Its light is the last thing to go.
                Kind.ANGLER -> { x += w * 90 * q; bodyA = 1 - soft(q * 1.9f); a = shown * (1 - soft((q - .75f) / .25f)) }
                Kind.COMET -> x += w * 1500 * q * q
                Kind.PROBE, Kind.ASTRONAUT, Kind.STATION -> { x += w * 620 * q * q; tilt += w * 130 * q * q }
                Kind.RINGED, Kind.GALAXY -> x += w * 480 * q * q
                Kind.OWL -> y -= 120 * q * q
                Kind.OTHER -> Unit
                else -> x += w * 700 * q * q
            }
        }
        if (look.nightShow == "nothing") a *= 1 - night
        if (a < .01f) return
        pic.colorFilter = o.tint.of(hue, by, o.poke * (1 - e) * .5f + o.poke * e * .18f, shine)
        val far = when (k) { Kind.STAG -> 1.24f; Kind.OTHER -> 2.5f; Kind.OWL -> 1.5f; Kind.FOX, Kind.WOLF, Kind.LYNX -> 1.46f; Kind.STATION, Kind.RINGED, Kind.GALAXY -> 1.7f; Kind.ASTRONAUT -> 1.8f; Kind.PROBE -> 1.45f; Kind.COMET -> 1.05f; Kind.WHALE -> 1.28f; else -> 1.55f * k.size }
        val size = lerp(s.size, far, e) * (1 + .05f * sin(o.poke * PI.toFloat()))
        if (wood) {
            // A touch lifts the face out of the dark for a moment.
            val seen = max(soft((o.read - .12f) / .88f), .30f * o.poke * (1 - e)) * a; val here = a * if (k == Kind.OTHER && o.sent != 0) 1 - soft(o.out * 1.6f) else 1f; o.lampX = x; o.lampY = y; o.lamp = here * (1 - e); c.save(); c.translate(x, y); c.rotate(tilt * (1 - .7f * e)); c.scale(size, size); if (e < 1) faces.body(c, k, here * (1 - e)); faces.draw(c, s, here, min(shine, 1f),  seen, unit(.5f + (cx - x) / 500), pic); c.restore(); return
        }
        if (!art.has(k)) return
        val turn = tilt * if (s.pitch > 180) 1f else 1f; val spin = lerp(turn, if (k.turns) 0f else if (abs(turn.mod(360f)) > 180) 360f + 0f * turn else 0f, e); val flip = if (abs(o.flip) < .06f) .06f * sign(o.flip + 1e-6f) else o.flip
        // Where the clock's light is, from its own point of view.
        val above = Math.toDegrees(atan2((y - cy).toDouble(), ((cx - x) * sign(flip)).toDouble())).toFloat()
        c.save(); c.translate(x, y); c.scale(flip * size, size); c.rotate(spin); art.draw(c, k, s.t, lerp(above, 58f, e) + spin, a, bodyA, pic); c.restore()
    }

    /** Forest names are made to fit between two trees, so that you can read them whenever somebody stops there. */
    private fun label(o: One, wood: Boolean) {
        fun cut(t: String, most: Float) = TextUtils.ellipsize(t, small, most * K, TextUtils.TruncateAt.END).toString()
        val all = o.mail.name.trim(); o.rest = ""; o.point = if (wood) 17f else 19f; small.textSize = o.point * K; o.name = cut(all, 210f)
        if (wood) {
            val at = all.indices.filter { all[it] == ' ' }.minByOrNull { abs(it - all.length / 2) }
            if (at != null && small.measureText(all) > GAP * K) { o.name = cut(all.take(at), 100f); o.rest = cut(all.drop(at + 1), 100f) } else o.name = cut(all, 100f)
            o.point = (o.point * min(1f, GAP * K / max(1f, max(small.measureText(o.name), small.measureText(o.rest))))).coerceAtLeast(12.5f); small.textSize = o.point * K
        }
        o.half = max(small.measureText(o.name), small.measureText(o.rest)) / 2 / K
    }

    private fun tag(c: Canvas, o: One, level: Float, open: Float, hue: Int, dt: Float, shown: Float) {
        val s = o.swim; val wood = o.kind.habitat == Habitat.WOOD
        if (o.named !== o.mail) { o.named = o.mail; label(o, wood) }
        small.textSize = o.point * K
        // While one is off the edge its name waits there, so you never miss that somebody's written.
        // In the forest it stays with the eyes instead, and goes behind the same trees.
        val x = if (wood) o.x else o.x.coerceIn(o.half + 14, max(o.half + 14, wide - o.half - 14)); val under = (o.y + o.kind.tag * lerp(1f, s.near, .6f) + 6).coerceIn(22f, TALL - 10)
        // A second line would be lost in the bushes, so then it goes above the eyes.
        val y = if (o.rest.isNotEmpty() && under > 318) o.y - 25 - o.point * 1.02f else under
        if (o.tagX.isNaN() || abs(x - o.tagX) > wide * .12f && !o.held) o.tag = 0f
        o.tagX = x; o.tag = min(1f, o.tag + dt / 1.2f)
        var a = (.72f + .28f * level) * (1 - unit(open * 2.4f)) * (1 - unit(o.out * 2.5f)) * o.tag * shown * lerp(1f, lerp(.4f, 1f, look.nightLevel), night)
        if (look.nightShow == "nothing") a *= 1 - night
        if (a < .01f) return
        small.color = blend(if (look.matching) hue else o.kind.ink, hue, night); small.alpha = (a * 255).toInt(); c.save(); c.scale(1 / K, 1 / K); c.drawText(o.name, x * K, y * K, small); if (o.rest.isNotEmpty()) c.drawText(o.rest, x * K, (y + o.point * 1.02f) * K, small); c.restore()
    }

    /** It's a new minute. */
    private fun tell(stamp: Long, gently: Boolean) {
        // The bright side of the black hole changes over from day to day, but only while nobody's looking.
        if (minute < 0 || lit < .01f) side = Roam.flipped(stamp)
        minute = stamp; val moved = trees(); for (o in ones) o.swim.trees = moved
        val now = Date(); val t = DateFormat.format(if (DateFormat.is24HourFormat(context)) "HH:mm" else "h:mm", now).toString()
        if (t != text) { before = text; text = t; change = if (gently && before.length == t.length) 0f else 1f }
        today = DateFormat.format(DateFormat.getBestDateTimePattern(resources.configuration.locales[0], "EEEEdMMMM"), now).toString()
    }

    private fun time(c: Canvas, x: Float, y: Float, size: Float, hue: Int, level: Float, open: Float) {
        val w = look.weight; var total = 0f; for (ch in text) total += numbers.step(w, ch); val k = lerp(if (look.world == World.FOREST) lerp(level, 1f, .35f * (1 - night)) else level, max(level, .75f * lerp(1f, .6f, night)), open); val line = y + size * .352f; var at = x - total * size / 2; val n = text.length
        for ((i, ch) in text.withIndex()) {
            // The numbers light up one after another, and any new light passes over them in turn.
            val on = soft(lit * 2.1f - i * .2f); val where = if (sweepWay > 0) i / (n - 1f) else 1 - i / (n - 1f); val shine = if (sweep < 1.4f) exp(-((where - sweep) / .20f).let { it * it }) * (1 - open) else 0f
            tintGlass(hue, shine); val a = min(1f, k + shine * .5f) * on * 255
            // The numbers let some light through, so whatever's behind them has to go first.
            if (solid) { val e = if (change < 1 && i < before.length && before[i] != ch) soft(change) else 1f; cover.alpha = (on * 255 * e).toInt(); numbers.draw(c, w, ch, at, line + (1 - e) * size * .10f, size, cover); if (e < 1) { cover.alpha = (on * 255 * (1 - e)).toInt(); numbers.draw(c, w, before[i], at, line - e * size * .10f, size, cover) } }
            if (change < 1 && i < before.length && before[i] != ch) { val e = soft(change); glass.alpha = (a * (1 - e)).toInt(); numbers.draw(c, w, before[i], at, line - e * size * .10f, size, glass); glass.alpha = (a * e).toInt(); numbers.draw(c, w, ch, at, line + (1 - e) * size * .10f, size, glass) }
            else { glass.alpha = a.toInt(); numbers.draw(c, w, ch, at, line, size, glass) }
            at += numbers.step(w, ch) * size
        }
        if (look.date && open < 1 && size > 60) { c.save(); c.scale(1 / K, 1 / K); small.textSize = 20 * K; small.color = hue; small.alpha = (k * 215 * (1 - open) * soft(lit * 2 - 1)).toInt(); c.drawText(today, x * K, (line + if (size < 100) 22 else 34) * K, small); c.restore() }
    }

    private fun letter(c: Canvas, o: One, hue: Int, a: Float) {
        val p = page ?: return; val left = wide * .445f; val room = 236 * K; val h = min(room, p.height.toFloat()); val top = (TALL * K - h) / 2 + 12 * K; scroll = scroll.coerceIn(0f, max(0f, p.height - room))
        val first = soft(a * 2.2f); medium.textSize = 23 * K; medium.color = blend(o.kind.ink, hue, night); medium.alpha = (first * 255).toInt(); c.drawText(TextUtils.ellipsize(o.mail.name, medium, wide * .36f * K, TextUtils.TruncateAt.END).toString(), left * K + (1 - first) * 14 * K, top - 16 * K, medium)
        body.color = blend(0xFFDCE3E7.toInt(), hue, night); val full = lerp(255f, 200f, night)
        if (a >= 1 || p.lineCount > 12) { body.alpha = (full * soft(a * 1.6f)).toInt(); c.save(); c.clipRect(left * K, top - 4 * K, wide * K, top + h + 4 * K); c.translate(left * K, top - scroll); p.draw(c); c.restore(); return }
        // Line by line, as though it were being told to you.
        for (i in 0 until p.lineCount) { val e = soft((a * 1.7f - .12f - i * .12f) / .6f); if (e <= 0) continue; body.alpha = (full * e).toInt(); c.save(); c.translate(left * K + (1 - e) * 18 * K, top); c.clipRect(0f, p.getLineTop(i).toFloat(), wide * K, p.getLineBottom(i).toFloat()); p.draw(c); c.restore() }
    }

    private fun blend(a: Int, b: Int, k: Float): Int = if (k <= 0) a else if (k >= 1) b else Color.rgb(lerp(Color.red(a).toFloat(), Color.red(b).toFloat(), k).toInt(), lerp(Color.green(a).toFloat(), Color.green(b).toFloat(), k).toInt(), lerp(Color.blue(a).toFloat(), Color.blue(b).toFloat(), k).toInt())

    private val m = FloatArray(20)
    /** Turns a picture of light (red for colour, green for white) into the clock's colour. */
    private fun tintGlass(hue: Int, gain: Float) {
        val g = (gain * 40).toInt() / 40f; if (hue == glassHue && g == glassGain) return
        glassHue = hue; glassGain = g; m.fill(0f); val white = lerp(1f, .25f, night)
        for (r in 0..2) { val h = (if (r == 0) Color.red(hue) else if (r == 1) Color.green(hue) else Color.blue(hue)) / 255f; m[r * 5] = h + (1 - h) * .75f * g * white; m[r * 5 + 1] = lerp(h, 1f, white) * (1 + .6f * g) }
        m[18] = 1f; glass.colorFilter = ColorMatrixColorFilter(ColorMatrix(m))
    }

    /** Shows a creature in one colour, by how bright each part of it is, and brighter while [gain] lasts. Black stays black. */
    private class Tint {
        private val m = FloatArray(20)
        private var hue = 0; private var by = -1f; private var by2 = 0f; private var last: ColorMatrixColorFilter? = null
        fun of(hue: Int, by: Float, gain: Float, shine: Float): ColorMatrixColorFilter? {
            // In steps too small to see, so that a new one isn't needed every time.
            val times = ((1 + gain * 1.4f) * shine * 64).toInt() / 64f; if (by <= 0 && times == 1f) return null
            if ((by <= 0 || hue == this.hue) && by == this.by && times == by2) return last
            this.hue = hue; this.by = by; by2 = times; m.fill(0f)
            for (r in 0..2) { val h = (if (r == 0) Color.red(hue) else if (r == 1) Color.green(hue) else Color.blue(hue)) / 255f; for (q in 0..2) m[r * 5 + q] = ((if (r == q) 1 - by else 0f) + by * 1.3f * h * LUM[q]) * times }
            m[18] = 1f; return ColorMatrixColorFilter(ColorMatrix(m)).also { last = it }
        }
    }

    // Touch

    private val slop = ViewConfiguration.get(context).scaledTouchSlop
    private var from: One? = null; private var downX = 0f; private var downY = 0f; private var lastY = 0f; private var moved = 0; private var speed: VelocityTracker? = null

    private fun under(px: Float, py: Float): One? {
        if (look.nightShow == "nothing" && night > .5f) return null
        val x = px / K; val y = py / K
        return ones.filter { it.sent == 0 && !it.leaving }.mapNotNull { o ->
            val s = o.swim; val z = s.size; val right = s.dir > 0 || !o.kind.turns; val l = if (right) s.kind.back else s.kind.front; val r = if (right) s.kind.front else s.kind.back
            val inBody = x in o.x - l * z - 14..o.x + r * z + 14 && y in o.y - s.kind.up * z - 14..o.y + s.kind.down * z + 14; val inName = abs(x - o.tagX) < max(56f, o.half + 16) && abs(y - (o.y + s.kind.tag).coerceIn(22f, TALL - 10)) < 26
            if (inBody || inName) o to hypot(x - o.x, y - o.y) else null
        }.minByOrNull { it.second }?.first
    }

    override fun performClick(): Boolean { super.performClick(); return true }

    override fun onTouchEvent(e: MotionEvent): Boolean {
        if (speed == null) speed = VelocityTracker.obtain(); speed?.addMovement(e); touched = SystemClock.uptimeMillis()
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN -> { downX = e.x; downY = e.y; lastY = e.y; moved = 0; from = reading ?: under(e.x, e.y); from?.let { if (it !== reading) { it.poke = max(it.poke, .5f); feel.tick() } }; for (o in ones) o.swim.watch(e.x / K, e.y / K) }
            MotionEvent.ACTION_MOVE -> {
                if (moved == 0 && hypot(e.x - downX, e.y - downY) > slop) { moved = if (abs(e.x - downX) > abs(e.y - downY)) 1 else 2; if (moved == 1) { from?.held = true; from?.past = false } }
                if (moved == 1) from?.let { it.drag = (e.x - downX) / K; val p = abs(it.drag) > 90; if (p != it.past) { it.past = p; feel.edge() } }
                if (moved == 2 && reading != null) { scroll -= e.y - lastY; openedAt = SystemClock.uptimeMillis() }
                for (o in ones) o.swim.watch(e.x / K, e.y / K)
                lastY = e.y
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                val o = from; speed?.computeCurrentVelocity(1000); val v = (speed?.xVelocity ?: 0f) / K; speed?.recycle(); speed = null; o?.held = false; from = null
                if (e.actionMasked == MotionEvent.ACTION_UP) when {
                    moved == 1 && o != null && (abs(o.drag) > 90 || abs(v) > 420 && v * o.drag > 0) -> dismiss(o, if (o.drag > 0) 1 else -1)
                    moved == 1 && o != null -> o.spring = v.coerceIn(-900f, 900f)
                    moved == 0 -> { performClick(); when { reading != null -> open(null); o != null -> open(o); else -> { feel.tick(); shimmer(if (e.x < width / 2) 1 else -1); for (q in ones) q.poke = max(q.poke, .3f); onDark?.invoke() } } }
                }
            }
        }
        wake(); return true
    }

    companion object {
        const val MOST = 8
        /** How wide a name can be and still fit between two trees. */
        private const val GAP = 62f
        private const val MOONLIGHT = 0xFFC4DAF2.toInt(); private const val PLAIN = 0xFFD6E2EC.toInt()
        private val SIZES = floatArrayOf(32f, 27f, 23f, 20f); private val LUM = floatArrayOf(.36f, .42f, .22f)
        /** How long each takes to go, in seconds, in the order that they're listed. */
        private val AWAY = Kind.entries.map { when (it) { Kind.SQUID -> .75f; Kind.COMET -> .8f; Kind.WHALE -> 2.2f; Kind.ANGLER, Kind.JELLY -> 1.9f; Kind.TURTLE, Kind.OTHER -> 1.6f; Kind.OWL, Kind.FOX, Kind.LYNX, Kind.WOLF, Kind.STAG -> .9f; else -> 1.4f } }.toFloatArray()
        val SAMPLES = listOf(
            Mail("sample:0", "Alex", listOf("Are you still up for Thursday?"), emptyList(), 0),
            Mail("sample:1", "Family group", listOf("Mum: Who has the big casserole dish?", "Sam: Asking for a friend who may have broken theirs."), emptyList(), 0),
            Mail("sample:2", "Calendar", listOf("Dentist\nTomorrow at 10:15"), emptyList(), 0),
            Mail("sample:3", "Parcels", listOf("Your parcel is out for delivery and should arrive before noon."), emptyList(), 0),
            Mail("sample:4", "Sam", listOf("Found your charger, it was in my coat the whole time"), emptyList(), 0),
            Mail("sample:5", "Library", listOf("Two of your books are due back on Friday."), emptyList(), 0),
        )
    }
}
