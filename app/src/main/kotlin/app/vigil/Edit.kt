package app.vigil

import android.content.Context
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.animation.DecelerateInterpolator
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.TextView

/**
 * Changing the clock while you look at it. There are no boxes and no pages, only words over the scene itself: what's
 * chosen is lit, and everything else waits in the dark. Whatever you touch happens straight away.
 */
class Edit(context: Context, private val store: Store, private val feel: Feel, private val setup: () -> Unit, private val done: () -> Unit, private val lift: (Int) -> Unit) : FrameLayout(context) {
    private val lines = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
    private val tabs = LinearLayout(context).apply { gravity = Gravity.CENTER }
    private val scroll = ScrollView(context).apply { isVerticalScrollBarEnabled = false; isFillViewport = true; addView(lines.apply { gravity = Gravity.BOTTOM }, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT)) }
    // Before anything that has words in it.
    private val faces = mutableMapOf<Int, android.graphics.Typeface>(); private fun face(id: Int) = faces.getOrPut(id) { resources.getFont(id) }
    private lateinit var sheet: View
    private var tab = "Clock"; private var naming = false
    private val lit get() = store.colours.last().let { c -> Color.rgb(lerp(Color.red(c).toFloat(), 255f, .25f).toInt(), lerp(Color.green(c).toFloat(), 255f, .25f).toInt(), lerp(Color.blue(c).toFloat(), 255f, .25f).toInt()) }

    init {
        isClickable = false
        val under = FrameLayout(context).apply { background = GradientDrawable(GradientDrawable.Orientation.BOTTOM_TOP, intArrayOf(0xF0000000.toInt(), 0xD8000000.toInt(), 0x90000000.toInt(), 0)); isClickable = true }
        val both = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL; setPadding(0, dp(34), 0, dp(6)) }
        both.addView(object : FrameLayout(context) { override fun onMeasure(w: Int, h: Int) = super.onMeasure(w, MeasureSpec.makeMeasureSpec((this@Edit.height * .42f).toInt().coerceAtLeast(dp(96)), MeasureSpec.AT_MOST)) }.apply { addView(scroll) }, LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
        both.addView(HorizontalScrollView(context).apply { isHorizontalScrollBarEnabled = false; isFillViewport = true; addView(tabs) }, LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
        sheet = under; under.addView(both); addView(under, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT, Gravity.BOTTOM))
        addView(word("Surprise me", false) { surprise() }, LayoutParams(LayoutParams.WRAP_CONTENT, dp(48), Gravity.TOP or Gravity.START).apply { leftMargin = dp(18); topMargin = dp(6) })
        addView(word("Done", true) { done() }.also { finish = it }, LayoutParams(LayoutParams.WRAP_CONTENT, dp(48), Gravity.TOP or Gravity.END).apply { rightMargin = dp(18); topMargin = dp(6) })
        visibility = GONE
    }
    private lateinit var finish: TextView

    fun open() {
        quick(this); quick(scroll); there = emptyList(); visibility = VISIBLE; build(); scroll.post { scroll.fullScroll(View.FOCUS_DOWN) }; alpha = 0f; animate().alpha(1f).setDuration(260).start()
        lines.translationY = dp(16).toFloat(); lines.animate().translationY(0f).setDuration(420).setInterpolator(DecelerateInterpolator(2.4f)).start()
    }
    /** Out of the way while something's being moved. */
    fun hush(on: Boolean) { if (visibility == VISIBLE) animate().alpha(if (on) .10f else 1f).setDuration(if (on) 160 else 320).start() }
    fun shut() { animate().alpha(0f).setDuration(200).withEndAction { visibility = GONE }.start() }

    private fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()

    private fun word(t: String, on: Boolean, strong: Boolean = false, tap: () -> Unit) = TextView(context).apply {
        text = t; textSize = if (strong) 17f else 16f; typeface = face(if (strong) R.font.saira_500 else R.font.saira_400); setTextColor(if (on) lit else DIM); gravity = Gravity.CENTER; includeFontPadding = false; minWidth = dp(44); minHeight = dp(44); setPadding(dp(12), 0, dp(12), 0); isSelected = on
        accessibilityDelegate = object : View.AccessibilityDelegate() { override fun onInitializeAccessibilityNodeInfo(v: View, i: android.view.accessibility.AccessibilityNodeInfo) { super.onInitializeAccessibilityNodeInfo(v, i); i.className = "android.widget.Button"; i.isSelected = on } }
        setOnClickListener { feel.press(); tap() }
    }

    /**
     * One line of the controls. They're only made again if there are different ones to show. If all that's changed is
     * which word is lit, they're just told so, because making fifty words takes long enough to be seen as a stumble.
     */
    private class Line(val key: String, val make: () -> View, val show: (View) -> Unit)
    private var there = listOf<Line>(); private val next = mutableListOf<Line>()

    /** Lines come and go at the top, so what you've just touched stays put when it's measured from the bottom. */
    private fun again() { val under = lines.height - scroll.scrollY; if (build()) scroll.post { scroll.scrollTo(0, lines.height - under) } }

    /** Whether anything had to be made again. */
    private fun build(): Boolean {
        val lifts = tab == "Clock" || tab == "Date" || tab == "Battery"; sheet.post { sheet.post { lift(if (lifts) sheet.top + dp(26) else 0) } }
        finish.setTextColor(lit); next.clear()
        val all = listOf("Scene", "Clock", "Date", "Battery", "Colour", "Messages", "Alive", "Night", "Looks"); if (tab !in all) tab = "Clock"
        if (tabs.childCount == 0) { for (t in all) tabs.addView(word(t, t == tab, true) { tab = t; build(); scroll.post { scroll.fullScroll(View.FOCUS_DOWN) } }); tabs.addView(word("Set-up", false, true) { setup() }) }
        for (n in all.indices) light(tabs.getChildAt(n), all[n] == tab)
        when (tab) {
            "Scene" -> {
                if (store.world == World.FOREST) { dial("Moonlight", 15, 100, store.moon) { store.moon = it }; pick("The moon", listOf(false to "Always the same", true to "Tonight's real one"), store.realMoon) { store.realMoon = it }; pick("Light from their eyes", listOf("own" to "Their colour", "plain" to "Plain"), store.eyeLight) { store.eyeLight = it } }
                if (store.world == World.ORBIT) pick("City lights", listOf(true to "Follow the time of day", false to "Always on"), store.daylight) { store.daylight = it }
                val h = store.world.habitat; if (store.moving) dial("Speed", 40, 250, store.speed) { store.speed = it }
                pick(if (h == Habitat.STORM) "Lightning" else h.many, listOf(true to if (h == Habitat.STORM) "Comes and goes" else "Keep moving", false to if (h == Habitat.STORM) "Only when touched" else "Stay still"), store.moving) { store.moving = it }
                pick("At most", listOf(2, 3, 4, 6, 8).map { it to "$it" }, store.busy) { store.busy = it }
                pick(null, World.entries.map { it to it.label }, store.world) { store.world = it }
            }
            "Clock" -> {
                some("Also show", listOf("alarm" to "Next alarm", "seconds" to "Beating colon"), { k -> if (k == "alarm") store.alarm else store.seconds }) { k -> if (k == "alarm") store.alarm = !store.alarm else store.seconds = !store.seconds }
                pick("When the minute changes", listOf("roll" to "Roll", "fade" to "Fade", "sink" to "Sink", "dust" to "Turn to dust"), store.turn) { store.turn = it }
                if (store.style == Style.GLASS.id) pick("Weight", listOf(200 to "Thin", 300 to "Light", 400 to "Regular", 500 to "Bold"), store.weight) { store.weight = it }
                dial("Size", 50, 170, store.clockSize) { store.clockSize = it }
                pick("To protect the screen, everything drifts", listOf("just" to "Just enough", "little" to "A little", "far" to "Further", "all" to "All over"), store.drift) { store.drift = it }
                if (store.drift != "all" && (store.atX != 0 || store.atY != 0)) some("Drag it anywhere", listOf(true to "Back to the middle"), { false }) { store.atX = 0; store.atY = 0 }
                pick(null, Style.entries.map { it.id to it.label }, store.style) { store.style = it }
            }
            "Date" -> {
                if (store.date) {
                    val ink = store.dateInk; inks("Colour", if (ink == 0) 1 else ink, false) { store.dateInk = it }
                    pick("Lettering", listOf("own" to "Its own", "thin" to "Thin", "regular" to "Regular", "bold" to "Bold", "old" to "Old style"), store.dateFace) { store.dateFace = it }
                    dial("Size", 60, 300, store.dateSize) { store.dateSize = it }
                    fun put(at: String) { store.dateX = 0; store.dateY = 0; store.dateAt = at }
                    pick(if (store.dateX != 0 || store.dateY != 0) "Moved from" else "Drag it, or put it", listOf("under" to "Under the time", "above" to "Above it", "tl" to "Top left", "tr" to "Top right", "bl" to "Bottom left", "br" to "Bottom right"), store.dateAt) { put(it) }
                }
                pick(null, listOf<Pair<Dated?, String>>(null to "Off") + Dated.entries.map { it to it.label }, if (store.date) Dated.of(store.dateStyle) else null) { if (it == null) store.date = false else { store.dateStyle = it.id; store.date = true } }
            }
            "Battery" -> {
                if (store.power != Power.OFF.id) pick("Shown", listOf("always" to "Always", "charging" to "While charging", "low" to "When it's low", "touch" to "When touched"), store.powerWhen) { store.powerWhen = it }
                pick("Counts as full", listOf(80 to "80%", 85 to "85%", 90 to "90%", 95 to "95%", 100 to "100%"), store.full) { store.full = it }
                pick(null, Power.entries.map { it.id to it.label }, store.power) { store.power = it }
            }
            "Colour" -> {
                if (store.pulse != "off") { dial("One breath", 4, 30, store.breath, "s") { store.breath = it }; dial("Brightest", 30, 100, store.brightest) { store.brightest = it }; dial("Darkest", 10, 80, store.darkest) { store.darkest = it } } else dial("Brightness", 10, 100, store.brightest) { store.brightest = it }
                pick("Breathes", listOf("always" to "Always", "arrive" to "When someone writes", "off" to "Never"), store.pulse) { store.pulse = it }
                pick(store.world.habitat.many, listOf("own" to "Their own colours", "clock" to "Match the clock"), store.tint) { store.tint = it }
                if (store.pulse == "off") dots(null, Store.palette(store.world).map { it.second }, { it == store.colours.last() }) { c -> store.colours = store.colours - c + c } else dots("Through", Store.palette(store.world).map { it.second }, { it in store.colours }) { c -> store.colours = if (c in store.colours) (store.colours - c).ifEmpty { store.colours } else store.colours + c }
            }
            "Messages" -> {
                pick("Tapping shows", listOf(false to "The whole message", true to "Only who it's from"), store.namesOnly) { store.namesOnly = it }
                dial("Text size", 80, 140, store.textSize) { store.textSize = it }
                inks("Messages", store.textInk) { store.textInk = it }
                inks("Names", store.nameInk) { store.nameInk = it }
            }
            "Alive" -> {
                pick("With nobody there, small movements", listOf("rest" to "Settle and rest", "charging" to "Carry on while charging", "always" to "Always carry on"), store.idle) { store.idle = it }
                fun on(k: String) = when (k) { "bend" -> store.bend; "swirl" -> store.swirl; "meteors" -> store.meteors; "surge" -> store.surge; "wake" -> store.wake; else -> store.haptics }
                some("Little things", listOfNotNull(if (store.world == World.HOLE) "swirl" to "The gas keeps turning" else null, "bend" to "Gravity bends light", "meteors" to "Shooting stars", "surge" to "Light when it's plugged in", "wake" to "Everything notices you", "haptics" to "Haptics"), { on(it) }) { k -> when (k) { "bend" -> store.bend = !store.bend; "swirl" -> store.swirl = !store.swirl; "meteors" -> store.meteors = !store.meteors; "surge" -> store.surge = !store.surge; "wake" -> store.wake = !store.wake; else -> store.haptics = !store.haptics } }
            }
            "Night" -> {
                if (store.night) {
                    pick("Messages", listOf("same" to "As usual", "names" to "Names only", "nothing" to "Hidden"), store.nightShow) { store.nightShow = it }
                    dial("Changes below this much light", 1, 60, store.nightLux, "") { store.nightLux = it }; dial("Brightness", 5, 100, store.nightLevel) { store.nightLevel = it }
                    dots("Colour", Store.NIGHT.map { it.second }, { it == store.nightColour }) { store.nightColour = it }
                }
                dial("Overall brightness", 30, 200, store.screen) { store.screen = it }
                pick("In a dim room", listOf(true to "Change colour", false to "Stay the same"), store.night) { store.night = it }
            }
            "Looks" -> {
                val looks = store.looks(); val now = looks.firstOrNull { it.name == store.wearing }
                if (now != null) {
                    pick("${now.name} puts itself on", listOf(-1 to "Never", 7 to "At 7", 9 to "At 9", 12 to "At noon", 17 to "At 17", 20 to "At 20", 22 to "At 22", 0 to "At midnight"), now.from) { store.time(now.name, it) }
                    some(null, listOf(0 to "Update ${now.name}", 1 to "Forget ${now.name}"), { false }) { if (it == 0) store.save(now.name) else { store.drop(now.name); store.wearing = "" } }
                }
                some(if (looks.isEmpty()) "Keep this whole set-up, then swipe across the dark to change between them" else null, listOf<Pair<String?, String>>(null to "Save this as new") + looks.map { it.name to it.name }, { it != null && it == store.wearing }) { n -> if (n == null) { var i = looks.size + 1; while (looks.any { it.name == NAMES[(i - 1) % NAMES.size] + if (i > NAMES.size) " $i" else "" }) i++; store.save(NAMES[(i - 1) % NAMES.size] + if (i > NAMES.size) " $i" else "") } else looks.first { it.name == n }.let(store::wear) }
            }
        }
        val new = next.map { it.key } != there.map { it.key }
        if (new) { lines.removeAllViews(); for (l in next) lines.addView(l.make(), LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(44))) }
        for ((n, l) in next.withIndex()) l.show(lines.getChildAt(n)); there = next.toList(); return new
    }
    private fun light(v: View, on: Boolean) { (v as TextView).setTextColor(if (on) lit else DIM); if (v.isSelected != on) v.isSelected = on }
    private fun faint(t: String, end: Int) = TextView(context).apply { text = t; textSize = 14f; typeface = face(R.font.saira_300); setTextColor(FAINT); includeFontPadding = false; setPadding(dp(12), 0, dp(end), 0); gravity = Gravity.CENTER_VERTICAL }
    /** A line that can be pushed from side to side if it's too long, which starts with what's chosen in the middle. */
    private fun side(row: LinearLayout) = HorizontalScrollView(context).apply { isHorizontalScrollBarEnabled = false; isFillViewport = true; clipToPadding = false; setPadding(dp(10), 0, dp(10), 0); addView(row); quick(this) }
    private fun middle(v: View, w: View) { val s = v as HorizontalScrollView; s.post { s.scrollTo(w.left + w.width / 2 - s.width / 2, 0) } }
    /** Asks for as many pictures a second as the screen has, on phones where each part of the screen asks for itself. */
    private fun quick(v: View) { if (android.os.Build.VERSION.SDK_INT >= 35) v.requestedFrameRate = 120f }

    /** One line of words, of which one is lit, or as many as [on] says. */
    private fun <T> some(label: String?, all: List<Pair<T, String>>, on: (T) -> Boolean, tap: (T) -> Unit) {
        next += Line("words $label ${all.map { it.second }}", {
            val row = LinearLayout(context).apply { gravity = Gravity.CENTER }; if (label != null) row.addView(faint(label, 10)); var chosen: View? = null
            for ((v, t) in all) { val w = word(t, on(v)) { tap(v); again() }; if (on(v) && chosen == null) chosen = w; row.addView(w) }
            side(row).also { s -> chosen?.let { middle(s, it) } }
        }) { v -> val row = (v as ViewGroup).getChildAt(0) as ViewGroup; val from = if (label != null) 1 else 0; for ((n, p) in all.withIndex()) light(row.getChildAt(from + n), on(p.first)) }
    }
    private fun <T> pick(label: String?, all: List<Pair<T, String>>, now: T, tap: (T) -> Unit) = some(label, all, { it == now }, tap)

    private fun dial(label: String, lo: Int, hi: Int, now: Int, unit: String = "%", set: (Int) -> Unit) {
        next += Line("dial $label $lo $hi", {
            val row = LinearLayout(context).apply { gravity = Gravity.CENTER }; val value = TextView(context).apply { textSize = 15f; typeface = face(R.font.saira_400); minWidth = dp(52); setPadding(dp(8), 0, 0, 0) }
            row.addView(faint(label, 4))
            row.addView(SeekBar(context).apply {
                min = lo; max = hi; progress = now; contentDescription = label; splitTrack = false; progressDrawable = resources.getDrawable(R.drawable.line, null).mutate(); thumb = GradientDrawable().apply { shape = GradientDrawable.OVAL; setSize(dp(13), dp(13)) }; background = null; setPadding(dp(16), dp(12), dp(16), dp(12)); quick(this)
                setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener { private var notch = -1; override fun onProgressChanged(s: SeekBar, v: Int, user: Boolean) { value.text = "$v$unit"; if (user) { set(v); val n = (v - lo) * 24 / (hi - lo); if (n != notch) { notch = n; if (v == lo || v == hi) feel.edge() else feel.tick() } } }; override fun onStartTrackingTouch(s: SeekBar) {}; override fun onStopTrackingTouch(s: SeekBar) {} })
            }, LinearLayout.LayoutParams(dp(250), dp(44))); row.addView(value); row
        }) { v -> val row = v as ViewGroup; (row.getChildAt(1) as SeekBar).let { it.progress = now; it.progressDrawable.setTint(lit); (it.thumb as GradientDrawable).setColor(lit) }; (row.getChildAt(2) as TextView).let { it.text = "$now$unit"; it.setTextColor(lit) } }
    }

    private fun spot(c: Int, tap: () -> Unit) = FrameLayout(context).apply {
        contentDescription = (Store.CLOCK + Store.NIGHT).firstOrNull { it.second == c }?.first ?: "One of the scene's own colours"
        addView(View(context).apply { background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(c) } }, LayoutParams(dp(16), dp(16), Gravity.CENTER)); setOnClickListener { feel.press(); tap(); again() }
    }
    private fun ring(v: View, c: Int, on: Boolean) { if (v.isSelected == on && v.tag != null) return; v.tag = c; v.isSelected = on; v.background = if (on) GradientDrawable().apply { shape = GradientDrawable.OVAL; setStroke(dp(1), c); setSize(dp(30), dp(30)) }.let { android.graphics.drawable.InsetDrawable(it, dp(7)) } else null; (v as ViewGroup).getChildAt(0).alpha = if (on) 1f else .55f }
    private fun dots(label: String?, all: List<Int>, on: (Int) -> Boolean, tap: (Int) -> Unit) {
        next += Line("dots $label $all", {
            val row = LinearLayout(context).apply { gravity = Gravity.CENTER }; if (label != null) row.addView(faint(label, 6)); for (c in all) row.addView(spot(c) { tap(c) }, LinearLayout.LayoutParams(dp(44), dp(44))); side(row)
        }) { v -> val row = (v as ViewGroup).getChildAt(0) as ViewGroup; val from = if (label != null) 1 else 0; for ((n, c) in all.withIndex()) ring(row.getChildAt(from + n), c, on(c)) }
    }
    /** What colour some words are: a rule, or a colour of their own. */
    private fun inks(label: String, now: Int, theirs: Boolean = true, set: (Int) -> Unit) {
        val rules = listOf(0 to "Match them", 1 to "Match the clock", 2 to "Soft white").drop(if (theirs) 0 else 1); val hues = Store.CLOCK.dropLast(1).map { it.second }
        next += Line("inks $label $rules", {
            val row = LinearLayout(context).apply { gravity = Gravity.CENTER }; row.addView(faint(label, 6)); for ((v, t) in rules) row.addView(word(t, now == v) { set(v); again() })
            for (c in hues) row.addView(spot(c) { set(c) }, LinearLayout.LayoutParams(dp(44), dp(44))); side(row)
        }) { v -> val row = (v as ViewGroup).getChildAt(0) as ViewGroup; for ((n, r) in rules.withIndex()) light(row.getChildAt(1 + n), now == r.first); for ((n, c) in hues.withIndex()) ring(row.getChildAt(1 + rules.size + n), c, now == c) }
    }

    private fun surprise() {
        val r = kotlin.random.Random; store.style = Style.entries[r.nextInt(Style.entries.size)].id; store.power = Power.entries[1 + r.nextInt(Power.entries.size - 1)].id
        val p = Store.palette(store.world).map { it.second }.shuffled(); store.colours = p.take(1 + r.nextInt(3)); store.turn = listOf("roll", "fade", "sink", "dust")[r.nextInt(4)]; store.clockSize = 80 + r.nextInt(45); again()
    }

    private companion object { val DIM = Color.parseColor("#a3afb5"); val FAINT = Color.parseColor("#7d8a90"); val NAMES = listOf("Dusk", "Midnight", "Dawn", "Tide", "Ember", "Hollow", "Drift", "Hush") }
}
