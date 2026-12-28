package app.vigil

import android.app.Activity
import android.app.AlertDialog
import android.content.ComponentName
import android.content.Intent
import android.content.res.ColorStateList
import android.graphics.Color
import android.graphics.Outline
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.RippleDrawable
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.net.Uri
import android.os.Bundle
import android.provider.Settings
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.ViewOutlineProvider
import android.view.WindowInsets
import android.widget.Button
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.Switch
import android.widget.TextView
import kotlin.math.roundToInt

/** Every setting, with the clock at the top changing as you go. It's the first thing the app opens to. */
class SettingsActivity : Activity(), SensorEventListener {
    private val store by lazy { Store.of(this) }
    private lateinit var list: LinearLayout
    private lateinit var scroll: ScrollView
    private var luxText: TextView? = null
    private val feel by lazy { Feel(this) }
    private var fresh = true
    private val sensors by lazy { getSystemService(SensorManager::class.java) }

    private val bright = Color.parseColor("#8fdbe6"); private val plain = Color.parseColor("#d3dade"); private val soft = Color.parseColor("#93a0a6"); private val edge = Color.parseColor("#3c474c")

    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        list = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(20), dp(8), dp(20), dp(40)) }
        val preview = NightView(this, true).apply { samples = NightView.SAMPLES.take(2); importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
        val frame = FrameLayout(this).apply {
            background = GradientDrawable().apply { setColor(Color.BLACK); cornerRadius = dp(18).toFloat() }
            foreground = GradientDrawable().apply { setStroke(dp(1), edge); cornerRadius = dp(18).toFloat() }
            clipToOutline = true; outlineProvider = object : ViewOutlineProvider() { override fun getOutline(v: View, o: Outline) = o.setRoundRect(0, 0, v.width, v.height, dp(18).toFloat()) }
            addView(preview)
        }
        scroll = ScrollView(this).apply { isVerticalScrollBarEnabled = false; addView(list) }
        val page = object : LinearLayout(this) {
            override fun onMeasure(w: Int, h: Int) {
                val pw = MeasureSpec.getSize(w); val ph = MeasureSpec.getSize(h); val wide = pw > ph
                orientation = if (wide) HORIZONTAL else VERTICAL
                val pvw = if (wide) (pw * .44f).toInt() else pw - paddingLeft - paddingRight - dp(40)
                frame.layoutParams = LayoutParams(pvw, (pvw / 2.2f).toInt()).apply { setMargins(dp(20), dp(12), if (wide) 0 else dp(20), dp(8)); gravity = if (wide) Gravity.CENTER_VERTICAL else Gravity.TOP }
                scroll.layoutParams = if (wide) LayoutParams(0, LayoutParams.MATCH_PARENT, 1f) else LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f)
                super.onMeasure(w, h)
            }
        }
        page.addView(frame, LinearLayout.LayoutParams(0, 0)); page.addView(scroll, LinearLayout.LayoutParams(0, 0))
        page.setBackgroundColor(Color.BLACK)
        page.setOnApplyWindowInsetsListener { v, i -> val s = i.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout()); v.setPadding(s.left, s.top, s.right, 0); list.setPadding(dp(20), dp(8), dp(20), dp(40) + s.bottom); i }
        setContentView(page)
        window.setDecorFitsSystemWindows(false)
    }

    override fun onResume() { super.onResume(); build(); sensors.getDefaultSensor(Sensor.TYPE_LIGHT)?.let { sensors.registerListener(this, it, SensorManager.SENSOR_DELAY_UI) } }
    override fun onPause() { sensors.unregisterListener(this); super.onPause() }
    override fun onAccuracyChanged(s: Sensor?, a: Int) {}
    override fun onSensorChanged(e: SensorEvent) { luxText?.text = "The room is at ${e.values[0].roundToInt()} now." }

    private fun allowed() = Settings.Secure.getString(contentResolver, "enabled_notification_listeners").orEmpty().split(':').any { ComponentName.unflattenFromString(it)?.packageName == packageName }

    private fun build() {
        list.removeAllViews(); luxText = null
        row {
            it.addView(pill("Open the clock", true) { startActivity(Intent(this, ClockActivity::class.java)) }, share())
            it.addView(pill("Try with examples") { startActivity(Intent(this, ClockActivity::class.java).putExtra("demo", true)) }, share())
        }
        if (!allowed()) {
            head("Before you start")
            note("Vigil needs your permission to see notifications. It has no internet access at all, so they can't go anywhere.\n\nIf Android says the setting is restricted, open Vigil's page in Android's settings, tap the three dots, choose Allow restricted settings, then come back.")
            row {
                it.addView(pill("Allow notifications", true) { startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS)) }, share())
                it.addView(pill("Vigil's page") { startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:$packageName"))) }, share())
            }
        }

        head("Scene")
        scenes()

        if (store.world == World.FOREST) {
            slide("Moonlight", 15, 100, store.moon, "%") { store.moon = it }
            choose("Light from their eyes", listOf("own" to "Their colour", "plain" to "Plain"), store.eyeLight) { store.eyeLight = it }
        }

        head("Clock")
        choose("Pulse", listOf("always" to "Always", "arrive" to "On arrival", "off" to "Off"), store.pulse) { store.pulse = it; build() }
        if (store.pulse == "off") colours("Colour", Store.palette(store.world), { listOf(store.colours.last()) }) { c -> store.colours = store.colours - c + c }
        else colours("Colours it breathes through", Store.palette(store.world), { store.colours }) { c -> store.colours = if (c in store.colours) (store.colours - c).ifEmpty { store.colours } else store.colours + c }
        if (store.pulse != "off") {
            slide("Darkest", 10, 80, store.darkest, "%") { store.darkest = it }
            slide("Brightest", 30, 100, store.brightest, "%") { store.brightest = it }
            slide("One breath", 4, 30, store.breath, " seconds") { store.breath = it }
        } else slide("Brightness", 10, 100, store.brightest, "%") { store.brightest = it }
        choose("Numbers", listOf(200 to "Thin", 300 to "Light", 400 to "Regular", 500 to "Bold"), store.weight) { store.weight = it }
        slide("Size", 60, 115, store.clockSize, "%") { store.clockSize = it }
        switch("Show the date", store.date) { store.date = it }

        val (many, one) = when (store.world.habitat) { Habitat.SEA -> "Creatures" to "creature"; Habitat.SPACE -> "Objects" to "object"; Habitat.WOOD -> "Animals" to "animal" }
        head(many)
        switch("Keep them moving", store.moving, "They cross slowly, leave one side and come back on the other. Turning this off uses less battery.") { store.moving = it; build() }
        if (store.moving) slide("Speed", 40, 250, store.speed, "%") { store.speed = it }
        choose("Colours", listOf("own" to "Their own", "clock" to "Match the clock"), store.tint) { store.tint = it }
        val known = store.people(store.world.habitat).size
        link("Who's which $one", if (known == 0) "Fills in as people write to you" else "$known so far") { who(one) }

        head("Notifications")
        choose("When you tap one", listOf(false to "Full message", true to "Name only"), store.namesOnly) { store.namesOnly = it }
        note("You can also switch this from the clock: tap the dark, then the first button.")
        switch("Silent ones too", store.silentToo) { store.silentToo = it; Inbox.listener?.reread() }

        head("Touch")
        switch("Haptics", store.haptics, "Each $one feels different when you touch it.") { store.haptics = it; build() }
        if (store.haptics) switch("Buzz when something arrives", store.buzz, "It may rattle on a hard stand.") { store.buzz = it }

        head("In a dim room")
        switch("Change colour when it's dim", store.night) { store.night = it; build() }
        if (store.night) {
            colours("Colour", Store.NIGHT, { listOf(store.nightColour) }) { store.nightColour = it }
            slide("Change when the room is darker than", 1, 60, store.nightLux, "") { store.nightLux = it }
            luxText = note("Stand the phone where it will be, and this shows how bright the room is.")
            slide("Brightness", 5, 100, store.nightLevel, "%") { store.nightLevel = it }
            choose("Notifications", listOf("same" to "As usual", "names" to "Names only", "nothing" to "Hide them"), store.nightShow) { store.nightShow = it }
        }

        head("On the charger")
        switch("Open by itself on the wireless charger", store.autoOpen && Settings.canDrawOverlays(this), "Android only allows this for apps that may appear on top of others, so it asks you for that first.") {
            store.autoOpen = it; if (it && !Settings.canDrawOverlays(this)) startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
        }
        link("Use it as the screen saver instead", "Opens Android's own setting, if your phone has it") { runCatching { startActivity(Intent(Settings.ACTION_DREAM_SETTINGS)) }.onFailure { AlertDialog.Builder(this).setMessage("This phone doesn't offer Android's screen saver setting.").setPositiveButton("OK", null).show() } }

        head("Screen and battery")
        slide("Overall brightness", 30, 200, store.screen, "%") { store.screen = it }
        choose("Smoothness while they drift", listOf(30 to "30 Hz", 60 to "60 Hz", 120 to "120 Hz"), store.frames) { store.frames = it }
        note("Lower is cooler and easier on the battery. Anything you touch is always as smooth as the screen can go, and with only the clock on it draws once a minute.")
        note(store.session.ifEmpty { "After the clock has been on for a few minutes, how the battery and heat went shows here." }.let { if (store.session.isEmpty()) it else "Last time: $it" })

        // The page settles into place the first time you see it.
        if (fresh) { fresh = false; for (i in 0 until minOf(14, list.childCount)) list.getChildAt(i).apply { alpha = 0f; translationY = dp(22).toFloat(); animate().alpha(1f).translationY(0f).setStartDelay(60 + i * 35L).setDuration(420).setInterpolator(android.view.animation.DecelerateInterpolator(2.2f)).start() } }
    }

    /** The scenes, each with a picture of what it's like. */
    private fun scenes() {
        val line = LinearLayout(this); val all = mutableListOf<Pair<View, World>>()
        fun paint() = all.forEach { (v, w) -> val on = w == store.world; v.isSelected = on; (v as LinearLayout).getChildAt(0).foreground = GradientDrawable().apply { cornerRadius = dp(14).toFloat(); setStroke(dp(if (on) 2 else 1), if (on) bright else edge) }; (v.getChildAt(1) as TextView).setTextColor(if (on) bright else soft) }
        val side = HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; clipToPadding = false; addView(line) }
        World.entries.forEach { w ->
            val card = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL; contentDescription = w.label; isFocusable = true
                val shot = runCatching { assets.open("scene/card_${w.id}.webp").use { android.graphics.BitmapFactory.decodeStream(it) } }.getOrNull()
                addView(android.widget.ImageView(context).apply { setImageBitmap(shot); scaleType = android.widget.ImageView.ScaleType.CENTER_CROP; background = GradientDrawable().apply { setColor(Color.BLACK); cornerRadius = dp(14).toFloat() }; clipToOutline = true }, LinearLayout.LayoutParams(dp(176), dp(80)))
                addView(words(w.label, 15f, soft).apply { gravity = Gravity.CENTER }, LinearLayout.LayoutParams(dp(176), ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(8) })
                setOnClickListener { if (w != store.world) { feel.press(); store.world = w; paint(); val at = side.scrollX; build(); sceneAt = at } }
                setOnTouchListener { v, e -> when (e.actionMasked) { android.view.MotionEvent.ACTION_DOWN -> v.animate().scaleX(.96f).scaleY(.96f).setDuration(90).start(); android.view.MotionEvent.ACTION_UP, android.view.MotionEvent.ACTION_CANCEL -> v.animate().scaleX(1f).scaleY(1f).setDuration(260).setInterpolator(android.view.animation.OvershootInterpolator(3f)).start() }; false }
            }
            all += card to w; line.addView(card, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(12) })
        }
        paint(); put(side, 14); side.post { side.scrollTo(sceneAt, 0) }
    }
    private var sceneAt = 0

    private fun who(one: String) {
        val here = store.world.habitat; val people = store.people(here)
        if (people.isEmpty()) { AlertDialog.Builder(this).setMessage("Nobody yet. Everyone who writes to you gets ${if (one == "creature") "a" else "an"} $one of their own, and you can change it here.").setPositiveButton("OK", null).show(); return }
        fun name(id: String) = if (id == "none") "Not shown" else Kind.entries.firstOrNull { it.id == id }?.label ?: "Not met here yet"
        AlertDialog.Builder(this).setTitle("Who's which $one").setItems(people.map { "${it.name}  ·  ${name(it.creature)}" }.toTypedArray()) { _, i ->
            val p = people[i]; val ids = Kind.entries.filter { it.habitat == here }.map { it.id } + "none"
            AlertDialog.Builder(this).setTitle(p.name).setSingleChoiceItems(ids.map { name(it) }.toTypedArray(), ids.indexOf(p.creature)) { d, n -> feel.press(); store.setWho(p.key, p.name, here, ids[n]); d.dismiss(); who(one) }.show()
        }.setNegativeButton("Forget everyone") { _, _ -> store.forgetEveryone(); build() }.setPositiveButton("Done") { _, _ -> build() }.show()
    }

    // Pieces of the page

    private fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()
    private fun share() = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = dp(4); marginEnd = dp(4) }
    private fun words(t: String, size: Float, colour: Int, font: Int = R.font.saira_400) = TextView(this).apply { text = t; textSize = size; setTextColor(colour); typeface = resources.getFont(font); includeFontPadding = false; setLineSpacing(0f, 1.15f) }
    private fun put(v: View, top: Int = 0) = list.addView(v, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(top) })
    private fun head(t: String) = put(words(t, 22f, bright, R.font.saira_300).apply { isAccessibilityHeading = true }, 34)
    private fun note(t: String) = words(t, 15f, soft).also { put(it, 10) }
    private fun row(fill: (LinearLayout) -> Unit) = put(LinearLayout(this).apply { setPadding(0, 0, 0, 0); fill(this) }, 14)

    private fun shape(line: Int, fill: Int = Color.BLACK, round: Int = 14) = RippleDrawable(ColorStateList.valueOf(Color.parseColor("#33ffffff")), GradientDrawable().apply { setColor(fill); cornerRadius = dp(round).toFloat(); setStroke(dp(1).coerceAtLeast(2), line) }, null)
    private fun pill(t: String, on: Boolean = false, tap: () -> Unit) = Button(this).apply { text = t; isAllCaps = false; textSize = 16f; typeface = resources.getFont(R.font.saira_400); setTextColor(if (on) bright else plain); background = shape(if (on) bright else edge, round = 26); stateListAnimator = null; minHeight = dp(52); minimumHeight = dp(52); setPadding(dp(10), dp(6), dp(10), dp(6)); setOnClickListener { feel.press(); tap() } }

    private fun <T> choose(label: String, options: List<Pair<T, String>>, now: T, pick: (T) -> Unit) {
        put(words(label, 16f, plain), 20)
        val line = LinearLayout(this); val all = mutableListOf<Button>()
        fun paint(chosen: T) = all.forEachIndexed { i, b -> val on = options[i].first == chosen; b.setTextColor(if (on) bright else soft); b.background = shape(if (on) bright else edge); b.isSelected = on }
        options.forEach { (v, t) -> all += Button(this).apply { text = t; isAllCaps = false; textSize = 15f; maxLines = 1; typeface = resources.getFont(R.font.saira_400); stateListAnimator = null; minHeight = dp(48); minimumHeight = dp(48); minWidth = 0; minimumWidth = 0; setPadding(dp(4), 0, dp(4), 0); setOnClickListener { feel.press(); paint(v); pick(v) } } }
        all.forEach { line.addView(it, LinearLayout.LayoutParams(0, dp(48), 1f).apply { marginEnd = if (it == all.last()) 0 else dp(8) }) }
        paint(now); put(line, 8)
    }

    private fun slide(label: String, lo: Int, hi: Int, now: Int, unit: String, set: (Int) -> Unit) {
        val value = words("$now$unit", 16f, bright)
        put(LinearLayout(this).apply { addView(words(label, 16f, plain), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)); addView(value) }, 20)
        put(SeekBar(this).apply {
            min = lo; max = hi; progress = now; thumbTintList = ColorStateList.valueOf(bright); progressTintList = ColorStateList.valueOf(bright); progressBackgroundTintList = ColorStateList.valueOf(Color.parseColor("#7a868b")); contentDescription = label; setPadding(dp(14), dp(12), dp(14), dp(12))
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener { private var notch = -1; override fun onProgressChanged(s: SeekBar, v: Int, user: Boolean) { value.text = "$v$unit"; if (user) { set(v); val step = (v - lo) * 24 / (hi - lo); if (step != notch) { notch = step; if (v == lo || v == hi) feel.edge() else feel.tick() } } }; override fun onStartTrackingTouch(s: SeekBar) {}; override fun onStopTrackingTouch(s: SeekBar) {} })
        })
    }

    private fun colours(label: String, all: List<Pair<String, Int>>, chosen: () -> List<Int>, tap: (Int) -> Unit) {
        put(words(label, 16f, plain), 20)
        val dots = mutableListOf<Pair<View, Int>>()
        fun paint() = dots.forEach { (v, c) -> val on = c in chosen(); v.isSelected = on; (v as FrameLayout).background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(Color.BLACK); setStroke(dp(2), if (on) c else Color.TRANSPARENT) }; v.getChildAt(0).alpha = if (on) 1f else .5f }
        val line = LinearLayout(this)
        all.forEach { (name, c) -> line.addView(FrameLayout(this).apply { contentDescription = name; addView(View(context).apply { background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(c) } }, FrameLayout.LayoutParams(dp(26), dp(26), Gravity.CENTER)); setOnClickListener { feel.press(); tap(c); paint(); animate().scaleX(1.18f).scaleY(1.18f).setDuration(80).withEndAction { animate().scaleX(1f).scaleY(1f).setDuration(260).start() }.start() }; dots += this to c }, LinearLayout.LayoutParams(dp(48), dp(48)).apply { marginEnd = dp(2) }) }
        paint(); put(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(line) }, 6)
    }

    private fun switch(label: String, now: Boolean, about: String? = null, set: (Boolean) -> Unit) {
        put(Switch(this).apply { text = label; textSize = 16f; setTextColor(plain); typeface = resources.getFont(R.font.saira_400); isChecked = now; minHeight = dp(48); thumbTintList = ColorStateList(arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()), intArrayOf(bright, soft)); trackTintList = ColorStateList(arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()), intArrayOf(bright, soft)); setOnCheckedChangeListener { _, on -> feel.press(); set(on) } }, 12)
        if (about != null) list.addView(words(about, 15f, soft))
    }

    private fun link(label: String, about: String, tap: () -> Unit) = put(LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; background = shape(edge); setPadding(dp(16), dp(14), dp(16), dp(14)); addView(words(label, 16f, plain)); addView(words(about, 14f, soft), LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(4) }); setOnClickListener { feel.press(); tap() } }, 18)
}
