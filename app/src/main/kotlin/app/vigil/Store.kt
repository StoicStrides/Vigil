package app.vigil

import android.content.Context
import android.content.SharedPreferences
import android.graphics.Color
import org.json.JSONArray
import org.json.JSONObject

/** The settings that drawing needs, read once and kept, because looking them up again for every frame would be wasteful. */
class Look(s: Store) {
    val world = s.world
    val pulse = s.pulse; val colours = s.colours.toIntArray(); val darkest = s.darkest / 100f; val brightest = maxOf(s.darkest, s.brightest) / 100f; val steady = s.brightest / 100f; val breath = s.breath.toFloat()
    val weight = s.weight; val clockSize = s.clockSize / 100f; val date = s.date
    val moving = s.moving; val speed = s.speed / 100f; val matching = s.tint == "clock"; val frames = s.frames
    val moon = s.moon / 100f; val eyeLight = s.eyeLight
    val style = Style.of(s.style); val power = Power.of(s.power); val powerWhen = s.powerWhen; val turn = s.turn; val atX = s.atX.toFloat(); val atY = s.atY.toFloat(); val alarm = s.alarm; val seconds = s.seconds
    /** Anyone's own colour, unless it's been changed: 0 is their own, 1 is the clock's, and anything else is a colour. */
    val nameInk = s.nameInk; val textInk = s.textInk; val textSize = s.textSize / 100f
    val dated = Dated.of(s.dateStyle); val dateAt = s.dateAt; val dateFace = s.dateFace; val dateSize = s.dateSize / 100f; val dateX = s.dateX.toFloat(); val dateY = s.dateY.toFloat(); val dateInk = s.dateInk; val drift = s.drift; val idle = s.idle; val full = s.full.coerceIn(50, 100) / 100f
    val busy = s.busy; val realMoon = s.realMoon
    val bend = s.bend; val swirl = s.swirl; val meteors = s.meteors; val surge = s.surge; val wake = s.wake; val daylight = s.daylight
    val namesOnly = s.namesOnly; val night = s.night; val nightColour = s.nightColour; val nightLevel = s.nightLevel / 100f; val nightShow = s.nightShow
}

/** Everything that can be changed. It's all kept on this phone, and nowhere else. */
class Store private constructor(private val prefs: SharedPreferences) {
    private var scene by text("scene", World.OCEAN.id)
    var world: World
        get() = World.entries.firstOrNull { it.id == scene } ?: World.OCEAN
        set(v) { scene = v.id }

    var pulse by text("pulse", "arrive")             // always, arrive, off
    /** Each scene keeps its own clock, battery and colours. What you choose in one leaves the others alone. */
    var style by scoped("style", Style.GLASS.id)
    var power by scoped("power", Power.OFF.id)
    var powerWhen by text("powerWhen", "always")     // always, charging, low, touch
    var atX by scopedNumber("atX", 0)
    var atY by scopedNumber("atY", 0)
    var turn by text("turn", "roll")                 // roll, fade, sink, dust
    var alarm by flag("alarm", false)
    var seconds by flag("seconds", false)
    /** What colour names and messages are: 0 is that person's, 1 is the clock's, 2 is soft white, and anything else is a colour. */
    var nameInk by number("nameInk", 0)
    var textInk by number("textInk", 2)
    var textSize by number("textSize", 100)
    var busy by number("busy", 8)
    var realMoon by flag("realMoon", false)
    var bend by flag("bend", true)
    /** Whether the gas round the black hole keeps turning when nobody's written. */
    var swirl by flag("swirl", true)
    var meteors by flag("meteors", true)
    var surge by flag("surge", true)
    var wake by flag("wake", true)
    var daylight by flag("daylight", true)
    /** Each scene keeps colours of its own. */
    var colours: List<Int>
        get() = prefs.getString("colours:" + scene, null)?.split(",")?.mapNotNull { it.toIntOrNull() }?.ifEmpty { null } ?: world.colours
        set(v) = prefs.edit().putString("colours:" + scene, v.joinToString(",")).apply()
    /** In the forest: how strong the moon is, and what colour the light from their eyes is. */
    var moon by number("moon", 50)
    var eyeLight by text("eyeLight", "own")          // own, plain
    var darkest by number("darkest", 55)
    var brightest by number("brightest", 100)
    var breath by number("breath", 8)
    var weight by scopedNumber("weight", 200)
    var clockSize by scopedNumber("clockSize", 100)
    var date by flag("date", false)

    var dateStyle by scoped("dateStyle", Dated.FULL.id)
    /** What the date starts from: under or above the time, or in a corner. It can be dragged anywhere from there. */
    var dateAt by scoped("dateAt", "under")          // under, above, tl, tr, bl, br
    var dateFace by scoped("dateFace", "own")        // own, thin, regular, bold, old
    var dateSize by scopedNumber("dateSize", 100)
    var dateX by scopedNumber("dateX", 0)
    var dateY by scopedNumber("dateY", 0)
    var dateInk by scopedNumber("dateInk", 1)
    /** How far everything that's always lit wanders, to protect the screen. */
    var drift by text("drift", "little")             // just, little, far, all
    /** Whether the small movements carry on when nobody's written: the light on the charging line, the water and so on. */
    var idle by text("idle", "rest")                 // rest, charging, always
    /** How full counts as full, for a phone that's told to stop before it gets there. */
    var full by number("full", 100)
    /** What happens to the phone's own notices about charging. */
    var chargeNotice by text("chargeNotice", "hide")       // show, hide, clear

    var moving by flag("moving", true)
    var speed by number("speed", 100)
    var tint by text("tint", "own")                  // own, clock
    /** How many times a second creatures are drawn while they drift. Anything you touch always gets everything the screen has. */
    var frames by number("frames", 120)

    var haptics by flag("haptics", true)
    var buzz by flag("buzz", false)

    var namesOnly by flag("namesOnly", false)
    var silentToo by flag("silentToo", false)

    var night by flag("night", true)
    var nightLux by number("nightLux", 8)
    var nightColour by number("nightColour", NIGHT[0].second)
    var nightLevel by number("nightLevel", 40)
    var nightShow by text("nightShow", "same")       // same, names, nothing

    var screen by number("screen", 100)
    var autoOpen by flag("autoOpen", false)

    /** How the last stretch on the charger went, for the settings page. */
    var session by text("session", "")

    /** Who is which creature, in each kind of place. "none" means that they're never shown. */
    private fun who() = JSONObject(prefs.getString("who", null) ?: "{}")
    /** [pace] is -1 for slower than everybody else and 1 for faster. [from] is the side they come from, -1 for the left and 1 for the right.
     * [ink] is 0 for whatever colour their creature is. [near] is -1 for far away, 0 for as usual, and 1 for close. [buzz] is whether the phone buzzes for them. */
    class Person(val key: String, val name: String, val creature: String, val ink: Int = 0, val near: Int = 0, val buzz: Boolean = false, val pace: Int = 0, val from: Int = 0)
    private fun person(k: String, o: JSONObject, h: Habitat) = Person(k, o.optString("name"), if (o.optBoolean("hidden")) "none" else o.optString(h.name, ""), o.optInt("ink"), o.optInt("near"), o.optBoolean("buzz"), o.optInt("pace"), o.optInt("from"))
    /** What's been chosen for one person, if anything has. */
    fun person(key: String, h: Habitat): Person? = who().optJSONObject(key)?.let { person(key, it, h) }
    fun change(p: Person, ink: Int = p.ink, near: Int = p.near, buzz: Boolean = p.buzz, pace: Int = p.pace, from: Int = p.from) { val w = who(); val o = w.optJSONObject(p.key) ?: JSONObject().put("name", p.name); o.put("ink", ink).put("near", near).put("buzz", buzz).put("pace", pace).put("from", from); prefs.edit().putString("who", w.put(p.key, o).toString()).apply() }
    fun people(h: Habitat): List<Person> = who().let { w -> w.keys().asSequence().map { k -> person(k, w.getJSONObject(k), h) }.toList().sortedBy { it.name.lowercase() } }
    /** For when somebody new turns up: [creature] is one of the ids, or "none". */
    fun setWho(key: String, name: String, h: Habitat, creature: String) { val w = who(); val p = w.optJSONObject(key) ?: JSONObject(); p.put("name", name); if (creature == "none") p.put("hidden", true) else { p.put("hidden", false); p.put(h.name, creature) }; prefs.edit().putString("who", w.put(key, p).toString()).apply() }
    fun forgetEveryone() = prefs.edit().remove("who").apply()

    /** The same person is always the same creature. Somebody new gets whichever is used least. */
    fun creature(key: String, name: String, h: Habitat): Kind? {
        val w = who()
        // Somebody that another device knew already, writing to this one for the first time.
        if (!w.has(key)) w.optJSONObject(Kit.waiting(name))?.let { w.remove(Kit.waiting(name)); w.put(key, it); prefs.edit().putString("who", w.toString()).apply() }
        val p = w.optJSONObject(key); if (p?.optBoolean("hidden") == true) return null
        val kinds = Kind.entries.filter { it.habitat == h }; kinds.firstOrNull { it.id == p?.optString(h.name) }?.let { return it }
        val used = w.keys().asSequence().map { w.getJSONObject(it).optString(h.name) }.groupingBy { it }.eachCount()
        return kinds.minBy { used[it.id] ?: 0 }.also { setWho(key, name, h, it.id) }
    }

    // Looks: a whole set-up, kept under a name

    /** [from] is the hour that it puts itself on, or -1 if it never does. */
    class Saved(val name: String, val from: Int, val all: JSONObject)
    private fun shelf() = JSONArray(prefs.getString("looks", null) ?: "[]")
    fun looks(): List<Saved> = shelf().let { a -> List(a.length()) { a.getJSONObject(it).let { o -> Saved(o.getString("name"), o.optInt("from", -1), o.getJSONObject("all")) } } }
    private fun keep(l: List<Saved>) = prefs.edit().putString("looks", JSONArray(l.map { JSONObject().put("name", it.name).put("from", it.from).put("all", it.all) }).toString()).apply()
    var wearing by text("wearing", "")
    fun save(name: String) { val o = JSONObject(); for ((k, v) in prefs.all) if (k.substringBefore('@').substringBefore(':') in WORN) o.put(k, v); keep(looks().filter { it.name != name } + Saved(name, looks().firstOrNull { it.name == name }?.from ?: -1, o)); wearing = name }
    fun wear(l: Saved) {
        val e = prefs.edit(); for (k in prefs.all.keys) if (k.substringBefore('@').substringBefore(':') in WORN) e.remove(k)
        for (k in l.all.keys()) when (val v = l.all.get(k)) { is Boolean -> e.putBoolean(k, v); is Int -> e.putInt(k, v); is String -> e.putString(k, v) }
        e.putString("wearing", l.name).apply()
    }
    fun drop(name: String) = keep(looks().filter { it.name != name })
    fun time(name: String, from: Int) = keep(looks().map { if (it.name == name) Saved(it.name, from, it.all) else it })
    /** Puts on the look that starts at this hour, if one does. */
    fun onTheHour(hour: Int) { looks().firstOrNull { it.from == hour && it.name != wearing }?.let(::wear) }

    // The whole set-up, for other devices and for backups

    /** When anything that belongs to the set-up was last changed here, in milliseconds. */
    val changed get() = prefs.getLong("changed", 0)
    private val noting = SharedPreferences.OnSharedPreferenceChangeListener { p, k -> if (k != null && (Kit.known(k) || k == "looks")) p.edit().putLong("changed", System.currentTimeMillis()).apply() }.also { prefs.registerOnSharedPreferenceChangeListener(it) }
    /** Where backups go besides the ones Vigil keeps for itself, or nothing. */
    var folder by text("folder", "")
    fun kit(people: Boolean = true) = Kit.write(prefs.all, "phone", System.currentTimeMillis(), people)
    fun take(p: Kit.Pack, whole: Boolean) {
        // Noted once at the end instead of for every setting. (Android only holds on to listeners loosely, and this also keeps ours from being thrown away as unused.)
        prefs.unregisterOnSharedPreferenceChangeListener(noting)
        val new = Kit.merge(prefs.all, p, whole); val e = prefs.edit(); for (k in prefs.all.keys) if (k !in new) e.remove(k)
        for ((k, v) in new) when (v) { is Boolean -> e.putBoolean(k, v); is Int -> e.putInt(k, v); is Long -> e.putLong(k, v); is Float -> e.putFloat(k, v); is String -> e.putString(k, v) }
        e.putLong("changed", System.currentTimeMillis()).apply(); prefs.registerOnSharedPreferenceChangeListener(noting)
    }

    fun listen(l: SharedPreferences.OnSharedPreferenceChangeListener) = prefs.registerOnSharedPreferenceChangeListener(l)
    fun ignore(l: SharedPreferences.OnSharedPreferenceChangeListener) = prefs.unregisterOnSharedPreferenceChangeListener(l)

    private fun text(k: String, d: String) = object : kotlin.properties.ReadWriteProperty<Store, String> {
        override fun getValue(thisRef: Store, property: kotlin.reflect.KProperty<*>) = prefs.getString(k, d) ?: d
        override fun setValue(thisRef: Store, property: kotlin.reflect.KProperty<*>, value: String) = prefs.edit().putString(k, value).apply()
    }
    private fun scoped(k: String, d: String) = object : kotlin.properties.ReadWriteProperty<Store, String> {
        override fun getValue(thisRef: Store, property: kotlin.reflect.KProperty<*>) = prefs.getString("$k@$scene", null) ?: prefs.getString(k, d) ?: d
        override fun setValue(thisRef: Store, property: kotlin.reflect.KProperty<*>, value: String) = prefs.edit().putString("$k@$scene", value).apply()
    }
    private fun scopedNumber(k: String, d: Int) = object : kotlin.properties.ReadWriteProperty<Store, Int> {
        override fun getValue(thisRef: Store, property: kotlin.reflect.KProperty<*>) = prefs.getInt("$k@$scene", prefs.getInt(k, d))
        override fun setValue(thisRef: Store, property: kotlin.reflect.KProperty<*>, value: Int) = prefs.edit().putInt("$k@$scene", value).apply()
    }
    private fun number(k: String, d: Int) = object : kotlin.properties.ReadWriteProperty<Store, Int> {
        override fun getValue(thisRef: Store, property: kotlin.reflect.KProperty<*>) = prefs.getInt(k, d)
        override fun setValue(thisRef: Store, property: kotlin.reflect.KProperty<*>, value: Int) = prefs.edit().putInt(k, value).apply()
    }
    private fun flag(k: String, d: Boolean) = object : kotlin.properties.ReadWriteProperty<Store, Boolean> {
        override fun getValue(thisRef: Store, property: kotlin.reflect.KProperty<*>) = prefs.getBoolean(k, d)
        override fun setValue(thisRef: Store, property: kotlin.reflect.KProperty<*>, value: Boolean) = prefs.edit().putBoolean(k, value).apply()
    }

    companion object {
        private var one: Store? = null
        fun of(c: Context) = one ?: Store(c.applicationContext.getSharedPreferences("vigil", Context.MODE_PRIVATE)).also { one = it }
        private fun c(s: String) = Color.parseColor(s)
        /** Everything that a look remembers. What's private, or about this phone, is left alone. */
        private val WORN = setOf("scene", "style", "power", "powerWhen", "atX", "atY", "turn", "alarm", "seconds", "nameInk", "textInk", "textSize", "busy", "realMoon", "bend", "swirl", "meteors", "surge", "wake", "daylight", "pulse", "colours", "moon", "eyeLight", "darkest", "brightest", "breath", "weight", "clockSize", "date", "dateStyle", "dateAt", "dateFace", "dateSize", "dateX", "dateY", "dateInk", "drift", "moving", "speed", "tint")
        private val NAMES = listOf("First", "Second", "Third")
        /** The scene's own colours come first, then everything else. */
        fun palette(w: World) = w.colours.mapIndexed { i, c -> "${NAMES[i]} of the scene's own" to c } + CLOCK.filter { it.second !in w.colours }
        val CLOCK = listOf("Cyan" to c("#2fdfe4"), "Blue" to c("#3f86ff"), "Violet" to c("#9a63ff"), "Pink" to c("#ff5fb0"), "Red" to c("#ff4a36"), "Amber" to c("#ffab3d"), "Green" to c("#35dd84"), "White" to c("#dfe8f0"))
        val NIGHT = listOf("Red" to c("#ff3a26"), "Amber" to c("#ff9a2e"), "Violet" to c("#9a63ff"), "Blue" to c("#3f86ff"), "Green" to c("#35dd84"), "White" to c("#dfe8f0"))
    }
}
