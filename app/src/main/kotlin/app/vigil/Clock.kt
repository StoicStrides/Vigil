package app.vigil

import android.app.Activity
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.graphics.Color
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.os.BatteryManager
import android.os.Bundle
import android.os.SystemClock
import android.service.dreams.DreamService
import android.view.Gravity
import android.view.View
import android.view.Window
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import kotlin.math.abs
import kotlin.math.log10

/** The whole clock, for both of the ways that it can be on the screen: as an app, and as Android's screen saver. */
class ClockScreen(context: Context, private val window: Window, demo: Boolean, private val settings: () -> Unit, private val close: () -> Unit) : FrameLayout(context), SensorEventListener {
    private val store = Store.of(context)
    val sky = NightView(context, demo)
    private val feel = Feel(context)
    private val strip = LinearLayout(context).apply { gravity = Gravity.CENTER; visibility = GONE }
    private val edit = Edit(context, store, feel, settings, { change(false) }) { sky.lift(it) }.also { e -> sky.onMove = e::hush; sky.onDone = { change(false) } }
    private val inside = FrameLayout(context)
    private val sensors = context.getSystemService(SensorManager::class.java)
    private var seen = 0f; private var lux = -1f; private val settle = Runnable { judge() }; private var darkSince = 0L; private var lightSince = 0L; private var quarter = 90f
    private val hide = Runnable { strip.animate().alpha(0f).setDuration(250).withEndAction { strip.visibility = GONE } }

    init {
        setBackgroundColor(Color.BLACK)
        inside.addView(sky, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
        inside.addView(strip, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT, Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL).apply { bottomMargin = dp(22) })
        inside.addView(edit, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT)); addView(inside)
        sky.onHold = { change(true) }
        sky.onSwipe = { way -> val l = store.looks(); feel.edge(); if (l.size > 1) store.wear(l[(l.indexOfFirst { it.name == store.wearing } + way).mod(l.size)]) else store.world = World.entries.let { it[(it.indexOf(store.world) + way).mod(it.size)] } }
        sky.onPace = { pace(window, it) }
        sky.onDark = { if (strip.visibility == VISIBLE) { removeCallbacks(hide); hide.run() } else show() }
    }

    /** Says so if Vigil can't hear anything, instead of looking as though nobody had written. */
    private val deaf = Button(context).apply {
        isAllCaps = false; textSize = 15f; typeface = resources.getFont(R.font.saira_400); setTextColor(Color.parseColor("#ffc27a")); background = null; stateListAnimator = null; visibility = GONE; setShadowLayer(dp(5).toFloat(), 0f, 0f, Color.BLACK)
        setOnClickListener { feel.press(); if (Listener.allowed(context)) { Listener.again(context, true); settings() } else runCatching { context.startActivity(Intent(android.provider.Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) } }
    }.also { inside.addView(it, LayoutParams(LayoutParams.WRAP_CONTENT, dp(48), Gravity.TOP or Gravity.CENTER_HORIZONTAL).apply { topMargin = dp(8) }) }
    private var tries = 0
    private val listen = object : Runnable { override fun run() {
        val may = Listener.allowed(context); if (may && Inbox.listener != null || sky.demo) { deaf.visibility = GONE; tries = 0; return }
        when (tries++) { 0 -> if (may) Listener.again(context, false); 1 -> if (may) Listener.again(context, true) }
        if (!may || tries > 2) { deaf.text = if (may) "Android hasn't let Vigil back in to your notifications. Tap to try again" else "Vigil isn't allowed to see your notifications. Tap to allow it"; if (deaf.visibility != VISIBLE && tries < 5) { deaf.alpha = 0f; deaf.visibility = VISIBLE; deaf.animate().alpha(1f).setDuration(500).start() } else if (tries > 8) deaf.visibility = GONE }
        postDelayed(this, if (tries > 8) 60_000 else 4_000)
    } }

    /** Holding the clock brings up everything that can be changed about it. */
    fun change(on: Boolean) { if (on == sky.editing) return; sky.lend(on); sky.editing = on; if (on) { removeCallbacks(hide); strip.visibility = GONE; edit.open() } else edit.shut() }
    val changing get() = sky.editing

    private fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()

    private fun show() {
        strip.removeAllViews()
        fun add(text: String, on: Boolean = false, tap: () -> Unit) = strip.addView(Button(context).apply {
            this.text = text; isAllCaps = false; textSize = 16f; typeface = resources.getFont(R.font.saira_400); setTextColor(if (on) store.colours.last() else Color.parseColor("#a9b5ba")); stateListAnimator = null; background = null; setShadowLayer(dp(5).toFloat(), 0f, 0f, Color.BLACK)
            setPadding(dp(18), 0, dp(18), 0); minWidth = 0; minimumWidth = 0; minHeight = dp(50); minimumHeight = dp(50); setOnClickListener { feel.press(); tap() }
        }, LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, dp(50)))
        add(if (store.namesOnly) "Names only" else "Whole messages", store.namesOnly) { store.namesOnly = !store.namesOnly; show() }
        add("Change the clock") { change(true) }
        add("Set-up") { settings() }
        add("Close") { close() }
        strip.animate().cancel()
        if (strip.visibility != VISIBLE) {
            // They rise out of the dark one after another.
            for (i in 0 until strip.childCount) strip.getChildAt(i).apply { alpha = 0f; translationY = dp(14).toFloat(); animate().alpha(1f).translationY(0f).setStartDelay(i * 55L).setDuration(320).setInterpolator(android.view.animation.DecelerateInterpolator(2f)).start() }
        }
        strip.alpha = 1f; strip.visibility = VISIBLE; removeCallbacks(hide); postDelayed(hide, 7000)
    }

    /** A screen saver can't turn the screen round, so if the phone thinks it's upright the clock turns itself. */
    override fun onMeasure(w: Int, h: Int) {
        val pw = MeasureSpec.getSize(w); val ph = MeasureSpec.getSize(h); val up = ph > pw
        inside.measure(MeasureSpec.makeMeasureSpec(if (up) ph else pw, MeasureSpec.EXACTLY), MeasureSpec.makeMeasureSpec(if (up) pw else ph, MeasureSpec.EXACTLY))
        inside.rotation = if (up) quarter else 0f
        setMeasuredDimension(pw, ph)
    }
    override fun onLayout(ch: Boolean, l: Int, t: Int, r: Int, b: Int) {
        val x = (r - l - inside.measuredWidth) / 2; val y = (b - t - inside.measuredHeight) / 2
        inside.layout(x, y, x + inside.measuredWidth, y + inside.measuredHeight)
    }

    private var plugged = false; private var known = false
    /** Android sends this whenever anything about the battery changes, so nothing has to be asked. */
    private val battery = object : BroadcastReceiver() { override fun onReceive(c: Context, i: Intent) { Session.note(i); if (test == null) read(i) } }
    /** A pretend battery, for trying things out with. */
    var test: Charge? = null; set(v) { field = v; if (v != null) sky.power(v) }
    private fun read(i: Intent) {
        val on = i.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) != 0; val left = if (on) runCatching { context.getSystemService(BatteryManager::class.java).computeChargeTimeRemaining() }.getOrDefault(-1L) else -1L
        sky.power(Charge((i.getIntExtra(BatteryManager.EXTRA_LEVEL, 0) / i.getIntExtra(BatteryManager.EXTRA_SCALE, 100).toFloat()).coerceIn(0f, 1f), on, if (left > 0) (left / 60_000).toInt() + 1 else -1))
        if (known && plugged && !on) sky.startle(); plugged = on; known = true
    }

    fun start() {
        Session.begin(); tries = 0; removeCallbacks(listen); postDelayed(listen, 1_500)
        context.registerReceiver(battery, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
        sensors.getDefaultSensor(Sensor.TYPE_LIGHT)?.let { sensors.registerListener(this, it, SensorManager.SENSOR_DELAY_NORMAL, 1_000_000) }
        sensors.getDefaultSensor(Sensor.TYPE_ACCELEROMETER)?.let { sensors.registerListener(this, it, SensorManager.SENSOR_DELAY_NORMAL) }
        shine()
    }

    fun stop() { change(false); removeCallbacks(listen); Backups.daily(context); sensors.unregisterListener(this); removeCallbacks(settle); runCatching { context.unregisterReceiver(battery) }; Session.end(store) }

    override fun onAccuracyChanged(s: Sensor?, a: Int) {}
    override fun onSensorChanged(e: SensorEvent) {
        if (e.sensor.type == Sensor.TYPE_ACCELEROMETER) {
            // Only needed once, to know which way round it has been stood.
            if (abs(e.values[0]) > 3) { quarter = if (e.values[0] > 0) 90f else -90f; requestLayout() }
            sensors.unregisterListener(this, e.sensor); return
        }
        seen = e.values[0]; judge()
    }

    /** The sensor only speaks when the light changes, so this carries on by itself until it has made up its mind. */
    private fun judge() {
        val now = SystemClock.elapsedRealtime(); lux = if (lux < 0) seen else lux + (seen - lux) * .4f; if (abs(lux - seen) < .3f + seen * .02f) lux = seen
        // Waits a few seconds and leaves a gap between the two, so that a passing shadow doesn't set it off.
        val dim = lux < store.nightLux; val clear = lux > store.nightLux * 1.5f + 2
        if (!dim) darkSince = 0 else if (darkSince == 0L) darkSince = now
        if (!clear) lightSince = 0 else if (lightSince == 0L) lightSince = now
        if (dim && now - darkSince > 2500) sky.dark = true
        if (clear && now - lightSince > 2500) sky.dark = false
        shine(); removeCallbacks(settle)
        if (lux != seen || dim && !sky.dark || clear && sky.dark) postDelayed(settle, 600)
    }

    /** Sets how bright the screen is, from how bright the room is. */
    private fun shine() {
        if (lux < 0) return
        val night = sky.dark && store.night
        val b = (if (night) lerp(.004f, .1f, store.nightLevel / 100f) else (.03f + .17f * log10(1 + lux)).coerceAtMost(.7f) * store.screen / 100f).coerceIn(.002f, 1f)
        val a = window.attributes
        if (abs(a.screenBrightness - b) > .012f || night && abs(a.screenBrightness - b) > .002f) { a.screenBrightness = b; window.attributes = a }
    }

    companion object {
        /** The slowest of the screen's rates that's still enough, or its fastest if none is. 0 is for when hardly anything changes. */
        fun rate(all: List<Float>, want: Int): Float? = if (want == 0) all.minOrNull() else all.filter { it > want - 2 }.minOrNull() ?: all.maxOrNull()

        /** The fastest that the screen can go while anything's moving, and the slowest while only the clock is on. */
        fun pace(w: Window, want: Int) {
            val screen = w.decorView.display ?: return; val now = screen.mode
            // Only between speeds that the screen can change without a flicker, if it says which those are.
            val smooth = now.alternativeRefreshRates
            val same = screen.supportedModes.filter { it.physicalWidth == now.physicalWidth && it.physicalHeight == now.physicalHeight && (smooth.isEmpty() || it.modeId == now.modeId || smooth.any { r -> r == it.refreshRate }) }
            val rate = rate(same.map { it.refreshRate }, want) ?: return; val best = same.first { it.refreshRate == rate }
            if (w.attributes.preferredDisplayModeId != best.modeId) w.attributes = w.attributes.apply { preferredDisplayModeId = best.modeId; preferredRefreshRate = best.refreshRate }
            if (android.os.Build.VERSION.SDK_INT >= 35) w.setFrameRatePowerSavingsBalanced(want == 0)
        }

        fun prepare(w: Window) {
            w.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
            w.attributes = w.attributes.apply { layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS }
            w.setDecorFitsSystemWindows(false)
            w.insetsController?.let { it.hide(WindowInsets.Type.systemBars()); it.systemBarsBehavior = WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE }
        }
    }
}

/** How the battery and the heat went while the clock was on, so that it can be judged on a real phone. */
object Session {
    private var from = 0L; private var first = -1; private var now = -1; private var warm = 0; private var plug = 0
    fun begin() { from = SystemClock.elapsedRealtime(); first = -1; warm = 0; plug = 0 }
    fun note(i: Intent) {
        now = i.getIntExtra(BatteryManager.EXTRA_LEVEL, -1) * 100 / i.getIntExtra(BatteryManager.EXTRA_SCALE, 100); if (first < 0) first = now
        warm = maxOf(warm, i.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0)); plug = maxOf(plug, i.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0))
    }
    fun end(s: Store) {
        val m = (SystemClock.elapsedRealtime() - from) / 60_000
        if (m < 5 || first < 0) return
        s.session = "${if (m >= 60) "${m / 60} h ${m % 60} min" else "$m min"} ${if (plug == BatteryManager.BATTERY_PLUGGED_WIRELESS) "on the wireless charger" else if (plug > 0) "plugged in" else "on battery"}. Battery went from $first% to $now%, and the warmest it got was ${"%.1f".format(warm / 10f)}°C."
    }
}

class ClockActivity : Activity() {
    private lateinit var screen: ClockScreen
    private val unplugged = object : BroadcastReceiver() { override fun onReceive(c: Context, i: Intent) = finish() }
    private var byCharger = false

    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        val demo = intent.getBooleanExtra("demo", false)
        screen = ClockScreen(this, window, demo, { startActivity(Intent(this, SettingsActivity::class.java)) }, { finish() })
        setContentView(screen); ClockScreen.prepare(window)
        if (demo) screen.sky.samples = NightView.SAMPLES.take(intent.getIntExtra("many", 3))
        intent.getIntExtra("battery", -1).let { if (demo && it >= 0) screen.test = Charge(it / 100f, intent.getBooleanExtra("charging", true), 33) }
        if (demo && intent.getBooleanExtra("visitor", false)) screen.sky.postDelayed({ screen.sky.passBy() }, 3000)
        val peek = intent.getIntExtra("peek", -1); if (demo && peek >= 0) screen.sky.postDelayed({ screen.sky.peek(peek) }, 6000)
        if (b == null && intent.getBooleanExtra("change", false)) screen.postDelayed({ screen.change(true) }, 700)
        byCharger = intent.getBooleanExtra("charger", false)
        if (byCharger) registerReceiver(unplugged, IntentFilter(Intent.ACTION_POWER_DISCONNECTED))
    }
    /** Android brings back the same clock instead of opening another, so whatever it was opened for before has to end. */
    override fun onNewIntent(i: Intent) { super.onNewIntent(i); setIntent(i); if (i.getBooleanExtra("demo", false) || screen.sky.demo) recreate() else if (i.getBooleanExtra("change", false)) screen.postDelayed({ screen.change(true) }, 400) }
    @Deprecated("Android's newer way needs a library") override fun onBackPressed() { if (screen.changing) screen.change(false) else @Suppress("DEPRECATION") super.onBackPressed() }
    override fun onResume() { super.onResume(); screen.start() }
    override fun onPause() { screen.stop(); super.onPause() }
    override fun onDestroy() { if (byCharger) unregisterReceiver(unplugged); super.onDestroy() }
    override fun onWindowFocusChanged(has: Boolean) { super.onWindowFocusChanged(has); if (has) ClockScreen.prepare(window) }
}

class ClockDream : DreamService() {
    private var screen: ClockScreen? = null
    override fun onAttachedToWindow() {
        super.onAttachedToWindow(); isInteractive = true; isFullscreen = true; isScreenBright = true
        screen = ClockScreen(this, window, false, { startActivity(Intent(this, SettingsActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)); wakeUp() }, { wakeUp() }).also { setContentView(it) }
        ClockScreen.prepare(window)
    }
    override fun onDreamingStarted() { super.onDreamingStarted(); screen?.start() }
    override fun onDreamingStopped() { screen?.stop(); super.onDreamingStopped() }
}
