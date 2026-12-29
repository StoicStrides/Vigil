package app.vigil

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs

/** How everything that's always lit moves about, what the date says, and which notices are only about charging. */
class QuietTest {
    private fun places(drift: String, low: Float = 400f, half: Float = 190f) = (0L until 607L * 331).step(7).map { Roam.time(drift, it, 440f, 150f, half, 70f, 100f, 880f, low, false) }

    @Test fun theTimeNeverJumpsOrLeavesTheScreen() {
        for (drift in listOf("just", "little", "far", "all")) for (half in listOf(90f, 190f, 330f, 460f)) for (low in listOf(400f, 296f)) {
            var was = Roam.time(drift, 0, 440f, 150f, half, 70f, 100f, 880f, low, false)
            for (m in 1L..3000L) {
                val at = Roam.time(drift, m, 440f, 150f, half, 70f, 100f, 880f, low, false)
                assertTrue("$drift jumped at $m", abs(at.first - was.first) < 3f && abs(at.second - was.second) < 3f); was = at
                if (drift == "far" || drift == "all") { if (half < 400) assertTrue("$drift went off the side", at.first - half > 0 && at.first + half < 880); assertTrue("$drift went off the top or bottom", at.second - 70 > 0 && at.second + 100 <= low) }
            }
        }
    }
    @Test fun allOverReachesEverywhere() {
        val p = places("all"); assertTrue(p.minOf { it.first } < 215 && p.maxOf { it.first } > 665 && p.minOf { it.second } < 90 && p.maxOf { it.second } > 285)
        // No part of the way across gets much more than its share.
        val share = IntArray(5); for ((x, _) in p) share[((x - 202) / 476 * 4.999f).toInt().coerceIn(0, 4)]++; assertTrue(share.max() < share.min() * 1.3f)
    }
    @Test fun evenTheLeastIsEnoughToClearALine() {
        val p = places("just"); assertTrue(p.maxOf { it.first } - p.minOf { it.first } > 24 && p.maxOf { it.second } - p.minOf { it.second } > 16)
    }
    @Test fun thereIsAlwaysRoomToWander() {
        // Dragged into a corner, or with a lot underneath it, it still goes both ways.
        for (drift in listOf("just", "little", "far")) for (at in listOf(-300f to -150f, 0f to 0f, 300f to 170f)) for (low in listOf(400f, 296f)) {
            val p = (0L until 7000L).map { Roam.time(drift, it, 440 + at.first, 150 + at.second, 190f, 55f, 110f, 880f, low, false) }
            assertTrue("$drift $at $low", p.maxOf { it.first } - p.minOf { it.first } > 24 && p.maxOf { it.second } - p.minOf { it.second } > 16)
        }
    }
    @Test fun everyDayHasItsWords() {
        assertEquals("twenty-ninth", Dates.nth(29)); assertEquals("thirty-first", Dates.nth(31)); assertEquals("twentieth", Dates.nth(20)); assertEquals("twelfth", Dates.nth(12)); assertEquals(31, (1..31).map(Dates::nth).toSet().size)
        assertEquals("XXIX", Dates.roman(29)); assertEquals("XIV", Dates.roman(14)); assertEquals("XII", Dates.roman(12)); assertEquals(31, (1..31).map(Dates::roman).toSet().size)
    }
    @Test fun onlyTheMakersOwnChargingNoticesCount() {
        assertTrue(Charging.about("com.oplus.battery", "", "Charging wirelessly", "Move the phone if it's slow")); assertTrue(Charging.about("com.android.systemui", "BAT", "Battery full", "")); assertTrue(Charging.about("com.oplus.battery", "", "Reminder", "The phone is charging slowly")); assertTrue(Charging.about("com.coloros.phonemanager", "charge_notice", "Slow", "")); assertTrue(Charging.about("android", "", "Wireless AIRVOOC", ""))
        assertFalse(Charging.about("com.whatsapp", "", "Battery", "my battery is about to go")); assertFalse(Charging.about("com.google.android.gm", "", "Your battery has been sent", "")); assertFalse(Charging.about("com.oplus.ota", "", "Software update", "Keep the battery above 30%")); assertFalse(Charging.about("com.android.mms", "", "Mum", "are you charging your phone?")); assertFalse(Charging.about("com.monzo", "", "You were charged", ""))
        assertFalse(Charging.about("com.android.vending", "", "Discharge papers", ""))
    }
    @Test fun theNewSettingsAreChecked() {
        assertEquals("roman", Kit.clean("dateStyle@ocean", "roman")); assertNull(Kit.clean("dateStyle", "wingdings")); assertEquals(300, Kit.clean("dateSize@hole", 9000)); assertEquals("all", Kit.clean("drift", "all")); assertNull(Kit.clean("drift@ocean", "all")); assertEquals("clear", Kit.clean("chargeNotice", "clear")); assertEquals(-400, Kit.clean("dateY@koi", -5000))
        // What's about this phone stays on it.
        val p = Kit.read(Kit.write(mapOf("idle" to "always", "chargeNotice" to "clear", "drift" to "far", "dateStyle@ocean" to "week"), "laptop", 5)); val new = Kit.merge(mapOf("idle" to "rest"), p, false); assertEquals("rest", new["idle"]); assertEquals("far", new["drift"]); assertEquals("week", new["dateStyle@ocean"]); assertNull(new["chargeNotice"])
    }
    @Test fun aFlashFadesAllTheWay() { assertEquals(0f, Wild.glow(Wild.DARK), .0005f); assertTrue(Wild.glow(5f) > 0); for (i in 0..900) assertTrue(Wild.glow(i / 100f) in 0f..1f) }
    @Test fun nothingEverHops() {
        // From one moment to the next, however they fall across a minute.
        for (drift in listOf("just", "little", "far", "all")) {
            fun at(m: Double) = Roam.time(drift, m, 440f, 150f, 190f, 55f, 110f, 880f, 400f, false)
            val step = Roam.dot(drift) / 60_000.0; var m = 29_700_000.0; var was = at(m)
            repeat(20_000) { m += step; val now = at(m); assertTrue("$drift", abs(now.first - was.first) < .4f && abs(now.second - was.second) < .4f); was = now }
        }
    }
    @Test fun onTheHourItsOnlyTheHour() { assertEquals("·", Said.roman(0)); assertEquals("IX", Said.roman(9)) }
    @Test fun howFullIsFullStaysOnThePhone() { assertEquals(80, Kit.clean("full", 80)); assertEquals(50, Kit.clean("full", 3)); val p = Kit.read(Kit.write(mapOf("full" to 80), "laptop", 5)); assertNull(Kit.merge(emptyMap<String, Any>(), p, false)["full"]); assertEquals(80, Kit.merge(emptyMap<String, Any>(), p, true)["full"]) }
}
