package app.vigil

import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject

/**
 * A whole set-up as one small file, for your other devices and for backups. It's plain text, and has everything that
 * you've chosen and who is which creature, but nothing that anybody has ever written.
 *
 * Whatever's read is checked against what each setting can be, because a file can come from anywhere.
 */
object Kit {
    const val END = ".vigil"
    /** Far more than any set-up needs. */
    const val MOST = 1 shl 20
    private const val VERSION = 1

    class Bad(why: String) : Exception(why)
    /** [own] is what's about the device itself, like how smooth it is. [device] is "phone" or "laptop", and [saved] is in milliseconds. */
    class Pack(val device: String, val saved: Long, val settings: Map<String, Any>, val own: Map<String, Any>, val looks: List<JSONObject>, val people: List<JSONObject>)

    private val FLAGS = setOf("alarm", "seconds", "realMoon", "bend", "swirl", "meteors", "surge", "wake", "daylight", "date", "moving", "night", "haptics", "buzz", "namesOnly", "silentToo", "autoOpen")
    private val NUMBERS = mapOf("textSize" to 80..140, "busy" to 1..8, "moon" to 15..100, "darkest" to 10..80, "brightest" to 10..100, "breath" to 4..30, "weight" to 200..500, "clockSize" to 50..170, "atX" to -300..300, "atY" to -150..170, "speed" to 40..250, "full" to 50..100, "dateSize" to 60..300, "dateX" to -900..900, "dateY" to -400..400, "nightLux" to 1..60, "nightLevel" to 5..100, "screen" to 30..200)
    private val CHOICES = mapOf("pulse" to setOf("always", "arrive", "off"), "powerWhen" to setOf("always", "charging", "low", "touch"), "turn" to setOf("roll", "fade", "sink", "dust"), "eyeLight" to setOf("own", "plain"), "tint" to setOf("own", "clock"), "nightShow" to setOf("same", "names", "nothing"), "drift" to setOf("just", "little", "far", "all"), "idle" to setOf("rest", "charging", "always"), "chargeNotice" to setOf("show", "hide", "clear"),
        "dateStyle" to Dated.entries.map { it.id }.toSet(), "dateAt" to setOf("under", "above", "tl", "tr", "bl", "br"), "dateFace" to setOf("own", "thin", "regular", "bold", "old"),
        "scene" to World.entries.map { it.id }.toSet(), "style" to Style.entries.map { it.id }.toSet(), "power" to Power.entries.map { it.id }.toSet())
    private val INKS = setOf("nameInk", "textInk", "nightColour", "dateInk")
    /** Each scene has its own of these. */
    private val EACH = setOf("style", "power", "atX", "atY", "weight", "clockSize", "dateStyle", "dateAt", "dateFace", "dateSize", "dateX", "dateY", "dateInk")
    /** What's private, or about one device, so it stays behind when the rest goes to another. */
    private val OWN = setOf("frames", "screen", "nightLux", "haptics", "buzz", "silentToo", "autoOpen", "namesOnly", "nightShow", "idle", "chargeNotice", "full")
    private val SCENES = World.entries.map { it.id }.toSet()

    private fun solid(c: Int) = c or (0xFF shl 24)

    /** What [v] is allowed to be for this setting, or null if there's no such setting or it makes no sense. */
    fun clean(k: String, v: Any?): Any? {
        if (k.startsWith("colours:")) return if (k.substringAfter(':') !in SCENES || v !is String) null else v.split(",").mapNotNull { it.trim().toIntOrNull()?.let(::solid) }.distinct().take(8).ifEmpty { null }?.joinToString(",")
        val base = k.substringBefore('@'); if ('@' in k && (base !in EACH || k.substringAfter('@') !in SCENES)) return null
        val n = (v as? Number)?.toDouble()?.takeIf { it.isFinite() }?.toLong()?.coerceIn(Int.MIN_VALUE.toLong(), 0xFFFFFFFFL)
        return when {
            base in FLAGS -> v as? Boolean
            base == "frames" -> n?.toInt()?.takeIf { it == 30 || it == 60 || it == 120 }
            base in NUMBERS -> n?.toInt()?.coerceIn(NUMBERS.getValue(base))?.let { if (base == "weight") (it + 50) / 100 * 100 else it }
            base in INKS -> n?.toInt()?.let { if (it in 0..2 && base != "nightColour") it else solid(it) }
            base in CHOICES -> (v as? String)?.takeIf { it in CHOICES.getValue(base) }
            else -> null
        }
    }
    fun known(k: String) = k.startsWith("colours:") || k.substringBefore('@').let { it in FLAGS || it in NUMBERS || it in INKS || it in CHOICES || it == "frames" }
    private fun all(o: JSONObject?): Map<String, Any> = buildMap { if (o != null) for (k in o.keys()) clean(k, o.opt(k))?.let { put(k, it) } }

    private fun look(o: JSONObject): JSONObject? {
        val name = o.optString("name").trim().take(40).ifEmpty { return null }
        return JSONObject().put("name", name).put("from", o.optInt("from", -1).let { if (it in 0..23) it else -1 }).put("all", JSONObject(all(o.optJSONObject("all")).filterKeys { it.substringBefore('@') !in OWN }))
    }
    private fun person(o: JSONObject): JSONObject? {
        val name = o.optString("name").trim().take(120).ifEmpty { return null }; val p = JSONObject().put("name", name)
        o.optString("key").take(400).ifEmpty { null }?.let { p.put("key", it) }
        for (h in Habitat.entries) { val id = o.optString(h.name); if (Kind.entries.any { it.habitat == h && it.id == id }) p.put(h.name, id) }
        if (o.optBoolean("hidden")) p.put("hidden", true); if (o.optBoolean("buzz")) p.put("buzz", true)
        for (k in listOf("near", "pace", "from")) o.optInt(k).coerceIn(-1, 1).let { if (it != 0) p.put(k, it) }
        o.optInt("ink").let { if (it != 0) p.put("ink", solid(it)) }; return p
    }
    private fun each(a: JSONArray?, most: Int, one: (JSONObject) -> JSONObject?) = if (a == null) emptyList() else (0 until minOf(a.length(), most)).mapNotNull { a.optJSONObject(it)?.let(one) }

    /** Everything in [all], which is how it's kept on this device, as a file. */
    fun write(all: Map<String, *>, device: String, now: Long, people: Boolean = true): String {
        val clean = all.keys.sorted().mapNotNull { k -> clean(k, all[k])?.let { k to it } }.toMap(); val (own, shared) = clean.entries.partition { it.key.substringBefore('@') in OWN }
        val o = JSONObject().put("vigil", VERSION).put("device", device).put("saved", now).put("settings", JSONObject(shared.associate { it.key to it.value })).put("own", JSONObject(own.associate { it.key to it.value }))
        o.put("looks", JSONArray(each(runCatching { JSONArray(all["looks"] as? String ?: "[]") }.getOrNull(), 200, ::look)))
        if (people) { val w = runCatching { JSONObject(all["who"] as? String ?: "{}") }.getOrDefault(JSONObject()); o.put("people", JSONArray(w.keys().asSequence().sorted().mapNotNull { k -> w.optJSONObject(k)?.let { person(JSONObject(it.toString()).put("key", k)) } }.toList())) }
        return o.toString(1)
    }

    fun read(text: String): Pack {
        val o = try { JSONObject(text) } catch (e: JSONException) { throw Bad("That isn't a Vigil set-up, or it didn't all arrive.") }
        val v = o.optInt("vigil", 0); if (v < 1) throw Bad("That isn't a Vigil set-up."); if (v > VERSION) throw Bad("That's from a newer Vigil. Update this one first, then open it again.")
        return Pack(if (o.optString("device") == "laptop") "laptop" else "phone", o.optLong("saved", 0), all(o.optJSONObject("settings")).filterKeys { it.substringBefore('@') !in OWN }, all(o.optJSONObject("own")).filterKeys { it.substringBefore('@') in OWN }, each(o.optJSONArray("looks"), 200, ::look), each(o.optJSONArray("people"), 5000, ::person))
    }

    /**
     * What this device's settings become. From another device, its looks and people join the ones here, and win where
     * both have the same name, and what's about this device stays. A backup ([whole]) puts back exactly what it had.
     */
    fun merge(old: Map<String, *>, p: Pack, whole: Boolean): Map<String, Any> {
        val new = mutableMapOf<String, Any>(); for ((k, v) in old) if (v != null && (!known(k) || !whole && k.substringBefore('@') in OWN)) new[k] = v
        new += p.settings; if (whole) new += p.own
        val mine = if (whole) emptyList() else each(runCatching { JSONArray(old["looks"] as? String ?: "[]") }.getOrNull(), 200, ::look); val names = p.looks.map { it.getString("name") }.toSet()
        new["looks"] = JSONArray(p.looks + mine.filter { it.getString("name") !in names }).toString()
        val w = if (whole) JSONObject() else runCatching { JSONObject(old["who"] as? String ?: "{}") }.getOrDefault(JSONObject())
        for (q in p.people) {
            // Another device may know the same person by something else, so go by the name.
            val name = q.getString("name"); val key = q.optString("key"); val same = w.keys().asSequence().filter { it == key || w.optJSONObject(it)?.optString("name").equals(name, true) }.toList()
            for (k in same.ifEmpty { listOf(if (whole && key.isNotEmpty()) key else waiting(name)) }) {
                val it = w.optJSONObject(k) ?: JSONObject().put("name", name); for (f in listOf("hidden", "ink", "near", "pace", "from") + if (whole) listOf("buzz") else emptyList()) it.remove(f)
                for (f in q.keys()) if (f != "key" && f != "name" && (whole || f != "buzz")) it.put(f, q.get(f)); w.put(k, it)
            }
        }
        new["who"] = w.toString(); return new
    }

    /** Where somebody waits who's only known by name, until they write to this device for the first time. */
    fun waiting(name: String) = "name:" + name.trim().lowercase()
}
