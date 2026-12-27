package app.vigil

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs
import kotlin.random.Random

class SwimTest {
    private val wide = 880f

    @Test fun everyCreatureLeavesOneSideAndComesBackOnTheOther() {
        for (kind in Kind.entries) {
            val one = Swimmer(kind, wide, Random(4)); one.arrive(emptyList())
            var before = one.x to one.y; val first = one.dir; var time = 0f; val crossings = mutableListOf<Float>(); var last = 0f; var fastest = 0f
            while (crossings.size < 3) {
                one.step(.05f, 1f, listOf(one)); time += .05f
                assertTrue("$kind never came back", time < 2000)
                if (one.laps > crossings.size) {
                    crossings += time - last; last = time
                    if (kind == Kind.JELLY) { assertTrue(before.second < 0); assertTrue(one.y > TALL) }
                    else { assertEquals(first, one.dir); assertTrue(if (first > 0) before.first > wide && one.x < 0 else before.first < 0 && one.x > wide) }
                } else if (crossings.isNotEmpty()) fastest = maxOf(fastest, abs(one.x - before.first) / .05f, abs(one.y - before.second) / .05f)
                before = one.x to one.y
            }
            println("%-7s crosses in %.0f s, at most %.0f units a second".format(kind, crossings[1], fastest))
            assertTrue("$kind isn't slow: ${crossings[1]}", crossings[1] in 45f..330f)
            assertTrue("$kind jumps: $fastest", fastest < 50)
        }
    }

    @Test fun aNewOneIsOnScreenWithinSeconds() {
        for (kind in Kind.entries) for (seed in 1..20) {
            val one = Swimmer(kind, wide, Random(seed)); one.arrive(emptyList()); repeat(140) { one.step(.05f, 1f, listOf(one)) }
            assertTrue("$kind hasn't come in: ${one.x} ${one.y}", one.x in 0f..wide && one.y in 0f..TALL)
        }
    }

    @Test fun theyKeepOutOfEachOthersWay() {
        val all = mutableListOf<Swimmer>()
        for (kind in Kind.entries) { val one = Swimmer(kind, wide, Random(kind.ordinal)); one.arrive(all); all += one }
        val swimming = all.filter { it.kind != Kind.JELLY }.map { it.y }.sorted()
        assertTrue("Too close: $swimming", swimming.zipWithNext().count { (a, b) -> b - a < 25 } <= 1)
    }
}
