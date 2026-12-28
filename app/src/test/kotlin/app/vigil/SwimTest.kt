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
        for (kind in Kind.entries.filter { !it.still }) {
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
        for (world in World.entries) for (kind in world.kinds) for (seed in 1..20) {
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
        assertEquals(18, World.entries.flatMap { it.kinds }.toSet().size); assertEquals(Kind.entries.size, 18)
    }
}
