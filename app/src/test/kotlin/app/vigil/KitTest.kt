package app.vigil

import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

class KitTest {
    /** The same whatever order it's in. */
    private fun same(v: Any?): String = when (v) { is JSONObject -> v.keys().asSequence().sorted().joinToString(",", "{", "}") { "$it:" + same(v.get(it)) }; is JSONArray -> (0 until v.length()).joinToString(",", "[", "]") { same(v.get(it)) }; else -> v.toString() }
    private val who = """{"wa:1":{"name":"Priya","SEA":"whale","ink":-5635841,"near":1,"buzz":true},"wa:2":{"name":"Flat 4","SEA":"jelly","hidden":true}}"""
    private val here = mapOf<String, Any>("scene" to "koi", "style@koi" to "serif", "atX@koi" to 40, "colours:koi" to "-26020,-3773441", "textInk" to -5635841, "moving" to true, "frames" to 60, "screen" to 150, "namesOnly" to true, "autoOpen" to true, "session" to "5 min", "folder" to "content://x", "changed" to 5L, "who" to who,
        "looks" to """[{"name":"Dusk","from":20,"all":{"scene":"koi","style@koi":"words","namesOnly":false}},{"name":"Mine","from":-1,"all":{"scene":"hole"}}]""")

    @Test fun itGoesThereAndBackUnchanged() {
        val p = Kit.read(Kit.write(here, "phone", 123)); assertEquals("phone", p.device); assertEquals(123, p.saved)
        val back = Kit.merge(emptyMap<String, Any>(), p, true); for (k in listOf("scene", "style@koi", "atX@koi", "colours:koi", "textInk", "moving", "frames", "screen", "namesOnly", "autoOpen")) assertEquals(k, here[k], back[k])
        assertEquals(same(JSONObject(who)), same(JSONObject(back["who"] as String))); assertEquals(2, JSONArray(back["looks"] as String).length())
        // Written again, it's the same file.
        assertEquals(same(JSONObject(Kit.write(back, "phone", 123))), same(JSONObject(Kit.write(here, "phone", 123))))
    }

    @Test fun whatsAboutOneDeviceStaysOnIt() {
        val p = Kit.read(Kit.write(mapOf("scene" to "hole", "frames" to 120, "screen" to 50, "namesOnly" to false, "nightShow" to "same", "buzz" to true, "autoOpen" to true), "laptop", 9))
        val new = Kit.merge(here, p, false); assertEquals("hole", new["scene"]); assertEquals(60, new["frames"]); assertEquals(150, new["screen"]); assertEquals("names stay hidden", true, new["namesOnly"]); assertNull(new["buzz"]); assertEquals("5 min", new["session"]); assertEquals("content://x", new["folder"])
        assertNull("what the other one doesn't have goes", new["style@koi"])
    }

    @Test fun messagesAndTheRestAreNeverInIt() {
        val t = Kit.write(here + mapOf("text" to "Dinner at 7?", "lines" to "secret"), "phone", 1); for (s in listOf("Dinner", "secret", "5 min", "content://")) assertFalse(s, s in t)
        val none = Kit.write(here, "phone", 1, people = false); assertFalse("Priya" in none); assertFalse("Flat 4" in none); assertTrue(Kit.read(none).people.isEmpty())
    }

    @Test fun peopleAreMatchedByName() {
        val laptop = mapOf("who" to """{"toast:9":{"name":"priya","SEA":"manta","pace":-1},"toast:3":{"name":"Sam","SEA":"squid","MOTH":"luna"}}""")
        val w = JSONObject(Kit.merge(here, Kit.read(Kit.write(laptop, "laptop", 1)), false)["who"] as String)
        val priya = w.getJSONObject("wa:1"); assertEquals("Priya", priya.getString("name")); assertEquals("manta", priya.getString("SEA")); assertEquals(-1, priya.getInt("pace")); assertFalse("her colour was reset there", priya.has("ink")); assertTrue("buzzing is this phone's own business", priya.getBoolean("buzz"))
        assertEquals("whoever isn't here yet waits under their name", "squid", w.getJSONObject(Kit.waiting("Sam")).getString("SEA")); assertTrue(w.has("wa:2")); assertFalse(w.has("toast:9"))
    }

    @Test fun looksJoinAndTheNewOneWins() {
        val p = Kit.read(Kit.write(mapOf("looks" to """[{"name":"Dusk","from":21,"all":{"scene":"gale"}}]"""), "laptop", 1)); val l = JSONArray(Kit.merge(here, p, false)["looks"] as String)
        assertEquals(listOf("Dusk", "Mine"), (0 until l.length()).map { l.getJSONObject(it).getString("name") }); assertEquals(21, l.getJSONObject(0).getInt("from")); assertFalse("a look never turns privacy off", Kit.read(Kit.write(here, "phone", 1)).looks.any { it.getJSONObject("all").has("namesOnly") })
    }

    @Test fun nonsenseIsTurnedAway() {
        fun bad(t: String) = try { Kit.read(t); fail("took $t") } catch (e: Kit.Bad) { assertTrue(e.message!!.length in 10..120) }
        bad(""); bad("hello"); bad("[]"); bad("{}"); bad("""{"vigil":0}"""); bad("""{"vigil":2,"settings":{}}"""); bad(Kit.write(here, "phone", 1).dropLast(40)); bad("PK\u0003\u0004")
        val p = Kit.read("""{"vigil":1,"settings":{"scene":"mars","style@koi":7,"style@mars":"serif","speed":99999,"weight":333,"moving":"yes","textInk":1e99,"frames":61,"atX@koi":-1000,"colours:koi":"red,,5","colours:mars":"1","who":"x","session":"x","folder":"file:///etc","breath@koi":5},"own":{"scene":"hole","frames":61},"looks":[7,{"name":""},{"name":"A","from":99,"all":7}],"people":[{"SEA":"whale"},{"name":"B","SEA":"wolf","near":50,"ink":"x"},"x"]}""")
        assertEquals(mapOf("speed" to 250, "weight" to 300, "atX@koi" to -300, "colours:koi" to "${5 or (0xFF shl 24)}", "textInk" to -1), p.settings); assertTrue(p.own.isEmpty())
        assertEquals(-1, p.looks.single().getInt("from")); val b = p.people.single(); assertEquals("B", b.getString("name")); assertFalse(b.has("SEA")); assertEquals(1, b.getInt("near"))
        // Whatever was here is still sound afterwards, even if it wasn't before.
        assertNotNull(Kit.merge(mapOf("who" to "{broken", "looks" to "["), p, false)["who"])
    }

    @Test fun everySettingThatALookCanHaveIsKnown() { for (w in World.entries) { assertNotNull(Kit.clean("scene", w.id)); for (s in Style.entries) assertEquals(s.id, Kit.clean("style@${w.id}", s.id)); for (q in Power.entries) assertEquals(q.id, Kit.clean("power@${w.id}", q.id)) } }
}
