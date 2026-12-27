package app.vigil

import android.content.Context
import android.content.SharedPreferences
import android.graphics.Color
import org.json.JSONObject

/** The settings that drawing needs, read once and kept, because looking them up again for every frame would be wasteful. */
class Look(s: Store) {
    val pulse = s.pulse; val colours = s.colours.toIntArray(); val darkest = s.darkest / 100f; val brightest = maxOf(s.darkest, s.brightest) / 100f; val steady = s.brightest / 100f; val breath = s.breath.toFloat()
    val weight = s.weight; val clockSize = s.clockSize / 100f; val date = s.date
    val moving = s.moving; val speed = s.speed / 100f; val matching = s.tint == "clock"; val frames = s.frames
    val namesOnly = s.namesOnly; val night = s.night; val nightColour = s.nightColour; val nightLevel = s.nightLevel / 100f; val nightShow = s.nightShow
}

/** Everything that can be changed. It's all kept on this phone, and nowhere else. */
class Store private constructor(private val prefs: SharedPreferences) {
    var pulse by text("pulse", "arrive")             // always, arrive, off
    var colours: List<Int>
        get() = prefs.getString("colours", null)?.split(",")?.mapNotNull { it.toIntOrNull() }?.ifEmpty { null } ?: CLOCK.take(3).map { it.second }
        set(v) = prefs.edit().putString("colours", v.joinToString(",")).apply()
    var darkest by number("darkest", 42)
    var brightest by number("brightest", 100)
    var breath by number("breath", 8)
    var weight by number("weight", 200)
    var clockSize by number("clockSize", 100)
    var date by flag("date", false)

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

    /** Who is which creature. "none" means that they're never shown. */
    private fun who() = JSONObject(prefs.getString("who", null) ?: "{}")
    fun people(): List<Triple<String, String, String>> = who().let { w -> w.keys().asSequence().map { k -> w.getJSONObject(k).let { Triple(k, it.getString("name"), it.getString("is")) } }.toList().sortedBy { it.second.lowercase() } }
    fun setWho(key: String, name: String, creature: String) { prefs.edit().putString("who", who().put(key, JSONObject().put("name", name).put("is", creature)).toString()).apply() }
    fun forgetEveryone() = prefs.edit().remove("who").apply()

    /** The same person is always the same creature. Somebody new gets whichever is used least. */
    fun creature(key: String, name: String): Kind? {
        val w = who()
        w.optJSONObject(key)?.getString("is")?.let { id -> return if (id == "none") null else Kind.entries.firstOrNull { it.id == id } }
        val used = w.keys().asSequence().map { w.getJSONObject(it).getString("is") }.groupingBy { it }.eachCount()
        return Kind.entries.minBy { used[it.id] ?: 0 }.also { setWho(key, name, it.id) }
    }

    fun listen(l: SharedPreferences.OnSharedPreferenceChangeListener) = prefs.registerOnSharedPreferenceChangeListener(l)
    fun ignore(l: SharedPreferences.OnSharedPreferenceChangeListener) = prefs.unregisterOnSharedPreferenceChangeListener(l)

    private fun text(k: String, d: String) = object : kotlin.properties.ReadWriteProperty<Store, String> {
        override fun getValue(thisRef: Store, property: kotlin.reflect.KProperty<*>) = prefs.getString(k, d) ?: d
        override fun setValue(thisRef: Store, property: kotlin.reflect.KProperty<*>, value: String) = prefs.edit().putString(k, value).apply()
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
        val CLOCK = listOf("Cyan" to c("#2fdfe4"), "Blue" to c("#3f86ff"), "Violet" to c("#9a63ff"), "Pink" to c("#ff5fb0"), "Red" to c("#ff4a36"), "Amber" to c("#ffab3d"), "Green" to c("#35dd84"), "White" to c("#dfe8f0"))
        val NIGHT = listOf("Red" to c("#ff3a26"), "Amber" to c("#ff9a2e"), "Violet" to c("#9a63ff"), "Blue" to c("#3f86ff"), "Green" to c("#35dd84"), "White" to c("#dfe8f0"))
    }
}
