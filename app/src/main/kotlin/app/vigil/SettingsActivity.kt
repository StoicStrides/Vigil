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
        val preview = NightView(this, examples = true, picture = true).apply { samples = NightView.SAMPLES.take(2); importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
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
        if (b == null) arrived(intent)
    }

    override fun onNewIntent(i: Intent) { super.onNewIntent(i); arrived(i) }

    // The whole set-up: to and from other devices, and backups

    /** A set-up that another app has handed over, such as one that Filex has just brought. */
    private fun arrived(i: Intent?) { when (i?.action) { Intent.ACTION_VIEW -> i.data; Intent.ACTION_SEND -> i.getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java); else -> null }?.let(::offer) }

    private fun say(t: String) { AlertDialog.Builder(this).setMessage(t).setPositiveButton("OK", null).show() }

    private fun offer(from: Uri) {
        val p = try { Backups.read(this, from) } catch (e: Kit.Bad) { say(e.message!!); return }
        val backup = p.device == "phone" && p.own.isNotEmpty(); val older = store.changed > p.saved && p.saved > 0
        val about = "${if (p.device == "laptop") "From your laptop" else "From a phone"}, saved ${Backups.day(p.saved)}.${if (older) " You've changed things here since then." else ""}\n\nIt brings its scenes, clocks, colours${if (p.looks.isNotEmpty()) ", ${p.looks.size} saved look${if (p.looks.size == 1) "" else "s"}" else ""}${if (p.people.isNotEmpty()) " and who's which creature" else ""}. A copy of what's here now is kept first, under Backups."
        AlertDialog.Builder(this).setTitle("Use this set-up?").setMessage(about).setPositiveButton("Use it") { _, _ -> use(p, false) }.setNegativeButton("Cancel", null).apply { if (backup) setNeutralButton("Put back everything") { _, _ -> use(p, true) } }.show()
    }
    private fun use(p: Kit.Pack, whole: Boolean) {
        if (!Backups.keep(this, if (whole) "Before putting one back" else "Before a new set-up")) { say("Vigil couldn't keep a copy of what's here now, so it hasn't changed anything. The phone may be full."); return }
        store.take(p, whole); Inbox.listener?.reread(); feel.press(); build()
    }

    private fun send() {
        AlertDialog.Builder(this).setTitle("Send your set-up").setMessage("It makes one small file and lets you pick what to send it with. Choose Filex, then open the file on the other device.\n\nIt never has any messages in it. Including people adds the names of everyone who's written to you.")
            .setPositiveButton("Send") { _, _ -> Backups.send(this, true) }.setNeutralButton("Without people") { _, _ -> Backups.send(this, false) }.setNegativeButton("Cancel", null).show()
    }

    private fun backups() {
        val all = Backups.all(this); if (all.isEmpty()) { say("There aren't any yet. Vigil keeps one a day by itself when you've changed something."); return }
        AlertDialog.Builder(this).setTitle("Backups").setItems(all.map { "${Backups.day(it.time).replaceFirstChar(Char::uppercase)}\n${it.why}" }.toTypedArray()) { _, i ->
            val p = try { Kit.read(all[i].file.readText()) } catch (e: Exception) { say((e as? Kit.Bad)?.message ?: "Vigil couldn't open that one."); return@setItems }
            AlertDialog.Builder(this).setTitle("Put this one back?").setMessage("Everything goes back to how it was ${Backups.day(all[i].time)}. A copy of what's here now is kept first.").setPositiveButton("Put it back") { _, _ -> use(p, true) }.setNegativeButton("Cancel", null).show()
        }.setPositiveButton("Done", null).show()
    }

    @Deprecated("Android's newer way needs a library") override fun onActivityResult(q: Int, how: Int, i: Intent?) {
        super.onActivityResult(q, how, i); val at = i?.data ?: return; if (how != RESULT_OK) return
        when (q) {
            OPEN -> offer(at)
            FOLDER -> { val may = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION; runCatching { store.folder.ifEmpty { null }?.let { contentResolver.releasePersistableUriPermission(Uri.parse(it), may) } }; runCatching { contentResolver.takePersistableUriPermission(at, may); store.folder = at.toString() }.onFailure { say("Android wouldn't let Vigil keep using that folder. Try another one.") }; Backups.now(this) { if (!isFinishing) { say(it); build() } } }
        }
    }
    @Suppress("DEPRECATION") private fun pick(i: Intent, q: Int) { try { startActivityForResult(i, q) } catch (e: android.content.ActivityNotFoundException) { say("This phone doesn't have Android's file picker.") } }
    /** What the chosen folder is called. */
    private fun folder() = runCatching { android.provider.DocumentsContract.getTreeDocumentId(Uri.parse(store.folder)).substringAfter(':').ifEmpty { "your storage" } }.getOrDefault("your folder")

    override fun onResume() { super.onResume(); build(); ClockScreen.pace(window, 120); if (Inbox.listener == null) { Listener.again(this, false); list.postDelayed({ if (!isFinishing && !isDestroyed) build() }, 1500) }; sensors.getDefaultSensor(Sensor.TYPE_LIGHT)?.let { sensors.registerListener(this, it, SensorManager.SENSOR_DELAY_UI) } }
    override fun onPause() { sensors.unregisterListener(this); super.onPause() }
    override fun onAccuracyChanged(s: Sensor?, a: Int) {}
    override fun onSensorChanged(e: SensorEvent) { luxText?.text = "The room is at ${e.values[0].roundToInt()} now." }

    private fun allowed() = Listener.allowed(this)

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
                it.addView(pill("Allow notifications", true) { runCatching { startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS)) } }, share())
                it.addView(pill("Vigil's page") { runCatching { startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:$packageName"))) } }, share())
            }
        }

        head("How it looks")
        note("Hold a finger on the clock. Everything about it can be changed there while you watch: the scene, the numbers, the battery, colours, messages and what happens at night. Swipe across the dark for the next look.")
        row { it.addView(pill("Change it now") { startActivity(Intent(this, ClockActivity::class.java).putExtra("change", true)) }, share()) }

        val one = store.world.habitat.one; val many = store.world.habitat.many
        head("People")
        val known = store.people(store.world.habitat).size
        link("Everyone who writes to you", if (known == 0) "Fills in as they do" else "$known so far. Choose which $one they are, their colour, how close they come and who buzzes") { who(one) }
        if (allowed()) Inbox.tally.let { t ->
            val left = listOf(t.silent to "silent", t.charging to "about charging", t.ongoing to "always there").filter { it.first > 0 }.joinToString(", ") { "${it.first} ${it.second}" }
            if (Inbox.listener == null) link("Not connected to your notifications", "Android hasn't started Vigil's listener again. Tap to make it") { Listener.again(this, true); list.postDelayed({ if (!isDestroyed) build() }, 1500) }
            else link("Listening for notifications", (if (t.waiting == 0) "Nobody's waiting" else "${t.waiting} waiting") + (if (left.isEmpty()) "" else ". Left out: $left") + (if (Inbox.heard > 0) ". Last heard something at ${android.text.format.DateFormat.getTimeFormat(this).format(java.util.Date(Inbox.heard))}" else "")) { Inbox.listener?.reread(); list.postDelayed({ if (!isDestroyed) build() }, 400) }
        }
        switch("Silent notifications too", store.silentToo) { store.silentToo = it; Inbox.listener?.reread() }
        three("The phone's own charging notices", listOf("show" to "Show them", "hide" to "Hide them here", "clear" to "Clear them from the phone"), store.chargeNotice) { store.chargeNotice = it; Inbox.listener?.reread() }

        head("Your set-up")
        note("Take your scenes, clocks, colours, looks and people to another device, or get them from one. Vigil has no internet access, so it makes a file and Filex carries it.")
        row {
            it.addView(pill("Send it") { send() }, share())
            it.addView(pill("Open one") { pick(Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"), OPEN) }, share())
        }
        val last = Backups.all(this).firstOrNull()
        link("Backups", if (last == null) "Vigil keeps one a day by itself when something's changed" else "The last was ${Backups.day(last.time)}. Tap to put one back") { backups() }
        row {
            it.addView(pill("Back up now") { Backups.now(this) { t -> if (!isFinishing) { say(t); build() } } }, share())
            it.addView(pill(if (store.folder.isEmpty()) "Also use a folder" else "Change folder") { pick(Intent(Intent.ACTION_OPEN_DOCUMENT_TREE), FOLDER) }, share())
        }
        note(if (store.folder.isEmpty()) "Vigil's own backups go if you uninstall it. Ones in a folder don't." else "Also kept in ${folder()}, one for each day.")

        head("Touch")
        switch("Haptics", store.haptics, "$many and everything else feel different under your finger.") { store.haptics = it; build() }
        if (store.haptics) switch("Buzz when anybody writes", store.buzz, "It may rattle on a hard stand. You can choose just a few people instead, above.") { store.buzz = it }

        head("On the charger")
        switch("Open by itself on the wireless charger", store.autoOpen && Settings.canDrawOverlays(this), "Android only allows this for apps that may appear on top of others, so it asks you for that first.") {
            store.autoOpen = it; if (it && !Settings.canDrawOverlays(this)) runCatching { startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName"))) }
        }
        link("Use it as the screen saver instead", "Opens Android's own setting, if your phone has it") { runCatching { startActivity(Intent(Settings.ACTION_DREAM_SETTINGS)) }.onFailure { AlertDialog.Builder(this).setMessage("This phone doesn't offer Android's screen saver setting.").setPositiveButton("OK", null).show() } }

        head("Screen and battery")
        choose("Smoothness while they drift", listOf(30 to "30 Hz", 60 to "60 Hz", 120 to "120 Hz"), store.frames) { store.frames = it }
        note("Lower is cooler and easier on the battery. Anything you touch is always as smooth as the screen can go, and with only the clock on it draws once a minute.")
        luxText = note("Stand the phone where it will be, and this shows how bright the room is.")
        note(store.session.ifEmpty { "After the clock has been on for a few minutes, how the battery and heat went shows here." }.let { if (store.session.isEmpty()) it else "Last time: $it" })

        // The page settles into place the first time you see it.
        if (fresh) { fresh = false; for (i in 0 until minOf(14, list.childCount)) list.getChildAt(i).apply { alpha = 0f; translationY = dp(22).toFloat(); animate().alpha(1f).translationY(0f).setStartDelay(60 + i * 35L).setDuration(420).setInterpolator(android.view.animation.DecelerateInterpolator(2.2f)).start() } }
    }

    private fun who(one: String) {
        val here = store.world.habitat; val people = store.people(here); val a = if (one[0] in "aeiou") "an" else "a"
        if (people.isEmpty()) { AlertDialog.Builder(this).setMessage("Nobody yet. Everyone who writes to you gets $a $one of their own, and you can change it here.").setPositiveButton("OK", null).show(); return }
        AlertDialog.Builder(this).setTitle("People").setItems(people.map { "${it.name}  ·  ${named(it.creature)}" }.toTypedArray()) { _, i -> person(people[i].key, one) }.setNegativeButton("Forget everyone") { _, _ -> store.forgetEveryone(); build() }.setPositiveButton("Done") { _, _ -> build() }.show()
    }
    private fun named(id: String) = if (id == "none") "Not shown" else Kind.entries.firstOrNull { it.id == id }?.label ?: "Not met here yet"

    /** Everything that can be different about one person. */
    private fun person(key: String, one: String) {
        val here = store.world.habitat; val p = store.person(key, here) ?: return; val near = listOf("Far away", "As usual", "Close"); val pace = listOf("Slowly", "As usual", "Quickly"); val from = listOf("The left", "Either side", "The right"); val inks = listOf("Its own" to 0) + Store.CLOCK
        fun ask(title: String, all: List<String>, now: Int, pick: (Int) -> Unit) = AlertDialog.Builder(this).setTitle(title).setSingleChoiceItems(all.toTypedArray(), now) { d, n -> feel.press(); pick(n); d.dismiss(); person(key, one) }.setOnCancelListener { person(key, one) }.show()
        AlertDialog.Builder(this).setTitle(p.name).setItems(arrayOf("${one.replaceFirstChar { it.uppercase() }}:  ${named(p.creature)}", "Colour:  ${inks.firstOrNull { it.second == p.ink }?.first ?: "Its own"}", "How close:  ${near[p.near + 1]}", "Moves:  ${pace[p.pace + 1]}", "Comes from:  ${from[p.from + 1]}", "Buzz when they write:  ${if (p.buzz) "Yes" else "No"}")) { _, i ->
            when (i) {
                0 -> { val ids = Kind.entries.filter { it.habitat == here }.map { it.id } + "none"; ask(p.name, ids.map { named(it) }, ids.indexOf(p.creature)) { store.setWho(key, p.name, here, ids[it]) } }
                1 -> ask("Colour for ${p.name}", inks.map { it.first }, inks.indexOfFirst { it.second == p.ink }) { store.change(p, ink = inks[it].second) }
                2 -> ask("How close ${p.name} comes", near, p.near + 1) { store.change(p, near = it - 1) }
                3 -> ask("How ${p.name} moves", pace, p.pace + 1) { store.change(p, pace = it - 1) }
                4 -> ask("Which side ${p.name} comes from", from, p.from + 1) { store.change(p, from = it - 1) }
                else -> { store.change(p, buzz = !p.buzz); person(key, one) }
            }
        }.setPositiveButton("Back") { _, _ -> who(one) }.show()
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

    private fun three(label: String, all: List<Pair<String, String>>, now: String, set: (String) -> Unit) {
        put(words(label, 16f, plain)); row { for ((v, t) in all) it.addView(pill(t, v == now) { set(v); build() }, share()) }
    }

    private fun link(label: String, about: String, tap: () -> Unit) = put(LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; background = shape(edge); setPadding(dp(16), dp(14), dp(16), dp(14)); addView(words(label, 16f, plain)); addView(words(about, 14f, soft), LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(4) }); setOnClickListener { feel.press(); tap() } }, 18)

    private companion object { const val OPEN = 1; const val FOLDER = 2 }
}
