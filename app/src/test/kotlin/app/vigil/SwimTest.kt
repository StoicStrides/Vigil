package app.vigil

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs
import kotlin.random.Random

class SwimTest {
    private val wide = 880f
    private fun world(k: Kind) = World.entries.first { it.habitat == k.habitat }

    @Test fun everyoneLeavesOneSideAndComesBackOnTheOther() {
        for (kind in Kind.entries.filter { !it.still && it.habitat < Habitat.MOTH }) {
            val one = Swimmer(kind, world(kind), wide, Random(4)); one.arrive(emptyList())
            var before = one.x to one.y; val first = one.dir; var time = 0f; val crossings = mutableListOf<Float>(); var last = 0f; var fastest = 0f
            while (crossings.size < 3) {
                one.step(.05f, 1f, listOf(one)); time += .05f
                assertTrue("$kind never came back", time < 2500)
                if (one.laps > crossings.size) {
                    crossings += time - last; last = time
                    if (kind == Kind.JELLY) { assertTrue(before.second < 0); assertTrue(one.y > TALL) }
                    else { assertEquals(first, one.dir); assertTrue(if (first > 0) before.first > wide && one.x < 0 else before.first < 0 && one.x > wide) }
                } else if (crossings.isNotEmpty()) fastest = maxOf(fastest, abs(one.x - before.first) / .05f, abs(one.y - before.second) / .05f)
                before = one.x to one.y
            }
            println("%-9s crosses in %.0f s, at most %.0f units a second".format(kind, crossings[1], fastest))
            assertTrue("$kind isn't slow: ${crossings[1]}", crossings[1] in 45f..420f)
            assertTrue("$kind jumps: $fastest", fastest < 70)
        }
    }

    @Test fun aNewOneIsOnScreenWithinSeconds() {
        for (world in World.entries.filter { it.habitat < Habitat.MOTH }) for (kind in world.kinds) for (seed in 1..20) {
            val one = Swimmer(kind, world, wide, Random(seed)); one.arrive(emptyList()); repeat(140) { one.step(.05f, 1f, listOf(one)) }
            assertTrue("$kind hasn't come in: ${one.x} ${one.y}", one.x in 0f..wide && one.y in 0f..TALL)
        }
    }

    @Test fun theyKeepOutOfEachOthersWay() {
        for (world in listOf(World.OCEAN, World.DEEP)) {
            val all = mutableListOf<Swimmer>()
            for (kind in world.kinds) { val one = Swimmer(kind, world, wide, Random(kind.ordinal)); one.arrive(all); all += one }
            val swimming = all.filter { it.kind != Kind.JELLY }.map { it.y }.sorted()
            assertTrue("Too close: $swimming", swimming.zipWithNext().count { (a, b) -> b - a < 25 } <= 2)
        }
    }

    @Test fun animalsStopWhereYouCanSeeThem() {
        for (kind in World.FOREST.kinds) for (seed in 1..6) {
            val one = Swimmer(kind, World.FOREST, wide, Random(seed)); one.scatter(emptyList(), .5f); var still = 0; var unseen = 0; var blinks = 0; var was = 0f; var x = one.x; val seen = mutableSetOf<Int>(); val gaps = Trees.gaps(wide, kind.behind)
            repeat(20 * 240) { one.step(.05f, 1f, listOf(one)); if (abs(one.x - x) < .02f) { still++; val g = gaps.minOf { abs(it - one.x) }; if (g > 9 && one.x > 0 && one.x < wide) unseen++; seen += one.x.toInt() / 20 }; x = one.x; if (one.shut > .5f && was <= .5f) blinks++; was = one.shut }
            if (seed == 1) println("$kind is still ${still / 48}% of the time, in ${seen.size} places, and blinks $blinks times in 4 minutes")
            assertTrue("$kind never stops to look", still > 400); assertTrue("$kind stops behind trees: $unseen of $still", unseen < still / 20); assertTrue("$kind stays put", seen.size >= 3)
            assertTrue("$kind blinks $blinks times in 4 minutes", blinks in 10..140); assertTrue("$kind isn't near the ground: ${one.y}", one.y in 240f..340f)
        }
    }

    @Test fun someAreNeverSeenToMove() {
        for (kind in Kind.entries.filter { it.still }) {
            val one = Swimmer(kind, World.FOREST, wide, Random(2)); one.scatter(emptyList(), .5f); val seen = mutableSetOf<Int>(); var openWhileMoving = 0; var x = one.x
            repeat(20 * 400) { one.step(.05f, 1f, listOf(one)); if (abs(one.x - x) > 1) { if (one.shut < .95f) openWhileMoving++; seen += one.x.toInt() }; x = one.x }
            assertTrue("$kind is only in ${seen.size} places", seen.size >= 3); assertEquals(0, openWhileMoving)
        }
    }

    @Test fun twoAnimalsDontStandInTheSamePlace() {
        val all = mutableListOf<Swimmer>(); for (kind in World.FOREST.kinds) { val one = Swimmer(kind, World.FOREST, wide, Random(kind.ordinal)); one.scatter(all, all.size / 6f); all += one }
        for (a in all) for (b in all) if (a !== b && a.kind.behind == b.kind.behind) assertTrue("${a.kind} and ${b.kind} start together", abs(a.x - b.x) > 50)
    }

    @Test fun theScreenOnlyRunsFastWhenItNeedsTo() {
        val phone = listOf(60f, 90f, 120.00001f, 30f, 1f)
        assertEquals(120.00001f, ClockScreen.rate(phone, 120)); assertEquals(60f, ClockScreen.rate(phone, 60)); assertEquals(30f, ClockScreen.rate(phone, 30)); assertEquals(1f, ClockScreen.rate(phone, 0))
        assertEquals(119.88f, ClockScreen.rate(listOf(59.94f, 119.88f), 120)); assertEquals(60f, ClockScreen.rate(listOf(60f), 120)); assertEquals(120f, ClockScreen.rate(listOf(60f, 120f, 144f), 120))
    }

    @Test fun everySceneHasSixKindsAndEveryKindHasAScene() {
        for (w in World.entries) assertEquals(6, w.kinds.size)
        assertEquals(36, World.entries.flatMap { it.kinds }.toSet().size); assertEquals(Kind.entries.size, 36)
    }

    @Test fun theTimeWandersEvenlyAndTooSlowlyToSee() {
        val start = 29_700_000L; val days = 101L * 67; val across = IntArray(10); val down = IntArray(10)
        for (m in start until start + days) {
            assertTrue("no jumps", abs(Roam.x(m + 1) - Roam.x(m)) * 48 < 2 && abs(Roam.y(m + 1) - Roam.y(m)) * 22 < 1.5f)
            across[((Roam.x(m) + 1) * 4.999f).toInt()]++; down[((Roam.y(m) + 1) * 4.999f).toInt()]++
        }
        // No tenth of the way gets much more than a tenth of the time.
        for (n in across + down) assertTrue("evenly spread", n in (days * .07).toInt()..(days * .13).toInt())
        assertTrue("both ways round", (0L..1).map { Roam.flipped(start + it * 1440) }.toSet().size == 2)
    }

    @Test fun animalsGoWithTheTrees() {
        for (seed in 0..40) {
            val one = Swimmer(Kind.OWL, World.FOREST, wide, Random(seed)); one.trees = 24f; one.scatter(emptyList(), .5f); assertTrue(Trees.gap(one.x, wide, false, 24f) >= 0)
            one.trees = -20f; assertTrue("it stays in its gap", Trees.gap(one.x, wide, false, -20f) >= 0); val fish = Swimmer(Kind.WHALE, World.OCEAN, wide, Random(seed)); val x = fish.x; fish.trees = 9f; assertTrue(fish.x == x)
        }
        assertTrue("the trees reach both sides", Wood.room(893f) in 20f..30f && Wood.room(1000f) == 0f)
    }

    private fun all(w: World, n: Int, seed: Int) = mutableListOf<Swimmer>().also { l -> for (k in w.kinds.take(n)) l += Swimmer(k, w, wide, Random(seed * 31 + k.ordinal)).also { s -> s.homeX = wide / 2; s.homeY = 196f; s.homeW = 395f; s.arrive(l) } }

    @Test fun mothsSettleOnTheTimeAndKeepMovingOn() {
        for (seed in 0..12) {
            val moths = all(World.MOTHS, 6, seed); val rested = IntArray(6); val flew = IntArray(6); var clash = 0; var longest = 0; val since = IntArray(6)
            for (f in 0 until 30 * 300) { for (m in moths) m.step(1 / 30f, 1f, moths); for ((i, m) in moths.withIndex()) {
                assertTrue("no broken numbers", m.x.isFinite() && m.y.isFinite() && m.open in .2f..1.05f); assertTrue("never lost: ${m.x}, ${m.y}", m.x in -120f..wide + 120 && m.y in -90f..490f)
                if (m.flying) { flew[i]++; since[i] = 0 } else { rested[i]++; since[i]++; longest = maxOf(longest, since[i]); if (since[i] == 60) { assertTrue("by the time", abs(m.x - wide / 2) < 240 && abs(m.y - 196) < 110); for (o in moths) if (o !== m && !o.flying && kotlin.math.hypot(o.x - m.x, o.y - m.y) < 80) clash++ } }
            } }
            for (i in 0 until 6) assertTrue("rests and flies: ${rested[i]} ${flew[i]}", rested[i] > 300 && flew[i] > 60)
            assertTrue("none stays put long enough to mark the screen", longest < 30 * 60); assertEquals("nobody on top of anybody", 0, clash)
        }
    }

    @Test fun startledMothsLeaveAtOnce() { for (seed in 0..20) { val m = all(World.MOTHS, 1, seed); repeat(30 * 60) { m[0].step(1 / 30f, 1f, m) }; m[0].startle(m[0].x + 5, m[0].y); repeat(20) { m[0].step(1 / 30f, 1f, m) }; assertTrue(m[0].flying) } }

    @Test fun koiStayInThePondAndApart() {
        for (seed in 0..12) {
            val koi = all(World.KOI, 6, seed); var near = 0; var n = 0
            for (f in 0 until 30 * 240) { for (k in koi) k.step(1 / 30f, 1f, koi); if (f > 30 * 20) for (k in koi) { assertTrue("in the pond: ${k.x}, ${k.y}", k.x in -70f..wide + 70 && k.y in -60f..460f); assertTrue(abs(k.curve) < 2.2f); for (o in koi) if (o !== k) { n++; if (kotlin.math.hypot(o.x - k.x, o.y - k.y) < 40) near++ } } }
            assertTrue("they mostly keep apart: ${near * 100f / n}%", near < n * .06)
        }
        val k = all(World.KOI, 1, 3); repeat(600) { k[0].step(1 / 30f, 1f, k) }; val x = k[0].x; val y = k[0].y; k[0].startle(x + 40, y); repeat(60) { k[0].step(1 / 30f, 1f, k) }; assertTrue("swims off", kotlin.math.hypot(k[0].x - x, k[0].y - y) > 55)
    }

    @Test fun everyoneHasAPlaceOfTheirOwn() { for (w in listOf(World.GREAT, World.CLOUDS, World.GALE)) { val l = all(w, w.room.coerceAtMost(6), 2); assertEquals(l.size, l.map { it.slot }.toSet().size); assertTrue(l.all { it.slot < 6 }); if (w == World.GREAT) assertTrue(l.all { it.slot < Wild.EYES.size }) } }

    @Test fun lightningIsNeverAStrobe() {
        // No more than three flashes in any second is the limit for photosensitive people. This has two soft ones, and then waits.
        var peaks = 0; for (i in 1..900) { val a = Wild.glow((i - 1) / 100f); val b = Wild.glow(i / 100f); val c = Wild.glow((i + 1) / 100f); if (b > a && b >= c && b > .1f) peaks++; assertTrue(b in 0f..1f); assertTrue("no jumps", abs(b - a) < .09f) }
        assertTrue("$peaks", peaks <= 2); assertTrue(Wild.glow(Wild.DARK) < .01f)
    }

    @Test fun theTimeInWordsAndRomanNumerals() {
        assertEquals("ten" to "forty-two", Said.hour(22) to Said.minute(42)); assertEquals("twelve", Said.hour(0)); assertEquals("o'clock", Said.minute(0)); assertEquals("oh five", Said.minute(5)); assertEquals("thirty", Said.minute(30))
        assertEquals("XLII", Said.roman(42)); assertEquals("LIX", Said.roman(59)); assertEquals("XII", Said.roman(12)); assertEquals("IX", Said.roman(9)); for (m in 0..59) assertTrue(Said.minute(m).isNotEmpty() && Said.roman(m).isNotEmpty())
        assertEquals("full in 33 minutes", Charge(.6f, true, 33).words()); assertEquals("full in 1 h 5 min", Charge(.2f, true, 65).words()); assertEquals("41% left", Charge(.41f, false, -1).words()); assertEquals("full", Charge(1f, true, 0).words()); assertEquals("charging, 60%", Charge(.6f, true, -1).words())
    }

    @Test fun theRealMoonAndTheRealNight() {
        fun at(y: Int, m: Int, d: Int, h: Int) = java.time.LocalDateTime.of(y, m, d, h, 0).toEpochSecond(java.time.ZoneOffset.UTC) / 60
        // A full moon and a new moon that anybody can look up: 13 March 2025, and 29 March 2025.
        assertTrue(Sky.moon(at(2025, 3, 14, 7)) > .97f); assertTrue(Sky.moon(at(2025, 3, 29, 11)) < .03f)
        assertTrue(Sky.dark(13f) < .01f && Sky.dark(23f) > .99f && Sky.dark(3f) > .99f && Sky.dark(7.2f) in .3f..0.7f)
        val nights = (20000L..60000L).count { Sky.rare(it) }; assertTrue("about one in a hundred: $nights", nights in 320..480)
    }

    @Test fun aChosenSideIsAlwaysTheSideTheyComeFrom() {
        for (kind in listOf(Kind.WHALE, Kind.PROBE, Kind.FOX, Kind.JELLY, Kind.KOHAKU, Kind.LUNA)) for (side in listOf(-1, 1)) for (seed in 0..15) {
            val world = if (kind == Kind.LUNA) World.MOTHS else world(kind); val one = Swimmer(kind, world, wide, Random(seed)); one.from = side; one.arrive(emptyList()); assertTrue("$kind from $side: ${one.x}", (one.x < wide / 2) == (side < 0))
        }
    }

    @Test fun daysOfItDontMakeAnythingJump() {
        // Three days of a fish, a moth and a whale, in long steps, and then looked at closely.
        for ((kind, world) in listOf(Kind.KOHAKU to World.KOI, Kind.LUNA to World.MOTHS, Kind.WHALE to World.OCEAN)) {
            val one = Swimmer(kind, world, wide, Random(5)); val l = listOf(one); one.arrive(emptyList()); repeat(3 * 86400 * 5) { one.step(.2f, 1f, l) }
            var still = 0; var x = one.x; var y = one.y; var far = 0f; repeat(120 * 60) { one.step(1 / 120f, 1f, l); val d = kotlin.math.hypot(one.x - x, one.y - y); if (d < 60) far = maxOf(far, d); if (d == 0f && !(kind == Kind.LUNA && !one.flying)) still++; x = one.x; y = one.y }
            assertTrue("$kind stops and starts: $still", still < 120); assertTrue("$kind jumps $far", far < 3f)
        }
    }
}
