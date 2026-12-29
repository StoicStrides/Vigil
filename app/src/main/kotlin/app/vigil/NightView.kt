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
import kotlin.random.Random
import kotlin.math.sqrt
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
/** [picture] is for the one on the settings page, which only ever shows examples. */
class NightView(context: Context, examples: Boolean = false, private val picture: Boolean = false) : View(context) {
    /** Whether these are examples, instead of what's really waiting. The first real one to arrive puts a stop to them. */
    var demo = examples; private set
    /** Some examples for while the clock's being changed, if there's nobody else to look at. */
    private var lent = false; private val began = System.currentTimeMillis()
    fun lend(on: Boolean) { val was = lent; lent = on && !demo && Inbox.mail.isEmpty(); if (lent) samples = SAMPLES.take(4) else if (was) sync() }
    private class One(var mail: Mail, val swim: Swimmer) {
        val kind get() = swim.kind
        var read = 0f; var push = 0f
        /** How far it has been dragged, and how fast it's springing back. */
        var drag = 0f; var spring = 0f; var held = false; var past = false
        var flip = swim.dir.toFloat(); var tagX = Float.NaN; var tagY = 0f; var tag = 0f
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
        var name = ""; var rest = ""; var point = 19f; var half = 0f; var named: Mail? = null; var scale = 1f
        val tint = Tint()
        /** Whatever's been chosen for this person: their colour, how close they come, and whether the phone buzzes. */
        var ink = 0; var close = 1f; var buzz = false; var pace = 1f
        /** In the storm: its part of the sky, when it was last lit up, and which way the light came from. */
        var lean = -1f; var lane = Float.NaN; var space = 210f; var line = 0; var sharing = 1; var struck = -99f; var shot = 2; var side = 0f; var glow = 0f
    }

    private val store = Store.of(context)
    private var look = Look(store)
    private val feel = Feel(context)
    private val art = Art(context.assets) { wake() }
    private val faces = Faces(context.assets) { wake() }
    private val wood = Wood(context.assets) { wake() }; private var grown = 0f
    private val places = Places(context.assets) { wake() }
    private val numbers = Numbers(context.assets)
    private val wild = Wild(context.assets) { wake() }; private val face = Face(resources)
    private val bend by lazy { Sheet("bend", Fx.BEND) }; private val ripple by lazy { Sheet("ripple", Fx.RIPPLE) }; private val swell by lazy { Sheet("swell", Fx.SWELL) }; private val dust by lazy { Sheet("dust", Fx.DUST) }

    // Power

    private var raw: Charge? = null; private var charge: Charge? = null; private var cell = 0f; private var surged = -99f
    /** Told whenever the battery changes. [charging] going up is what sets off the light. */
    /** As full as it's allowed to get counts as full. */
    private fun fill() { charge = raw?.let { Charge(min(1f, it.level / look.full), it.charging, it.minutes) } }
    fun power(charged: Charge) { val was = charge; raw = charged; fill(); val c = charge!!; if (c.charging && was?.charging != true && look.surge) { surged = now; shimmer(1) }; if (was == null || was.charging != c.charging || abs(was.level - c.level) > .004f || was.minutes != c.minutes) wake() }
    /** The phone has been picked up off the charger. */
    fun startle() { if (look.wake) { for (o in ones) { o.poke = 1f; if (o.swim.wild) o.swim.startle(wide / 2, 220f) else o.swim.watch(wide / 2, 380f) }; feel.tick(); wake() } }

    // Little things

    /** Seconds since the clock opened. */
    private var now = 0f
    private val rings = ArrayDeque<FloatArray>(); private val sparks = ArrayDeque<FloatArray>(); private var fingerX = 0f; private var fingerY = 0f; private var meteor = 25f; private var visitor = -1f; private var stir = 0f
    private var nextFlash = 1.4f; private var turnOf = -1; private var sleep = 0L
    private val glint = Paint(Paint.ANTI_ALIAS_FLAG); private val hair = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
    private fun ring(x: Float, y: Float, much: Float) { if (look.wake) { rings += floatArrayOf(x, y, now, much); while (rings.size > 6) rings.removeFirst() } }
    private fun touchWater(x: Float, y: Float, moving: Boolean) {
        fingerX = x; fingerY = y; if (!look.wake) return
        when (look.world) {
            World.OCEAN -> for (i in 0 until if (moving) 3 else 9) { val a = Random.nextFloat() * 6.28f; val v = Random.nextFloat() * if (moving) 14 else 34; sparks += floatArrayOf(x + cos(a) * 4, y + sin(a) * 4, cos(a) * v, sin(a) * v, now, .5f + Random.nextFloat() * 1.3f, 1.1f + Random.nextFloat() * 1.6f); while (sparks.size > 170) sparks.removeFirst() }
            World.KOI, World.MARKS -> if (!moving || rings.isEmpty() || now - rings.last()[2] > .28f) { ring(x, y, if (moving) .5f else 1f); if (!moving) for (o in ones) if (hypot(o.swim.x - x, o.swim.y - y) < 170) o.swim.startle(x, y) }
            World.MOTHS -> if (!moving) for (o in ones) if (hypot(o.swim.x - x, o.swim.y - y) < 230) o.swim.startle(x, y)
            World.CLOUDS, World.GALE -> if (!moving) ones.filter { it.sent == 0 && !it.leaving }.minByOrNull { abs(it.lane - x) }?.let { if (now - it.struck > 1.2f) strike(it) }
            else -> Unit
        }
    }
    /** Lets something enormous go by, about one night in a hundred. There's nothing about this in the settings. */
    fun passBy() { visitor = 0f; dress(); wake() }

    /** While it's being changed, a finger moves the time and two change its size. */
    var editing = false; set(v) { field = v; if (!v) lifted = TALL; if (v) open(null); onPace?.invoke(120); pace = -1; wake() }
    /** Keeps the time and the date above the controls while they're being chosen, until a finger moves one of them. */
    var lifted = TALL; set(v) { field = v; wake() }
    /** The same, in the screen's own dots. */
    fun lift(to: Int) { lifted = if (editing && to > 0) (to / K).coerceIn(130f, TALL) else TALL }
    /** Told when a finger starts moving something, and when it lets go. */
    var onMove: ((Boolean) -> Unit)? = null
    /** Told when there's a tap anywhere but on the controls. */
    var onDone: (() -> Unit)? = null
    private var bottom = TALL; private fun moving(on: Boolean) { if (on) lifted = TALL; onMove?.invoke(on) }
    var onHold: (() -> Unit)? = null
    var onSwipe: ((Int) -> Unit)? = null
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
    private var minute = -1L; private var text = ""; private var before = ""; private var change = 1f; private var alarm = ""; private var hour = 0; private var shownH = 0; private var shownM = 0; private var beforeH = 0; private var beforeM = 0
    private var pace = -1

    private val small = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER; typeface = resources.getFont(R.font.saira_400); letterSpacing = .01f }
    private val medium = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { typeface = resources.getFont(R.font.saira_500) }
    private val body = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { typeface = resources.getFont(R.font.saira_300) }
    private val pic = Paint(Paint.FILTER_BITMAP_FLAG or Paint.ANTI_ALIAS_FLAG); private val plain = Paint(Paint.FILTER_BITMAP_FLAG); private val glass = Paint(Paint.FILTER_BITMAP_FLAG)
    private val cover = Paint(Paint.FILTER_BITMAP_FLAG).apply { colorFilter = PorterDuffColorFilter(Color.BLACK, PorterDuff.Mode.SRC_IN) }; private var solid = false
    /** How far the time has wandered, and which way round the black hole is. */
    private var dx = 0f; private var dy = 0f; private var side = false
    private var glassHue = 0; private var glassGain = -1f
    /** The small movements (water, the light on the charging line, the gas round the black hole) have a clock of their own, which slows to a stop before the screen rests and starts again as gently. */
    private var flow = 0f; private var alive = 1f; private val fade = Soft(); private val rowsA = FloatArray(9); private val rowsB = FloatArray(9)
    private val dates = Dates(resources.getFont(R.font.saira_200), resources.getFont(R.font.saira_400), resources.getFont(R.font.saira_500), resources.getFont(R.font.cormorant_300)); private var mins = 0.0
    private val again = Runnable { invalidate() }
    private val changed = SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
        if (key == "who") for (o in ones) store.person(o.mail.key, look.world.habitat)?.let { p -> o.ink = p.ink.takeIf { it != 0 } ?: o.kind.ink; o.close = when (p.near) { 1 -> 1.22f; -1 -> .80f; else -> 1f }; o.buzz = p.buzz; o.pace = paced(p.pace); o.swim.from = p.from }
        else if (key?.startsWith("dateStyle") == true) { look = Look(store); dates.set(Date(), look.dated, resources.configuration.locales[0]) }
        else if (key != "session" && key != "looks" && key != "wearing") { val was = look; look = Look(store); fill(); dates.set(Date(), look.dated, resources.configuration.locales[0]); for (o in ones) o.swim.bent = lens; if (look.world != was.world) { ones.clear(); reading = null; started = false; lit = 0f; rings.clear(); sparks.clear(); high = 1f; phase = look.colours.size - .6f; sync() }; if (was.busy != look.busy) sync(); if (demo) { shimmer(1); noticed = SystemClock.uptimeMillis() } }
        wake()
    }
    private val arrived: () -> Unit = { if (demo && Inbox.mail.any { it.time > began }) demo = false; if (Inbox.mail.isNotEmpty()) lent = false; sync() }

    /** How many times it has drawn, so that a test can check that it rests. */
    var drawn = 0; private set

    init { contentDescription = "Clock"; setBackgroundColor(Color.BLACK) }

    override fun onAttachedToWindow() { super.onAttachedToWindow(); look = Look(store); fill(); store.listen(changed); if (!picture) Inbox.watch(arrived) }
    override fun onDetachedFromWindow() { store.ignore(changed); Inbox.unwatch(arrived); removeCallbacks(again); super.onDetachedFromWindow() }
    override fun onVisibilityAggregated(visible: Boolean) { super.onVisibilityAggregated(visible); if (visible) { last = 0; pace = -1; seenAt = SystemClock.uptimeMillis(); if (isAttachedToWindow) sync(); wake() } else removeCallbacks(again) }
    override fun onSizeChanged(w: Int, h: Int, ow: Int, oh: Int) { K = h / TALL; wild.K = K; if (h > 0) { wide = w / K; ones.clear(); started = false; sync() } }

    /** Draws as soon as the screen is ready for another picture. */
    fun wake() { removeCallbacks(again); postInvalidateOnAnimation() }
    private fun shimmer(way: Int) { sweep = -.25f; sweepWay = way }

    // Who's here

    var samples: List<Mail> = emptyList(); set(v) { field = v; sync() }

    private fun sync() {
        if (height == 0) return
        places.show(look.world); wood.keep(look.world == World.FOREST)
        val all = (if (demo || lent) samples else Inbox.mail).mapNotNull { m -> kindOf(m)?.let { m to it } }
        val shown = all.takeLast(min(look.world.room, look.busy)); waiting = all.size - shown.size
        for (o in ones) if (!o.leaving && o.sent == 0 && shown.none { it.first.key == o.mail.key }) { o.leaving = true; if (reading == o) reading = null }
        for ((i, p) in shown.withIndex()) {
            val (m, kind) = p; val here = ones.firstOrNull { it.mail.key == m.key && !it.leaving && it.sent == 0 }
            if (here != null && here.kind == kind) { if (here.mail != m) { if (m.lines != here.mail.lines) { notice(here); here.poke = .6f }; here.mail = m; if (reading == here) lay() }; continue }
            here?.leaving = true; val who = if (m.key.startsWith("sample:")) null else store.person(m.key, look.world.habitat)
            val s = Swimmer(kind, look.world, wide); if (minute >= 0) s.trees = trees(); val others = ones.filter { !it.leaving && it.sent == 0 }.map { it.swim }; val o = One(m, s); o.ink = who?.ink?.takeIf { it != 0 } ?: kind.ink; o.buzz = who?.buzz == true; o.pace = paced(who?.pace ?: 0); s.from = who?.from ?: 0; s.bent = lens; o.close = when (who?.near ?: if (m.group) -1 else 0) { 1 -> 1.22f; -1 -> .80f; else -> 1f }; s.homeX = wide / 2 + look.atX; s.homeY = look.world.clock.first + look.atY; s.homeW = 2.35f * look.world.clock.second * look.clockSize
            if (started) { s.arrive(others); if (kind == Kind.ANGLER) o.body = 0f; notice(o); if (o.buzz) feel.meet(kind) else feel.arrive(kind); if (look.world.habitat == Habitat.STORM) nextFlash = now + .3f } else s.scatter(others, (i + .7f) / (shown.size + .4f))
            o.flip = s.dir.toFloat(); ones += o
        }
        started = true; val kinds = ones.map { it.kind }.toSet(); art.keep(kinds.filter { it.habitat != Habitat.WOOD }.toSet()); faces.keep(kinds.filter { it.habitat == Habitat.WOOD }.toSet()); dress(); wake()
    }

    /** Asks for the pictures that the moths, the pond and the storm need. */
    /** Counts from nearly nothing again. A number this size gets coarser as it grows, and after a day or two of the clock being on, everything would move in steps. */
    private fun rewind() {
        val by = (now / WHOLE).toInt() * WHOLE; now -= by; surged -= by; nextFlash -= by; for (o in ones) o.struck -= by; for (q in rings) q[2] -= by; for (q in sparks) q[4] -= by
    }

    private fun dress() {
        val sky = ones.filter { it.kind.habitat == Habitat.STORM }.flatMap { o -> listOf(scene(o.kind, o.shot)) + if (o === reading) listOf(scene(o.kind, 2)) else emptyList() }.toSet()
        wild.keep(look.world, ones.map { it.kind }.filter { it.habitat == look.world.habitat }.toSet(), sky + if (visitor >= 0) setOf(VISITOR) else emptySet())
    }
    private fun scene(k: Kind, shot: Int) = "storm/${if (look.world == World.GALE) "sea" else "sky"}_${k.id}_$shot"
    /** Lets the lightning show one of them. */
    private fun strike(o: One) { if (!wild.has(scene(o.kind, o.shot))) { nextFlash = now + .3f; return }; o.struck = now; o.side = Random.nextFloat() * 56 - 28; nextFlash = now + (5.5f + Random.nextFloat() * 5) / max(.4f, look.speed) }

    private fun notice(o: One) { noticed = SystemClock.uptimeMillis(); shimmer(if (o.swim.x < wide / 2) 1 else -1); for (q in ones) if (q !== o) q.swim.watch(if (o.swim.dir > 0) 0f else wide, 200f) }
    private fun kindOf(m: Mail) = if (m.key.startsWith("sample:")) look.world.kinds[m.key.substringAfter(':').toInt() % 6] else store.creature(m.key, m.name, look.world.habitat)

    private fun dismiss(o: One, way: Int) {
        o.sent = way; o.held = false; o.swim.face(way); if (reading == o) reading = null; feel.leave(o.kind); touched = SystemClock.uptimeMillis()
        if (demo || lent) samples = samples.filter { it.key != o.mail.key } else Inbox.clear(o.mail); wake()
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
        for (size in SIZES) { body.textSize = size * look.textSize * K; page = StaticLayout.Builder.obtain(words, 0, words.length, body, w).setLineSpacing(0f, .87f).setIncludePad(false).setBreakStrategy(Layout.BREAK_STRATEGY_BALANCED).build(); if (page!!.height <= 236 * K) break }
    }

    // Drawing

    private fun ease(a: Float, b: Float, dt: Float, k: Float) = (a + (b - a) * (1 - exp(-dt * k))).let { if (abs(it - b) < .003f) b else it }
    private fun soft(v: Float) = unit(v).let { it * it * (3 - 2 * it) }

    override fun onDraw(c: Canvas) {
        val clock = SystemClock.uptimeMillis(); val dt = if (last == 0L) 0f else min(.1f, (clock - last) / 1000f); this.now += if (last == 0L) 0f else min(20f, (clock - last) / 1000f); last = clock; drawn++; sleep = 0; if (this.now > (if (ones.isEmpty() && rings.isEmpty()) 3600f else 14_400f)) rewind()
        if (reading != null && clock - openedAt > 45_000) reading = null
        val want = when (look.pulse) { "always" -> 1f; "off" -> 0f; else -> if (clock - noticed < 20_000) 1f else 0f }
        amp = ease(amp, want, dt, .9f); phase += dt / look.breath * amp
        night = ease(night, if (dark && look.night) 1f else 0f, dt, 1.2f); lit = min(1f, lit + dt / 1.9f); if (sweep < 1.4f) sweep += dt * 1.15f
        fade.next(); val gentle = gentle(); alive = ease(alive, if (gentle) 1f else 0f, dt, 1.1f); if (!gentle && alive < .004f) alive = 0f else if (gentle && alive > .996f) alive = 1f; flow = (flow + dt * alive).mod(WHOLE); place = (place + dt * alive).mod(Places.ROUND)
        var open = 0f; for (o in ones) open = max(open, o.read); val world = look.world; val hole = world == World.HOLE

        // The battery, and how brightly the scene burns if that's what shows it.
        val since = now - surged; val ch = charge; val shows = ch != null && look.power != Power.OFF && when (look.powerWhen) { "charging" -> ch.charging; "low" -> ch.level < .2f && !ch.charging; "touch" -> clock - touched < 6000; else -> true } || editing && ch != null && look.power != Power.OFF
        cell = ease(cell, if (shows) 1f else 0f, dt, 2.4f); val full = (ch?.level ?: 1f) * if (since < 3.4f) lerp(.06f, 1f, soft(since / 2.8f)) else 1f
        val burn = if (look.power == Power.SCENE) lerp(1f, lerp(.42f, 1.18f, full), cell) else 1f; val flare = if (since < 4) exp(-((since - 1.2f) / .9f).let { it * it }) else 0f

        // The clock's colour and how bright it is.
        val hues = look.colours; val i = floor(phase).toInt(); val f = phase - i; val off = look.pulse == "off"
        val lift = look.darkest + (look.brightest - look.darkest) * (.5f - .5f * cos(f * 2 * PI.toFloat()))
        var level = if (off) lerp(look.steady, lift, amp) else lerp(look.darkest, lift, amp)
        level *= lerp(1f, lerp(.5f, 1f, look.nightLevel), night)
        // At rest it settles back to the colour that it's known by.
        val tone = if (off) hues.last() else blend(hues.last(), blend(hues[(i - 1).mod(hues.size)], hues[i.mod(hues.size)], 1 - (1 - unit(f / .22f)).let { it * it * it }), amp)
        val hue = blend(tone, look.nightColour, night)

        val company = ones.any { !it.leaving && it.sent == 0 }; high = ease(high, if (company || !world.lifts) 0f else 1f, dt, 1.4f)
        val stamp = System.currentTimeMillis() / 60_000; if (stamp != minute) tell(stamp, dt > 0 && pace > 0)
        change = min(1f, change + dt / if (look.turn == "dust") 1.7f else .7f)
        // The great moth and the black hole sink back into the dark while nobody's written, which is most of the time.
        val stirs = if (ones.any { it.sent == 0 && !it.leaving }) 1f else 0f; stir = if (abs(stir - stirs) < .01f) stirs else ease(stir, stirs, dt, .7f)
        // It wanders, too slowly to see, which protects the screen.
        // It goes by the moment rather than the minute, so that it's always moving and never hops.
        mins = System.currentTimeMillis() / 60_000.0
        val home = world.clock; val style = look.style; val (sx, sy) = Roam.scene(look.drift, hole); val low = if (world == World.GALE) 244f else if (world == World.CLOUDS) 350f else TALL; val room = min(low, bottom)
        val under = (if (look.power != Power.OFF && look.power in UNDER) max(24f, home.second * look.clockSize * .20f) else 0f) + (if (alarm.isNotEmpty()) 24f else 0f) + if (look.date && look.dateAt == "under" && look.dateY < 40) 6 + dates.tall(dateZ()) else 0f
        // Small enough to be seen whole above the controls, for as long as they're there.
        val tall = (if (style == Style.STACKED) .72f else .40f) + style.foot; val fits = if (bottom < TALL) ((bottom - 14 - under) / (home.second * look.clockSize * style.fit * tall)).coerceIn(.3f, 1f) else 1f
        val across = home.second * look.clockSize * fits; val z0 = across * style.fit
        val reach = Roam.time(look.drift, mins, wide / 2 + look.atX, lerp(home.first, 196f, if (look.drift == "all") 0f else high) + look.atY, face.half(style, look.power == Power.ORBIT) * z0, z0 * if (style == Style.STACKED) .72f else .40f, z0 * style.foot + under, wide, room, hole)
        val restX = reach.first; val restY = reach.second; dx = Roam.x(mins) * sx; dy = Roam.y(mins) * sy; if (world == World.FOREST) trees().let { t -> for (o in ones) o.swim.trees = t }
        val cx = lerp(restX, wide - 78, soft(open)); val cy = lerp(restY, 52f, soft(open)); val size = lerp(across, 52f, soft(open)); clockAt[0] = cx; clockAt[1] = cy; clockAt[2] = size

        if (company && look.moving && world.habitat == Habitat.STORM && reading == null && now > nextFlash) { val up = ones.filter { it.sent == 0 && !it.leaving }; turnOf = (turnOf + 1).mod(up.size); strike(up[turnOf]) }
        swimmers.clear(); for (o in ones) if (!o.leaving && o.sent == 0) { swimmers += o.swim; if (o.swim.wild) { o.swim.homeX = restX; o.swim.homeY = restY; o.swim.homeW = 2.35f * home.second * look.clockSize } }
        var n = 0; val many = ones.size
        while (n < ones.size) { val o = ones[n]; if (live(o, dt, open)) n++ else ones.removeAt(n) }
        if (ones.size != many && world.habitat.ordinal >= Habitat.MOTH.ordinal) dress()

        c.save(); c.scale(K, K); solid = true
        val by = if (look.matching) 1f else night; val shown = soft((lit - .25f) / .6f)
        if (visitor >= 0) pass(c, dt, hue, by, shown * (1 - soft(open)))
        val bending = hole && look.bend && ones.isNotEmpty(); val everyone: (Canvas) -> Unit = { q -> for (o in ones) if (o.swim.near < .8f) draw(q, o, cx, cy, level, hue, by, shown); for (o in ones) if (o.swim.near >= .8f) draw(q, o, cx, cy, level, hue, by, shown); for (o in ones) tag(q, o, level, open, hue, dt, shown) }
        // Behind the black hole, so that its gravity gets hold of their light on the way.
        if (bending) { bend.shader.setFloatUniform("hole", wide / 2 + dx, 192 + dy); bend.shader.setFloatUniform("much", Fx.PULL * (1 - soft(open))); if (open < .98f) bend.draw(c, K, wide) { q -> everyone(q); shoot(q, dt, open) } else everyone(c) }
        if (hole || world == World.ORBIT) {
            glassRows(rowsB, hue); Tint.rows(rowsA, hue, by, 1f); val hour = (System.currentTimeMillis() + java.util.TimeZone.getDefault().getOffset(System.currentTimeMillis())).mod(86_400_000L) / 3_600_000f
            places.draw(c, fade, K, wide, place, dx, dy, min(1f, level * burn + .4f * flare), (1 - soft(open)) * shown * min(1f, burn) * (if (hole) lerp(.8f, 1f, stir) else 1f), side, if (look.daylight) Sky.dark(hour) else 1f, rowsA, rowsB)
        }
        // Everybody passes behind the time, names and all, so there's always a clock to read.
        when {
            bending -> Unit
            world == World.FOREST -> { forest(c, dt, cx, cy, level, hue, by, shown, open, burn); for (o in ones) if (o.read >= .02f) { draw(c, o, cx, cy, level, hue, by, shown); tag(c, o, level, open, hue, dt, shown) } }
            world == World.GREAT -> great(c, dt, level, hue, by, shown, open, burn)
            else -> everyone(c)
        }
        if (!bending && world.habitat == Habitat.SPACE) shoot(c, dt, open)
        if (world == World.KOI) { val k = shown * lerp(1f, .3f, soft(open)); val dim = lerp(1f, lerp(.5f, 1f, look.nightLevel), night); veil.colorFilter = padTint.of(hue, by, 0f, .60f * k * dim * burn); lilyTint.of(hue, by, 0f, .66f * k * dim * burn).let { hair2.colorFilter = it }; wild.pads(c, wide, flow, dx, dy, veil, hair2) { x, y -> push(x, y) }; veil.colorFilter = null }
        if (world.habitat == Habitat.POND) circles(c, hue, by, 1 - .6f * soft(open))
        if (world == World.OCEAN) glimmer(c, dt, hue, by)
        if (since < 3 && look.surge) { val e = since / 3; hair.color = hue; hair.alpha = (150 * (1 - e) * (1 - e) * (1 - open)).toInt(); hair.strokeWidth = 1.5f; for (q in 0..1) { val rr = size * .7f + (since - q * .35f).coerceAtLeast(0f) * 230; c.drawOval(cx - rr, cy - rr * .6f, cx + rr, cy + rr * .6f, hair) } }
        if (world == World.GALE && open < .9f) { swell.shader.setFloatUniform("t", flow); swell.shader.setFloatUniform("alive", alive); swell.shader.setFloatUniform("foot", cy + size * .36f); swell.shader.setFloatUniform("much", .30f * (1 - soft(open)) * shown); swell.draw(c, K, wide) { q -> time(q, cx, cy, size, hue, level, open, 1f, false) } }
        val fill = if (look.power == Power.FILL) lerp(1f, full, cell) else 1f; val bright = if (world.habitat == Habitat.SEA || world.habitat == Habitat.STORM || world == World.DEEP || world == World.MOTHS) level * lerp(1f, burn, .8f) else level
        val wet = rings.isNotEmpty() && world.habitat == Habitat.POND && open < .5f; val face: (Canvas) -> Unit = { q -> time(q, cx, cy, size, hue, min(1f, bright + .35f * flare), open, fill, true); if (ch != null && cell > .01f && open < 1) around(q, Charge(full, ch.charging, ch.minutes), cx, cy, size, blend(Color.BLACK, hue, min(1f, bright) * cell * (1 - open)), open) }
        if (wet) { val a = FloatArray(24); rings.forEachIndexed { j, q -> a[j * 4] = q[0]; a[j * 4 + 1] = q[1]; a[j * 4 + 2] = now - q[2]; a[j * 4 + 3] = q[3] }; ripple.shader.setFloatUniform("ring", a); ripple.shader.setIntUniform("n", rings.size); ripple.draw(c, K, wide, face) } else face(c)
        c.restore()
        if (waiting > 0 && open < 1) { small.textSize = 17 * K; small.color = hue; small.alpha = (130 * (1 - open)).toInt(); c.drawText("+$waiting more", (wide - 84 + dx * .5f) * K, (32 + dy * .4f) * K, small) }
        reading?.let { if (it.read > .25f) letter(c, it, hue, unit((it.read - .25f) / .75f)) }
        next(want, company, clock)
    }
    private val clockAt = floatArrayOf(440f, 196f, 170f); private val padTint = Tint(); private val lilyTint = Tint(); private val hair2 = Paint(Paint.FILTER_BITMAP_FLAG); 

    /** The battery and the small print, underneath the time or around it. */
    private fun around(c: Canvas, ch: Charge, x: Float, y: Float, z: Float, colour: Int, open: Float) { val s = look.style; face.power(c, if (look.power == Power.COLON && !s.dots) Power.LINE else look.power, s, ch, x, y, z * s.fit, s.foot, colour, wide, dx, dy, flow, alive) }

    /** A shooting star, once in a while, but only when something else is moving already. */
    private fun shoot(c: Canvas, dt: Float, open: Float) {
        if (!look.meteors || !look.moving || open > .1f) return; meteor -= dt; if (meteor < -1.2f) { meteor = 35 + Random.nextFloat() * 70; return }; if (meteor > 0) return
        val r = Random(minute * 7 + turnOf); val way = if (r.nextBoolean()) 1 else -1; val x0 = wide * (.15f + .7f * r.nextFloat()); val y0 = 16 + 90 * r.nextFloat(); val t = -meteor * 1.1f
        for (i in 0 until 26) { val u = t - i * .011f; if (u < 0 || u > 1) continue; glint.color = blend(Color.WHITE, look.nightColour, night); glint.alpha = (210 * (1 - i / 26f) * sin(PI.toFloat() * u)).toInt(); c.drawCircle(x0 + way * u * 330, y0 + u * 150, 1.35f * (1 - i / 32f), glint) }
    }
    /** What lights up in the sea wherever you touch it. */
    private fun glimmer(c: Canvas, dt: Float, hue: Int, by: Float) {
        while (sparks.isNotEmpty() && now - sparks.first()[4] > 2.8f) sparks.removeFirst()
        for (p in sparks) { val u = (now - p[4]) / p[6]; if (u > 1) continue; p[0] += p[2] * dt; p[1] += p[3] * dt - 2 * dt; p[2] *= 1 - 1.6f * dt; p[3] *= 1 - 1.6f * dt; glint.color = blend(PLANKTON, hue, by); glint.alpha = (235 * (1 - u) * (1 - u) * (.6f + .4f * sin(now * 9 + p[5] * 20))).toInt().coerceIn(0, 255); c.drawCircle(p[0], p[1], p[5] * (1 - .4f * u), glint) }
    }
    /** The rings themselves, as thin lines on the water. */
    private fun circles(c: Canvas, hue: Int, by: Float, much: Float) {
        while (rings.isNotEmpty() && now - rings.first()[2] > 4.5f) rings.removeFirst()
        hair.color = blend(WATER, hue, by); hair.strokeWidth = 1.1f
        for (q in rings) { val t = now - q[2]; for (j in 0 until 3) { val r = (t - j * .32f) * 74; if (r < 2) continue; hair.alpha = (90 * q[3] * much * (1 - t / 4.5f).coerceAtLeast(0f).let { it * sqrt(it) } / (1 + j * .6f)).toInt(); c.drawCircle(q[0], q[1], r, hair) } }
    }
    private fun push(x: Float, y: Float): Pair<Float, Float> { var ox = 0f; var oy = 0f; for (q in rings) { val t = now - q[2]; val ex = x - q[0]; val ey = y - q[1]; val d = hypot(ex, ey) + 1; val f = t * 74 - 24; val w = (d - f) / 34; if (abs(w) < 3) { val m = 7.5f * q[3] * exp(-w * w) * sin((d - f) * .16f) * (1 - t / 4.5f); ox += ex / d * m; oy += ey / d * m } }; return ox to oy }

    private fun pass(c: Canvas, dt: Float, hue: Int, by: Float, much: Float) { visitor += dt / 74; if (visitor > 1) { visitor = -1f; dress(); return }; wild.storm(c, fade, VISITOR, lerp(-430f, wide + 430, visitor), blend(DEEP, hue, by), .11f * much * soft(visitor * 7) * soft((1 - visitor) * 7)) }

    /** The great moth. It fills the screen and more, so it's drawn once and everybody is somewhere on it. */
    private fun great(c: Canvas, dt: Float, level: Float, hue: Int, by: Float, shown: Float, open: Float, burn: Float) {
        val me = ones.maxByOrNull { it.read }?.takeIf { it.read > 0 }; val e = soft(me?.read ?: 0f); val eye = Wild.EYES[(me?.swim?.slot ?: 0) % 4]; val breath = 1 - .022f * (1 + sin(flow * .55f)); val z = 520 * lerp(1f, 1.9f, e)
        val ox = lerp(wide / 2 + dx * .7f, wide * .215f - eye.first * breath * z, e) + (me?.drag ?: 0f) * e; val oy = lerp(212 + dy * .6f, 200 - eye.second * z, e); val dim = lerp(1f, lerp(.45f, 1f, look.nightLevel), night) * shown;         // It sinks back into the dark while nobody's written, which is most of the time.
        val base = lerp(.21f, .07f, soft(open)) * lerp(.5f, 1f, stir) * dim * burn
        Tint.rows(rowsA, hue, by, base); Tint.rows(rowsB, hue, by, base * 1.35f); c.save(); c.translate(ox, oy); c.scale(z / 100, z / 100); wild.great(c, fade, breath, z / 100, rowsA, rowsB); c.restore()
        for (o in ones) {
            val s = o.swim; val at = Wild.EYES[s.slot % 4]; o.x = ox + at.first * breath * z; o.y = oy + at.second * z; o.glow = ease(o.glow, 1f, dt, 1.1f); val gone = if (o.sent != 0 || o.leaving) soft(o.out) else 0f
            val a = o.glow * (1 - gone) * (1 - soft(o.push)) * (if (look.nightShow == "nothing") 1 - night else 1f); val swell = lerp(.80f + .20f * sin(flow * .42f + s.slot * 1.9f), 1f, soft(o.read)); val blink = ((now * .19f + s.slot * .37f).mod(1f) / .045f).let { if (it < 1) sin(it * PI.toFloat()) else 0f }
            // It looks at your finger, for as long as it's there.
            val seen = if (SystemClock.uptimeMillis() - touched < 1700) 1f else 0f; val d = hypot(fingerX - o.x, fingerY - o.y) + 1; o.lampX = ease(o.lampX, seen * (fingerX - o.x) / d, dt, 5f); o.lampY = ease(o.lampY, seen * (fingerY - o.y) / d, dt, 5f)
            pic.colorFilter = eyeTint(o, hue, by, swell * dim * (1 + .5f * o.poke * (1 - e))); pic.alpha = (a * 255).toInt(); wild.eye(c, s.slot % 4, o.x, o.y, z, o.lampX, o.lampY, max(blink, gone), pic, swell, blend(Color.WHITE, hue, by * .85f)); pic.alpha = 255
        }
        for (o in ones) tag(c, o, level, open, hue, dt, shown)
    }
    /** The eyes are lit in the colour of whoever's waiting. */
    private fun eyeTint(o: One, hue: Int, by: Float, shine: Float): ColorMatrixColorFilter { val k = blend(o.ink, hue, by); val r = Color.red(k) / 255f; val g = Color.green(k) / 255f; val b = Color.blue(k) / 255f; val m = .62f * shine; val q = .38f * shine * (1 - by)
        return ColorMatrixColorFilter(floatArrayOf(r * LUM[0] * 1.7f * m + q, r * LUM[1] * 1.7f * m, r * LUM[2] * 1.7f * m, 0f, 0f, g * LUM[0] * 1.7f * m, g * LUM[1] * 1.7f * m + q, g * LUM[2] * 1.7f * m, 0f, 0f, b * LUM[0] * 1.7f * m, b * LUM[1] * 1.7f * m, b * LUM[2] * 1.7f * m + q, 0f, 0f, 0f, 0f, 0f, 1f, 0f)) }

    private val veil = Paint()
    private fun trees() = Roam.x(System.currentTimeMillis() / 60_000.0) * Wood.room(wide) * if (look.drift == "just") .4f else 1f
    /** The trees, whoever's between them, and the light from their eyes on the bark. Names go in and out of the trees with the eyes that they belong to. */
    private fun forest(c: Canvas, dt: Float, cx: Float, cy: Float, level: Float, hue: Int, by: Float, shown: Float, open: Float, burn: Float) {
        if (wood.here) grown = min(1f, grown + dt / 1.6f)
        var far = false; var near = false; for (o in ones) if (o.read < .02f) if (o.kind.behind) far = true else near = true
        val dim = lerp(1f, lerp(.5f, 1f, look.nightLevel), night); wood.begin(look.moon * dim * burn * if (look.realMoon) lerp(.45f, 1.25f, Sky.moon(minute)) else 1f, blend(MOONLIGHT, look.nightColour, night), far, near)
        for (o in ones) if (o.read < .02f) wood.add(o.lampX, o.lampY, blend(if (look.eyeLight == "plain") PLAIN else o.ink, hue, by), o.lamp * (1 - .88f * o.swim.shut) * (1 + .5f * o.poke) * dim * if (o.kind == Kind.OTHER) .45f else .84f, o.kind.behind)
        val shift = trees()
        wood.draw(c, 0, K, wide, shift); for (o in ones) if (o.read < .02f && o.kind.behind) { draw(c, o, cx, cy, level, hue, by, shown); tag(c, o, level, open, hue, dt, shown) }
        wood.draw(c, 1, K, wide, shift); for (o in ones) if (o.read < .02f && !o.kind.behind) { draw(c, o, cx, cy, level, hue, by, shown); tag(c, o, level, open, hue, dt, shown) }
        wood.draw(c, 2, K, wide, shift)
        val hidden = 1 - soft(grown) * shown * (1 - .72f * soft(open)); if (hidden > .004f) { veil.color = Color.argb((hidden * 255).toInt(), 0, 0, 0); c.drawRect(0f, 0f, wide, TALL, veil) }
    }

    /** Whether the small movements should be going on: while somebody's here, or all the time if you'd rather. */
    private fun gentle() = look.idle == "always" || look.idle == "charging" && charge?.charging == true || look.moving && (reading != null || ones.any { it.sent == 0 && !it.leaving }) || turns()
    /** The black hole's gas goes on turning by itself on the charger, and for a couple of minutes after a touch when it isn't. */
    private fun turns() = look.world == World.HOLE && look.swirl && look.moving && (editing || charge?.charging == true || near())
    private fun near() = SystemClock.uptimeMillis() - max(touched, seenAt) < 120_000
    private var seenAt = SystemClock.uptimeMillis()
    /** Whether there's anything of that sort to see. */
    private fun small() = look.world == World.GALE || look.world == World.HOLE || look.world == World.GREAT || look.world == World.KOI || cell > .01f && (look.power == Power.LINE && charge?.charging == true || look.power == Power.STARS || look.power == Power.TIDE || look.power == Power.FILL)
    /** Works out how soon to draw again, and lets the screen slow down when there's nothing to draw. */
    private fun next(want: Float, company: Boolean, clock: Long) {
        var lively = clock - touched < 1500 || bottom != lifted || reading != null && clock - openedAt < 2500 || sweep < 1.4f || lit < 1 || change < 1 || wood.here && grown < 1 || now - surged < 3.6f || sparks.isNotEmpty()
        for (o in ones) lively = lively || o.held || o.leaving || o.sent != 0 || o.drag != 0f || o.poke > 0 || o.read != (if (o === reading) 1f else 0f)
        val settling = want > 0 || amp > 0 || night != (if (dark && look.night) 1f else 0f) || high > .003f && high < .997f || cell > .003f && cell < .997f || rings.isNotEmpty() || visitor >= 0 || (look.world == World.GREAT || look.world == World.HOLE) && (stir > 0 && stir < 1 || (stir > .5f) != ones.any { it.sent == 0 && !it.leaving }) || look.powerWhen == "touch" && look.power != Power.OFF && clock - touched < 7000
        // The storm is dark most of the time, and then there's nothing to draw at all until the next flash.
        val storm = look.world.habitat == Habitat.STORM; val busy = if (storm) ones.any { now - it.struck < Wild.DARK || it.tag < 1 } else look.moving && company || ones.any { it.tag < 1 || !look.moving && entering(it) }
        val still = small() && (gentle() || alive > 0); val going = settling || busy || reading != null || still
        // Moths that have settled only breathe, which doesn't need every frame that the screen has.
        val calm = !settling && reading == null && look.world.habitat == Habitat.MOTH && ones.none { it.swim.flying } && !still
        val p = if (lively) 120 else if (going) (if (calm) min(look.frames, 30) else if (still && !settling && !busy && reading == null) min(look.frames, if (look.world == World.HOLE && !near()) 30 else 60) else look.frames) else 0
        if (p != pace) { pace = p; if (Build.VERSION.SDK_INT >= 35) requestedFrameRate = if (p == 0) REQUESTED_FRAME_RATE_CATEGORY_NO_PREFERENCE else p.toFloat(); onPace?.invoke(if (editing) 120 else p) }
        removeCallbacks(again); var rest = 60_015 - System.currentTimeMillis() % 60_000
        // One dot at a time.
        rest = min(rest, Roam.dot(look.drift))
        if (storm && company && look.moving) rest = min(rest, max(30L, ((nextFlash - now) * 1000).toLong()))
        if (look.seconds) rest = min(rest, 1005 - System.currentTimeMillis() % 1000)
        when { p >= 120 -> postInvalidateOnAnimation(); p > 0 -> postDelayed(again, max(1L, 1000L / p - 5)); else -> postDelayed(again, rest) }
    }

    private fun entering(o: One) = !o.swim.wild && o.swim.let { it.x < it.kind.back * it.size || it.x > wide - it.kind.back * it.size || it.y > TALL - 100 && it.kind == Kind.JELLY }

    /** With gravity on, whatever you swipe away goes into the black hole. */
    private fun falls(o: One) = o.sent != 0 && look.world == World.HOLE && look.bend

    /** Moves it on by a moment. False once it's gone for good. */
    private fun live(o: One, dt: Float, open: Float): Boolean {
        val here = o === reading; val s = o.swim
        if (o.sent != 0 || o.leaving) { o.out += dt / if (falls(o)) 3.4f else if (o.sent != 0) AWAY[o.kind.ordinal] else 2.4f; if (o.out >= 1) return false; s.idle(dt * if (o.sent != 0) 2.4f else 1f) }
        else if (here || o.held) s.idle(dt)
        else if (s.wild && !look.moving) s.idle(dt * .0001f)
        else if (open < .02f && (look.moving || entering(o) && s.laps == 0)) s.step(dt * (1 + 2.2f * o.poke), look.speed * o.pace, swimmers)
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
        if (s.wild) { wild(c, o, cx, cy, hue, by, shown); return }
        val goalY = when (k) { Kind.JELLY -> 148f; Kind.STAG -> 252f; Kind.OWL, Kind.FOX -> 222f; Kind.WOLF, Kind.LYNX -> 214f; else -> 205f }
        // The others move aside while you read.
        val aside = if (o.push > 0) sign(s.x - wide * .3f).let { if (it == 0f) 1f else it } * 120 * o.push * o.push else 0f
        val still = !look.moving && !wood; o.x = lerp(s.x + aside + if (still) dx else 0f, wide * .215f + when (k) { Kind.COMET -> 118f; Kind.SQUID -> 34f; else -> 0f }, e) + o.drag; o.y = lerp(s.y + if (still) dy else 0f, goalY, e) - abs(o.drag) * .05f
        // Dimmer ones are darker, not see-through.
        val shine = if (wood) lerp(1.45f, 1f, e) * lerp(1f, lerp(.45f, 1f, look.nightLevel), night) else lerp(.52f + .48f * level, 1f, e) * lerp(lerp(.72f, 1f, unit((s.near - .74f) / .26f)), 1f, e) * lerp(1f, lerp(.45f, 1f, look.nightLevel), night)
        var a = shown * (1 - soft(o.push)); var tilt = s.pitch; var x = o.x; var y = o.y; var bodyA = o.body
        var red = 0f; var pull = 1f; var thin = 1f; val hx = wide / 2 + dx; val hy = 192 + dy
        if (falls(o)) {
            // Round and in, stretched towards the middle, its light getting redder and slower until it stops.
            val q = soft(o.out); val th = atan2(y - hy, x - hx) + 5.4f * q * q; val far = hypot(x - hx, y - hy) * (1 - q * .87f); x = hx + cos(th) * far * 1.12f; y = hy + sin(th) * far * lerp(1f, .8f, q); pull = 1 + 2.7f * q * q; thin = 1 - .8f * q; red = q; a *= 1 - soft((o.out - .74f) / .26f); o.x = x; o.y = y
        } else if (o.sent != 0 || o.leaving) {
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
        if (k.habitat == Habitat.SEA && look.wake && k != Kind.WHALE && e < 1) for (q in swimmers) if (q.kind == Kind.WHALE) { val d = hypot(q.x - x, q.y - y); y += (1 - e) * 9 * exp(-d * d / 42000) * sin(now * 1.05f - d * .016f) }
        pic.colorFilter = if (red > 0) o.tint.of(FALLING, red, 0f, shine * (1 - .35f * red)) else o.tint.of(hue, by, o.poke * (1 - e) * .5f + o.poke * e * .18f, shine)
        val far = when (k) { Kind.STAG -> 1.24f; Kind.OTHER -> 2.5f; Kind.OWL -> 1.5f; Kind.FOX, Kind.WOLF, Kind.LYNX -> 1.46f; Kind.STATION, Kind.RINGED, Kind.GALAXY -> 1.7f; Kind.ASTRONAUT -> 1.8f; Kind.PROBE -> 1.45f; Kind.COMET -> 1.05f; Kind.WHALE -> 1.28f; else -> 1.55f * k.size }
        val size = lerp(s.size * o.close, far, e) * (1 + .05f * sin(o.poke * PI.toFloat()))
        if (wood) {
            // A touch lifts the face out of the dark for a moment.
            val seen = max(soft((o.read - .12f) / .88f), .30f * o.poke * (1 - e)) * a; val here = a * if (k == Kind.OTHER && o.sent != 0) 1 - soft(o.out * 1.6f) else 1f; o.lampX = x; o.lampY = y; o.lamp = here * (1 - e); c.save(); c.translate(x, y); c.rotate(tilt * (1 - .7f * e)); c.scale(size, size); if (e < 1) faces.body(c, k, here * (1 - e)); faces.draw(c, s, here, min(shine, 1f),  seen, unit(.5f + (cx - x) / 500), pic); c.restore(); return
        }
        if (!art.has(k)) return
        val turn = tilt * if (s.pitch > 180) 1f else 1f; val spin = lerp(turn, if (k.turns) 0f else if (abs(turn.mod(360f)) > 180) 360f + 0f * turn else 0f, e); val flip = if (abs(o.flip) < .06f) .06f * sign(o.flip + 1e-6f) else o.flip
        // Where the clock's light is, from its own point of view.
        val above = Math.toDegrees(atan2((y - cy).toDouble(), ((cx - x) * sign(flip)).toDouble())).toFloat()
        c.save(); c.translate(x, y); if (red > 0) { val to = Math.toDegrees(atan2(hy - y, hx - x).toDouble()).toFloat(); c.rotate(to); c.scale(pull, thin); c.rotate(-to) }; c.scale(flip * size, size); c.rotate(spin); art.draw(c, k, s.t, lerp(above, 58f, e) + spin, a, bodyA, pic); c.restore()
    }

    /** The moths, the koi and the giants. */
    private fun wild(c: Canvas, o: One, cx: Float, cy: Float, hue: Int, by: Float, shown: Float) {
        val s = o.swim; val k = o.kind; val e = soft(o.read); val world = look.world; val still = if (look.moving) 0f else 1f; val low = lerp(1f, lerp(.45f, 1f, look.nightLevel), night); val out = if (o.sent != 0 || o.leaving) o.out else 0f; val w = o.sent
        if (k.habitat == Habitat.STORM) {
            val up = ones.filter { it.sent == 0 && !it.leaving }; val i = up.indexOf(o); if (i >= 0) {
                // Names share out the whole width. If that leaves too little for each, they take turns on two lines.
                val each = (wide - 24) / up.size; val lines = if (each < 118) 2 else 1; val space = min(210f, each * lines - 20); o.line = i % lines; o.sharing = up.size; if (abs(space - o.space) > .5f) { o.space = space; label(o, false) }
                val want = 12 + each * (i + .5f); o.lane = if (o.lane.isNaN()) want else o.lane + (want - o.lane) * .06f
            }
            val t = now - o.struck; val name = scene(k, if (e > .02f) 2 else o.shot); val held = .70f + .05f * sin(now * 1.3f) + .09f * sin(now * 3.7f) * sin(now * .9f)
            var v = Wild.glow(t) * (1 - e) * (1 - soft(o.push)) + e * held; if (o.sent != 0) v = max(v * (1 - out), .9f * Wild.glow(out * 3.2f)) * (1 - soft((out - .7f) / .3f)) else if (o.leaving) v *= 1 - soft(out)
            if (look.nightShow == "nothing") v *= 1 - night; o.glow = v; o.x = lerp(o.lane.coerceIn(212f, wide - 212) + o.side * .6f + min(max(t, 0f), 6f) * 3, wide * .215f, e) + o.drag * lerp(.5f, 1f, e); o.y = 214f; val ink = blend(o.ink, hue, by)
            wild.storm(c, fade, name, o.x, ink, v * .88f * shown * low); if (world == World.GALE && o.shot < 2 && t > .1f && t < 1.1f && e < .02f) wild.bolt(c, o.x - 710 + if (o.shot == 0) 450 else 950, (o.struck * 97).toInt(), blend(BOLT, hue, by), unit(1.15f - t) * .92f * shown * low)
            // Once it's gone dark again, it gets ready to be seen from somewhere else.
            if (t > Wild.DARK && t < 60 && o.shot >= 0) { val q = Random.nextInt(3); o.struck = -99f; if (q != o.shot) { o.shot = q; dress() } }
            return
        }
        if (!wild.ready(world, k)) return
        val aside = if (o.push > 0) sign(s.x - wide * .3f).let { if (it == 0f) 1f else it } * 120 * o.push * o.push else 0f; var a = shown * (1 - soft(o.push)) * if (look.nightShow == "nothing") 1 - night else 1f
        if (k.habitat == Habitat.MOTH) {
            var x = lerp(s.x + aside, wide * .215f, e) + o.drag; var y = lerp(s.y, 198f, e) - abs(o.drag) * .05f; var turn = s.heading * (1 - e) + .05f * sin(now * .5f) * e; var open = s.open
            if (o.sent != 0) { x += w * 640 * out * out; y -= 230 * out * out + 12 * sin(out * 40); turn = lerp(turn, w * 1.1f, soft(out * 2.4f)); open = .30f + .70f * abs(cos(out * 62)); a *= 1 - soft((out - .7f) / .3f) } else if (o.leaving) a *= 1 - soft(out)
            // The time is the only light there is, so they're dark until they come close to it.
            val bx = max(0f, abs(x - cx) - s.homeW * .45f); val gy = max(0f, abs(y - cy) - 50); val near = lerp(.13f + .92f / (1 + ((bx * bx + gy * gy) / 5200)), 1.08f, e); o.glow = near; o.x = x; o.y = y; if (a < .01f) return
            val z = lerp(s.size * o.close, 1.62f, e) * (1 + .05f * sin(o.poke * PI.toFloat())); pic.colorFilter = o.tint.of(hue, by, o.poke * (1 - e) * .3f, near * low); pic.alpha = (a * 255).toInt()
            c.save(); c.translate(x, y); c.rotate(Math.toDegrees(turn.toDouble()).toFloat()); c.scale(z, z); wild.moth(c, k, open, z, pic); c.restore(); pic.alpha = 255; return
        }
        val marks = world == World.MARKS; val long = (if (marks) 262f else 194f) * s.size * o.close; val aim = -.42f; val head = s.heading + atan2(sin(aim - s.heading), cos(aim - s.heading)) * e + if (o.held) .0f else 0f
        var x = lerp(s.x + aside + dx * still, wide * .207f, e) + o.drag; var y = lerp(s.y + dy * still, 210f, e) - abs(o.drag) * .05f; var h = head; var size = lerp(long, 330f, e); var beat = s.sway; var much = lerp(.20f, .16f, e)
        // It turns over, dives, and leaves a ring where it was.
        if (o.sent != 0) { if (out < .06f && o.glow != -1f) { ring(x, y, 1f); o.glow = -1f }; h += w * 1.5f * soft(out); x += w * 330 * out * out + 40 * cos(h) * out; y += 60 * out * out; size *= 1 - .45f * soft(out); beat += out * 26; much = .34f; a *= 1 - soft((out - .35f) / .65f) } else if (o.leaving) { size *= 1 - .3f * out; a *= 1 - soft(out) }
        o.x = x - cos(h) * size * .10f; o.y = y - sin(h) * size * .10f; if (a < .01f) return; val d = hypot(s.x - cx, (s.y - cy) * 1.3f)
        // Deeper water further from the light.
        val shine = lerp(if (marks) .92f else .46f + .42f * exp(-d * d / 52000), 1f, e); pic.colorFilter = o.tint.of(hue, by, o.poke * (1 - e) * .3f, shine * low); pic.alpha = (a * 255).toInt(); wild.koi(c, k, marks, x, y, h, size, lerp(s.curve * 1.3f, .22f, e), beat, much, pic); pic.alpha = 255
    }

    /** Forest names are made to fit between two trees, so that you can read them whenever somebody stops there. */
    private fun label(o: One, wood: Boolean) {
        fun cut(t: String, most: Float) = TextUtils.ellipsize(t, small, most * K, TextUtils.TruncateAt.END).toString()
        val all = o.mail.name.trim(); o.rest = ""; o.point = (if (wood) 17f else 19f) * look.textSize; small.textSize = o.point * K; val storm = o.kind.habitat == Habitat.STORM
        // In a storm it gets smaller first, and only what still won't fit beside its neighbours is cut short.
        if (storm) { o.point = (o.point * min(1f, .98f * o.space * K / max(1f, small.measureText(all)))).coerceAtLeast(13f); small.textSize = o.point * K }
        o.name = cut(all, if (storm) o.space else 210f)
        if (wood) {
            val at = all.indices.filter { all[it] == ' ' }.minByOrNull { abs(it - all.length / 2) }
            if (at != null && small.measureText(all) > GAP * K) { o.name = cut(all.take(at), 100f); o.rest = cut(all.drop(at + 1), 100f) } else o.name = cut(all, 100f)
            o.point = (o.point * min(1f, GAP * K / max(1f, max(small.measureText(o.name), small.measureText(o.rest))))).coerceAtLeast(12.5f); small.textSize = o.point * K
        }
        o.half = max(small.measureText(o.name), small.measureText(o.rest)) / 2 / K
    }

    /** The colour of somebody's name or message, whichever way it has been set. */
    private fun ink(choice: Int, o: One, hue: Int) = when (choice) { 0 -> if (look.matching) hue else o.ink; 1 -> hue; 2 -> SOFT_WHITE; else -> choice }

    private fun tag(c: Canvas, o: One, level: Float, open: Float, hue: Int, dt: Float, shown: Float) {
        val s = o.swim; val wood = o.kind.habitat == Habitat.WOOD
        if (o.named !== o.mail || o.scale != look.textSize) { o.named = o.mail; o.scale = look.textSize; label(o, wood) }
        small.textSize = o.point * K
        // While one is off the edge its name waits there, so you never miss that somebody's written.
        // In the forest it stays with the eyes instead, and goes behind the same trees.
        val habitat = o.kind.habitat; val x = if (wood) o.x else (if (habitat == Habitat.STORM && !o.lane.isNaN()) o.lane + o.side * .3f / max(2, o.sharing) + dx * .2f else o.x).let { val m = o.half + if (lens) 42 else 14; it.coerceIn(m, max(m, wide - m)) }; val under = (o.y + o.kind.tag * lerp(1f, s.near, .6f) + 6).coerceIn(22f, TALL - 10)
        // A second line would be lost in the bushes, so then it goes above the eyes.
        var y = if (o.rest.isNotEmpty() && under > 318) o.y - 25 - o.point * 1.02f else under
        when (habitat) {
            Habitat.STORM -> y = (if (look.world == World.GALE) 252f else 372f) + dy * .45f - 23 * o.line
            Habitat.POND -> y = (o.y + 32 + 58 * abs(sin(s.heading)) * o.close).coerceIn(22f, TALL - 12)
            Habitat.MOTH -> { val z = s.size * o.close; val below = if (look.world == World.GREAT) (if (s.slot < 2) -1f else 1f) else if (o.y < s.homeY) -1f else 1f; o.lean += (below - o.lean) * min(1f, dt * 2.2f); y = (o.y + if (look.world == World.GREAT) (if (o.lean < 0) -56f else 68f) else lerp(-78f, 90f, (o.lean + 1) / 2) * z / .85f).coerceIn(20f, TALL - 12) }
            // Always on the outside, where it's bent the least.
            else -> if (lens) { o.lean += ((if (o.y < 192 + dy) -1f else 1f) - o.lean) * min(1f, dt * 2.2f); y = o.y + 34 * o.lean + 4 }
        }
        o.tagY = y
        if (o.tagX.isNaN() || abs(x - o.tagX) > wide * .12f && !o.held) o.tag = 0f
        o.tagX = x; o.tag = min(1f, o.tag + dt / 1.2f)
        var a = (.72f + .28f * level) * (1 - unit(open * 2.4f)) * (1 - unit(o.out * 2.5f)) * o.tag * shown * lerp(1f, lerp(.4f, 1f, look.nightLevel), night)
        if (habitat == Habitat.STORM) a *= lerp(.42f, 1f, unit(o.glow * 1.5f)) else if (look.world == World.MOTHS) a *= lerp(.55f, 1f, unit(o.glow))
        if (look.nightShow == "nothing") a *= 1 - night
        if (falls(o)) a *= 1 - unit(o.out * 1.2f)
        if (a < .01f) return
        small.color = blend(ink(look.nameInk, o, hue), hue, night); small.alpha = (a * 255).toInt(); c.save(); c.scale(1 / K, 1 / K); c.drawText(o.name, x * K, y * K, small); if (o.rest.isNotEmpty()) c.drawText(o.rest, x * K, (y + o.point * 1.02f) * K, small); c.restore()
    }

    /** It's a new minute. */
    private fun tell(stamp: Long, gently: Boolean) {
        // The bright side of the black hole changes over from day to day, but only while nobody's looking.
        if (minute < 0 || lit < .01f) side = Roam.flipped(stamp)
        minute = stamp; val moved = trees(); for (o in ones) o.swim.trees = moved
        val now = Date(); val cal = java.util.Calendar.getInstance(); hour = cal.get(java.util.Calendar.HOUR_OF_DAY); val m = cal.get(java.util.Calendar.MINUTE)
        if (!demo) { if (m == 0) store.onTheHour(hour); if (m == 7 && (hour == 23 || hour < 4) && Sky.rare((stamp + 720) / 1440) && (stamp / 60) % 5 == 2L) post { passBy() } }
        if (m == 0) for (o in ones) o.swim.nod()
        val t = DateFormat.format(if (DateFormat.is24HourFormat(context)) "HH:mm" else "h:mm", now).toString()
        if (t != text) { before = text; beforeH = shownH; beforeM = shownM; text = t; shownH = hour; shownM = m; change = if (gently && before.length == t.length) 0f else 1f }
        dates.set(now, look.dated, resources.configuration.locales[0])
        alarm = if (!look.alarm) "" else runCatching { context.getSystemService(android.app.AlarmManager::class.java).nextAlarmClock?.triggerTime }.getOrNull()?.takeIf { it - now.time < 86_400_000L * 2 }?.let { DateFormat.format(if (DateFormat.is24HourFormat(context)) "EEE HH:mm" else "EEE h:mm a", Date(it)).toString() }.orEmpty()
    }

    /** The time, in whichever style it has. [fill] is how far up it's lit, and [front] is false for its reflection. */
    private fun time(c: Canvas, x: Float, y: Float, size: Float, hue: Int, level: Float, open: Float, fill: Float, front: Boolean) {
        val style = look.style; val k = lerp(if (look.world == World.FOREST) lerp(level, 1f, .35f * (1 - night)) else level, max(level, .75f * lerp(1f, .6f, night)), open)
        if (style == Style.GLASS) { if (fill < 1) { glass(c, x, y, size, hue, k * .26f, open, front); c.save(); c.clipRect(-100f, face.cut(y, size, fill, flow), wide + 100, TALL * 2); glass(c, x, y, size, hue, k, open, false); c.restore() } else glass(c, x, y, size, hue, k, open, front) }
        else {
            val z = size * lerp(style.fit, min(style.fit, .8f), open); val on = soft(lit * 1.6f - .3f); val full = DateFormat.is24HourFormat(context); val sweepUp = if (sweep < 1.4f) exp(-((sweep - .5f) / .45f).let { it * it }) * .35f * (1 - open) else 0f; val colour = blend(Color.BLACK, hue, min(1f, k + sweepUp) * on)
            face.column = if (look.power == Power.COLON && cell > .5f && open < .5f && front) (charge?.level ?: 1f) * if (now - surged < 3.4f) soft((now - surged) / 2.8f) else 1f else -1f; face.dots = if (look.seconds && System.currentTimeMillis() / 1000 % 2 == 1L) .38f else 1f
            val e = soft(change); if (e >= 1) face.time(c, style, shownH, shownM, full, x, y, z, colour, fill, flow)
            else if (look.turn == "dust" && front) { dust.shader.setFloatUniform("gone", change); dust.draw(c, K, wide) { q -> face.time(q, style, beforeH, beforeM, full, x, y, z, colour, fill, flow) }; if (e > .45f) face.time(c, style, shownH, shownM, full, x, y, z, blend(Color.BLACK, colour, (e - .45f) / .55f), fill, flow) }
            // There's never a moment with both of them there.
            else if (e < .5f) face.time(c, style, beforeH, beforeM, full, x, y + if (look.turn == "fade") 0f else -e * size * .08f, z, blend(Color.BLACK, colour, 1 - 2 * e), fill, flow) else face.time(c, style, shownH, shownM, full, x, y + if (look.turn == "fade") 0f else (1 - e) * size * .08f, z, blend(Color.BLACK, colour, 2 * e - 1), fill, flow)
        }
        if (front && open < 1 && size >= 40) written(c, x, y, size, hue, k * (1 - open) * soft(lit * 2 - 1))
    }

    private fun dateZ() = 19f * look.dateSize
    /** The date and the next alarm. Anywhere that isn't by the time, the date wanders by itself. */
    private fun written(c: Canvas, x: Float, y: Float, size: Float, hue: Int, k: Float) {
        val small = this.small; val at = look.dateAt; val style = look.style; val near = look.dateX == 0f && look.dateY == 0f; var below = y + size * style.fit * style.foot + (if (cell > .1f && look.power in UNDER) max(24f, size * .20f) else 0f) + if (size < 100) 0f else 4f
        fun line(t: String) { c.save(); c.scale(1 / K, 1 / K); small.textSize = 19 * K * look.textSize; small.color = hue; small.alpha = (k * 215).toInt(); c.drawText(t, x * K, (below + 13) * K, small); c.restore(); below += 24 }
        if (look.date) {
            val z = dateZ(); val half = dates.half(z, look.dateFace); val tall = dates.tall(z); val ink = blend(if (look.dateInk <= 1 && look.dateInk >= 0) hue else if (look.dateInk == 2) SOFT_WHITE else look.dateInk, hue, night)
            val px: Float; val py: Float
            if (at == "under" || at == "above") { px = x; py = if (at == "under") below else y - size * style.fit * (if (style == Style.STACKED) .82f else if (style == Style.DAY) .64f else .46f) - tall - 4; if (at == "under" && near) below += tall + 6 }
            else { val (mx, my) = if (look.drift == "just") 7f to 5f else if (look.drift == "little") 20f to 11f else 60f to 26f; val rx = (Roam.x(mins + 37) + 1) * mx; val ry = (Roam.y(mins + 19) + 1) * my; px = if (at[1] == 'l') 26 + half + rx else wide - 26 - half - rx; py = if (at[0] == 't') 18 + ry else TALL - 18 - tall - ry }
            val inX = min(half + 6, wide / 2); dates.draw(c, (px + look.dateX).coerceIn(inX, wide - inX), (py + look.dateY).coerceIn(5f, max(5f, bottom - tall - 5)), z, look.dateFace, ink, k * .84f)
        }
        if (alarm.isNotEmpty()) line("Alarm $alarm")
    }


    private fun glass(c: Canvas, x: Float, y: Float, size: Float, hue: Int, k: Float, open: Float, front: Boolean) {
        val w = look.weight; var total = 0f; for (ch in text) total += numbers.step(w, ch); val line = y + size * .352f; var at = x - total * size / 2; val n = text.length; val turn = look.turn; val e = soft(change)
        val dusty = turn == "dust" && change < 1 && front; if (dusty) { dust.shader.setFloatUniform("gone", change); dust.draw(c, K, wide) { q -> var p = at; for ((i, ch) in text.withIndex()) { if (i < before.length && before[i] != ch) { tintGlass(hue, 0f); this.glass.alpha = (k * 255).toInt(); numbers.draw(q, w, before[i], p, line, size, this.glass) }; p += numbers.step(w, ch) * size } } }
        for ((i, ch) in text.withIndex()) {
            // The numbers light up one after another, and any new light passes over them in turn.
            val on = soft(lit * 2.1f - i * .2f); val where = if (sweepWay > 0) i / (n - 1f) else 1 - i / (n - 1f); val shine = if (sweep < 1.4f) exp(-((where - sweep) / .20f).let { it * it }) * (1 - open) else 0f
            val beat = if (ch == ':' && look.seconds && System.currentTimeMillis() / 1000 % 2 == 1L) .38f else 1f; val step = numbers.step(w, ch) * size
            if (ch == ':' && look.power == Power.COLON && cell > .5f && open < .5f && front) { val col = blend(Color.BLACK, hue, min(1f, k + shine * .5f) * on); face.colon(c, at + step / 2, line, size, col, (charge?.level ?: 1f) * if (now - surged < 3.4f) soft((now - surged) / 2.8f) else 1f); at += step; continue }
            tintGlass(hue, shine); val a = min(1f, k + shine * .5f) * on * beat * 255; val new = change < 1 && i < before.length && before[i] != ch
            // How far the old one and the new one are from where they belong.
            val go = when (turn) { "roll" -> -e * size * .10f; "sink" -> e * size * .22f; else -> 0f }; val come = when (turn) { "roll" -> (1 - e) * size * .10f; "sink" -> -(1 - e) * size * .05f; else -> 0f }
            // The numbers let some light through, so whatever's behind them has to go first.
            if (solid && front) { cover.alpha = (on * 255 * if (new) e else 1f).toInt(); numbers.draw(c, w, ch, at, line + if (new) come else 0f, size, cover); if (new && !dusty) { cover.alpha = (on * 255 * (1 - e)).toInt(); numbers.draw(c, w, before[i], at, line + go, size, cover) } }
            if (new) { if (!dusty) { this.glass.alpha = (a * (1 - e)).toInt(); numbers.draw(c, w, before[i], at, line + go, size, this.glass) }; this.glass.alpha = (a * if (dusty) soft((change - .4f) / .6f) else e).toInt(); numbers.draw(c, w, ch, at, line + come, size, this.glass) }
            else { this.glass.alpha = a.toInt(); numbers.draw(c, w, ch, at, line, size, this.glass) }
            at += step
        }
    }

    private fun letter(c: Canvas, o: One, hue: Int, a: Float) {
        val p = page ?: return; val left = wide * .445f; val room = 236 * K; val h = min(room, p.height.toFloat()); val top = (TALL * K - h) / 2 + 12 * K; scroll = scroll.coerceIn(0f, max(0f, p.height - room))
        val first = soft(a * 2.2f); medium.textSize = 23 * K; medium.color = blend(if (look.nameInk == 2) SOFT_WHITE else ink(look.nameInk, o, hue), hue, night); medium.alpha = (first * 255).toInt(); c.drawText(TextUtils.ellipsize(o.mail.name, medium, wide * .36f * K, TextUtils.TruncateAt.END).toString(), left * K + (1 - first) * 14 * K, top - 16 * K, medium)
        body.color = blend(ink(look.textInk, o, hue), hue, night); val full = lerp(255f, 200f, night)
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

    private fun glassRows(out: FloatArray, hue: Int) { val white = lerp(1f, .25f, night); for (r in 0..2) { val h = (if (r == 0) Color.red(hue) else if (r == 1) Color.green(hue) else Color.blue(hue)) / 255f; out[r * 3] = h; out[r * 3 + 1] = lerp(h, 1f, white); out[r * 3 + 2] = 0f } }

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
        companion object {
            /** The same, for things drawn smoothly. */
            fun rows(out: FloatArray, hue: Int, by: Float, shine: Float) { for (r in 0..2) { val h = (if (r == 0) Color.red(hue) else if (r == 1) Color.green(hue) else Color.blue(hue)) / 255f; for (q in 0..2) out[r * 3 + q] = ((if (r == q) 1 - by else 0f) + by * 1.3f * h * LUM[q]) * shine } }
        }
    }

    // Touch

    private val slop = ViewConfiguration.get(context).scaledTouchSlop
    private var from: One? = null; private var downX = 0f; private var downY = 0f; private var lastY = 0f; private var moved = 0; private var speed: VelocityTracker? = null

    private val lens get() = look.world == World.HOLE && look.bend
    private fun under(px: Float, py: Float): One? {
        if (look.nightShow == "nothing" && night > .5f) return null
        var x = px / K; var y = py / K
        // What's seen here has come from somewhere nearer the middle.
        if (lens) { val hx = x - wide / 2 - dx; val hy = y - 192 - dy; val far = hx * hx + hy * hy; if (far < 9216) return null; val k = 1 - Fx.PULL / far; x = wide / 2 + dx + hx * k; y = 192 + dy + hy * k }
        if (look.world.habitat == Habitat.STORM) return ones.filter { it.sent == 0 && !it.leaving && abs(it.lane - x) < max(40f, it.half + 14) && y > (if (look.world == World.GALE) 205 else 300) || now - it.struck < 3.5f && abs(it.x - x) < 100 && it.sent == 0 && !it.leaving }.minByOrNull { abs(it.lane - x) }
        if (look.world == World.GREAT) return ones.filter { it.sent == 0 && !it.leaving && hypot(it.x - x, it.y - y) < 76 }.minByOrNull { hypot(it.x - x, it.y - y) }
        return ones.filter { it.sent == 0 && !it.leaving }.mapNotNull { o ->
            val s = o.swim; val z = s.size; val right = s.dir > 0 || !o.kind.turns; val l = if (right) s.kind.back else s.kind.front; val r = if (right) s.kind.front else s.kind.back
            val inBody = x in o.x - l * z - 14..o.x + r * z + 14 && y in o.y - s.kind.up * z - 14..o.y + s.kind.down * z + 14; val inName = abs(x - o.tagX) < max(56f, o.half + 16) && abs(y - if (lens) o.tagY else (o.y + s.kind.tag).coerceIn(22f, TALL - 10)) < 26
            if (inBody || inName) o to hypot(x - o.x, y - o.y) else null
        }.minByOrNull { it.second }?.first
    }

    override fun performClick(): Boolean { super.performClick(); return true }

    private val hold = Runnable { if (moved == 0 && reading == null) { moved = 3; from?.held = false; from = null; feel.press(); onHold?.invoke() } }
    private var spread = 0f; private var wasSize = 0; private var wasX = 0; private var wasY = 0; private var pinched = false; private var onDate = false; private var wasDX = 0; private var wasDY = 0
    /** One finger moves the time and two change how big it is. Near the middle it settles into place. */
    private fun adjust(e: MotionEvent) {
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN -> { downX = e.x; downY = e.y; wasX = store.atX; wasY = store.atY; wasDX = store.dateX; wasDY = store.dateY; pinched = false; moved = 0; val px = e.x / K; val py = e.y / K; onDate = look.date && dates.box.let { px > it.left - 18 && px < it.right + 18 && py > it.top - 12 && py < it.bottom + 14 } }
            MotionEvent.ACTION_POINTER_DOWN -> { spread = hypot(e.getX(0) - e.getX(1), e.getY(0) - e.getY(1)); wasSize = if (onDate) store.dateSize else store.clockSize; pinched = true; moving(true) }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> if (moved != 0 || pinched) moving(false) else if (e.actionMasked == MotionEvent.ACTION_UP && hypot(e.x - downX, e.y - downY) <= slop) { feel.tick(); onDone?.invoke() }
            MotionEvent.ACTION_MOVE -> if (pinched) { if (e.pointerCount > 1 && spread > 0) (wasSize * hypot(e.getX(0) - e.getX(1), e.getY(0) - e.getY(1)) / spread).toInt().let { if (onDate) it.coerceIn(60, 300).let { v -> if (v != store.dateSize) store.dateSize = v } else it.coerceIn(50, 170).let { v -> if (v != store.clockSize) store.clockSize = v } } } else if (onDate && (moved != 0 || hypot(e.x - downX, e.y - downY) > slop)) {
                if (moved == 0) moving(true); moved = 1; val x = (wasDX + (e.x - downX) / K).toInt().coerceIn(-900, 900).let { if (abs(it) < 9) 0 else it }; val y = (wasDY + (e.y - downY) / K).toInt().coerceIn(-400, 400).let { if (abs(it) < 7) 0 else it }
                if (x != store.dateX || y != store.dateY) { if (x == 0 && store.dateX != 0 || y == 0 && store.dateY != 0) feel.edge(); store.dateX = x; store.dateY = y }
            } else if (moved != 0 || hypot(e.x - downX, e.y - downY) > slop) {
                if (moved == 0) moving(true); moved = 1; val x = (wasX + (e.x - downX) / K).toInt().coerceIn(-300, 300).let { if (abs(it) < 9) 0 else it }; val y = (wasY + (e.y - downY) / K).toInt().coerceIn(-150, 170).let { if (abs(it) < 7) 0 else it }
                if (x != store.atX || y != store.atY) { if (x == 0 && store.atX != 0 || y == 0 && store.atY != 0) feel.edge(); store.atX = x; store.atY = y }
            }
        }
    }

    override fun onTouchEvent(e: MotionEvent): Boolean {
        if (editing) { touched = SystemClock.uptimeMillis(); adjust(e); wake(); return true }
        if (speed == null) speed = VelocityTracker.obtain(); speed?.addMovement(e); touched = SystemClock.uptimeMillis()
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN -> { downX = e.x; downY = e.y; lastY = e.y; moved = 0; from = reading ?: under(e.x, e.y); from?.let { if (it !== reading) { it.poke = max(it.poke, .5f); feel.tick() } }; for (o in ones) o.swim.watch(e.x / K, e.y / K); if (from == null) touchWater(e.x / K, e.y / K, false) else { fingerX = e.x / K; fingerY = e.y / K }; removeCallbacks(hold); if (reading == null) postDelayed(hold, 520) }
            MotionEvent.ACTION_MOVE -> {
                if (moved == 0 && hypot(e.x - downX, e.y - downY) > slop) { removeCallbacks(hold); moved = if (abs(e.x - downX) > abs(e.y - downY)) 1 else 2; if (moved == 1) { from?.held = true; from?.past = false } }
                if (moved == 1) from?.let { it.drag = (e.x - downX) / K; val p = abs(it.drag) > 90; if (p != it.past) { it.past = p; feel.edge() } }
                if (moved == 2 && reading != null) { scroll -= e.y - lastY; openedAt = SystemClock.uptimeMillis() }
                for (o in ones) o.swim.watch(e.x / K, e.y / K); if (from == null && moved in 1..2) touchWater(e.x / K, e.y / K, true)
                lastY = e.y
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                removeCallbacks(hold); val o = from; speed?.computeCurrentVelocity(1000); val v = (speed?.xVelocity ?: 0f) / K; speed?.recycle(); speed = null; o?.held = false; from = null
                // A flick can be over before there's been a single move to go by.
                if (moved == 0 && hypot(e.x - downX, e.y - downY) > slop) { moved = if (abs(e.x - downX) > abs(e.y - downY)) 1 else 2; if (moved == 1) o?.drag = (e.x - downX) / K }
                if (e.actionMasked == MotionEvent.ACTION_UP) when {
                    moved == 1 && o != null && (abs(o.drag) > 90 || abs(v) > 420 && v * o.drag > 0) -> dismiss(o, if (o.drag > 0) 1 else -1)
                    moved == 1 && o != null -> o.spring = v.coerceIn(-900f, 900f)
                    // Across the dark, with nobody under it: on to the next look.
                    moved == 1 && reading == null && abs(e.x - downX) > width * .24f && e.eventTime - e.downTime < 900 -> onSwipe?.invoke(if (e.x < downX) 1 else -1)
                    moved == 0 -> { performClick(); when { reading != null -> open(null); o != null -> open(o); else -> { feel.tick(); shimmer(if (e.x < width / 2) 1 else -1); for (q in ones) q.poke = max(q.poke, .3f); onDark?.invoke() } } }
                }
            }
        }
        wake(); return true
    }

    companion object {
        /** So many whole turns of everything that breathes or sways that nobody can tell when it starts again. */
        private const val WHOLE = 628.31853f
        const val MOST = 8; private const val SOFT_WHITE = 0xFFDCE3E7.toInt(); private const val FALLING = 0xFFFF3A1E.toInt(); private const val PLANKTON = 0xFF6CF0E4.toInt(); private const val WATER = 0xFFAACDDC.toInt(); private const val DEEP = 0xFF9AB0E0.toInt(); private const val BOLT = 0xFFECF0FF.toInt(); private const val VISITOR = "storm/sky_leviathan_2"
        /** The batteries that sit under the time, and need the date to move down. */
        private val UNDER = setOf(Power.NUMBER, Power.WORDS, Power.LINE, Power.MOON, Power.STARS)
        /** How wide a name can be and still fit between two trees. */
        private const val GAP = 62f
        private const val MOONLIGHT = 0xFFC4DAF2.toInt(); private const val PLAIN = 0xFFD6E2EC.toInt()
        private val SIZES = floatArrayOf(32f, 27f, 23f, 20f); private val LUM = floatArrayOf(.36f, .42f, .22f)
        /** How long each takes to go, in seconds, in the order that they're listed. */
        private fun paced(n: Int) = when (n) { 1 -> 1.6f; -1 -> .6f; else -> 1f }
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
