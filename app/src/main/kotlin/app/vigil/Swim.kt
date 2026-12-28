package app.vigil

import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.sin
import kotlin.random.Random

/** Every scene is this tall, in its own units. How wide it is depends on the screen. */
const val TALL = 400f
private const val TAU = (2 * PI).toFloat()
fun lerp(a: Float, b: Float, k: Float) = a + (b - a) * k
fun unit(v: Float) = min(1f, max(0f, v))

enum class Habitat { SEA, SPACE, WOOD }

/** The scenes. [paths] are how high up things cross, with the best first, and [clock] is where the time goes and how big. The last of its [colours] is the one it rests on. */
enum class World(val label: String, val habitat: Habitat, val colours: List<Int>, val paths: List<Float>, val clock: Pair<Float, Float>) {
    OCEAN("Ocean", Habitat.SEA, listOf(0xFF9A63FF.toInt(), 0xFF3F86FF.toInt(), 0xFF2FDFE4.toInt()), listOf(300f, 252f, 64f, 158f), 150f to 172f),
    DEEP("Deep space", Habitat.SPACE, listOf(0xFFFF9A5C.toInt(), 0xFFC66BFF.toInt(), 0xFF6F92FF.toInt()), listOf(304f, 258f, 62f, 158f), 150f to 172f),
    ORBIT("Planetrise", Habitat.SPACE, listOf(0xFFFFAE5C.toInt(), 0xFF4FA8FF.toInt()), listOf(240f, 58f, 140f), 146f to 172f),
    HOLE("Event horizon", Habitat.SPACE, listOf(0xFFB185FF.toInt(), 0xFFFF6F4A.toInt(), 0xFFFFA94F.toInt()), listOf(338f, 62f, 200f), 152f to 78f),
    FOREST("Forest", Habitat.WOOD, listOf(0xFFFFB054.toInt(), 0xFF8FD66A.toInt(), 0xFFBFD3E6.toInt()), listOf(300f), 140f to 150f);

    val id get() = name.lowercase()
    val kinds get() = Kind.entries.filter { it.habitat == habitat }
}

/** [back], [front], [up] and [down] are how far each drawing reaches from its middle, facing right. [turns] is whether it faces the way it's going, and [eyes] is how high an animal's eyes are. */
enum class Kind(val habitat: Habitat, val label: String, val back: Float, val front: Float, val up: Float, val down: Float, val size: Float, val tag: Float, val ink: Int, val turns: Boolean = true, val eyes: Float = 0f) {
    JELLY(Habitat.SEA, "Jellyfish", 52f, 52f, 46f, 114f, .92f, -58f, 0xFFD6B2FF.toInt()),
    WHALE(Habitat.SEA, "Humpback whale", 140f, 118f, 30f, 64f, .95f, 62f, 0xFFB6DBFF.toInt()),
    ANGLER(Habitat.SEA, "Anglerfish", 100f, 97f, 77f, 58f, .8f, 60f, 0xFFFFCC5B.toInt()),
    TURTLE(Habitat.SEA, "Sea turtle", 62f, 80f, 78f, 72f, .72f, 56f, 0xFFABFFD4.toInt()),
    MANTA(Habitat.SEA, "Manta ray", 143f, 76f, 83f, 65f, .7f, 56f, 0xFF8EE6FF.toInt()),
    SQUID(Habitat.SEA, "Giant squid", 203f, 117f, 38f, 38f, .68f, 38f, 0xFFFFAC8B.toInt()),

    ASTRONAUT(Habitat.SPACE, "Astronaut", 92f, 60f, 62f, 84f, .62f, 66f, 0xFFFFC263.toInt(), false),
    STATION(Habitat.SPACE, "Derelict station", 86f, 86f, 64f, 54f, .82f, 58f, 0xFFFFCE72.toInt(), false),
    RINGED(Habitat.SPACE, "Ringed planet", 102f, 102f, 48f, 48f, .8f, 56f, 0xFFFFDA9E.toInt(), false),
    PROBE(Habitat.SPACE, "Lost probe", 100f, 100f, 76f, 92f, .64f, 70f, 0xFFFF8A68.toInt(), false),
    COMET(Habitat.SPACE, "Comet", 236f, 14f, 26f, 66f, .66f, 36f, 0xFFBDF1FF.toInt()),
    GALAXY(Habitat.SPACE, "Far galaxy", 96f, 96f, 56f, 56f, .62f, 48f, 0xFFFFD5A6.toInt(), false),

    FOX(Habitat.WOOD, "Fox", 44f, 44f, 24f, 24f, .78f, 20f, 0xFFFFA64A.toInt(), false, 318f),
    OWL(Habitat.WOOD, "Eagle owl", 50f, 50f, 34f, 24f, .58f, 21f, 0xFFFFB02E.toInt(), false, 322f),
    WOLF(Habitat.WOOD, "Wolf", 44f, 44f, 28f, 20f, .80f, 20f, 0xFFF6E08A.toInt(), false, 290f),
    LYNX(Habitat.WOOD, "Lynx", 46f, 46f, 28f, 26f, .74f, 20f, 0xFFB8F07A.toInt(), false, 306f),
    STAG(Habitat.WOOD, "Stag", 52f, 52f, 34f, 20f, .53f, 20f, 0xFF86F0DC.toInt(), false, 268f),
    OTHER(Habitat.WOOD, "Something else", 38f, 38f, 18f, 18f, .46f, 19f, 0xFFD8ECFA.toInt(), false, 262f);

    val id get() = name.lowercase()
    /** Further back in the trees than the rest. */
    val behind get() = eyes > 0 && eyes < 280
    /** Never seen to walk. It shuts its eyes in one place and opens them in another. */
    val still get() = name == "OWL" || name == "OTHER"
}

/** How tightly a jellyfish's bell is squeezed, from 0 to 1. */
fun squeeze(t: Float) = ((sin(t * 1.3f) + 1) / 2).pow(1.6f)

/** A squid's jet: a sudden squeeze, then a slow refill. */
const val JET = 5.4f
fun jet(t: Float): Float { val c = (t / JET).mod(1f); return if (c < .1f) c / .1f else unit(1 - (c - .1f) / .55f).pow(1.5f) }

/**
 * Keeps every light on the move, so that no part of the screen wears out before the rest. It goes from side to side and up
 * and down at two paces that don't divide into each other, so it takes days to come back to the same place. It spends as
 * long in the middle as at the ends, and it never goes far enough in a minute for you to see it.
 */
object Roam {
    private const val ACROSS = 101L; private const val DOWN = 67L
    private fun there(minute: Long, of: Long) = 4 * abs(minute.mod(of) / of.toFloat() - .5f) - 1
    /** From -1 to 1. */
    fun x(minute: Long) = there(minute, ACROSS)
    fun y(minute: Long) = there(minute, DOWN)
    /** Which way round to hang a picture that's always brighter on one side. It changes from one day to the next. */
    fun flipped(minute: Long) = (minute / 1440).mod(2L) == 1L
}

/** The gaps between the trees, which are where animals stop to look at you. */
object Trees {
    // Measured from the middle of the screen, between the trunks that were painted in front of each of the two rows of animals.
    private val near = floatArrayOf(-349f, -233f, -99f, 12f, 157f, 267f, 378f); private val far = floatArrayOf(-340f, -227f, -95f, 5f, 158f)
    /** [moved] is how far the trees themselves have gone. */
    fun gaps(wide: Float, behind: Boolean, moved: Float = 0f) = (if (behind) far else near).map { it + wide / 2 + moved }.filter { it in 40f..wide - 40 }
    /** Which gap this is in the middle of, or -1. */
    fun gap(x: Float, wide: Float, behind: Boolean, moved: Float = 0f): Int { val g = if (behind) far else near; for (i in g.indices) if (abs(g[i] + wide / 2 + moved - x) < 4 && x > 40 && x < wide - 40) return i; return -1 }
}

/**
 * One of them, on its way across. Each moves in its own manner until it's completely off the screen, then comes back
 * from the other side, on whichever path is clearest.
 */
class Swimmer(val kind: Kind, val world: World, private val wide: Float, private val rnd: Random = Random.Default) {
    var x = 0f; private set
    var y = 0f; private set
    var dir = 1; private set
    /** Nose up or down, or how far it has tumbled, in degrees. */
    var pitch = 0f; private set
    /** Its own clock, which every stroke follows. */
    var t = rnd.nextFloat() * 30; private set
    /** 1 is near. Smaller is further away, for paths that pass behind the time. */
    var near = 1f; private set
    var laps = 0; private set
    var size = kind.size; private set
    private var path = 0f
    private var hurry = 0f
    private val phase = rnd.nextFloat() * TAU

    // Only for the forest
    /** How far the trees have moved. Whoever's among them goes along. */
    var trees = 0f; set(v) { if (kind.habitat == Habitat.WOOD) x += v - field; field = v }
    /** How far shut its eyes are, where they're looking (-1 to 1 each way), and how wide its pupils are. */
    var shut = 0f; private set
    var lookX = 0f; private set
    var lookY = 0f; private set
    var wideEyed = .4f; private set
    private var pace = 0f; private var staring = 0f; private var left = 0f; private var blinkIn = 1 + rnd.nextFloat() * 4; private var blink = -1f
    private var toX = 0f; private var toY = 0f; private var lookIn = 0f; private var lean = 0f; private var toLean = 0f; private var hiding = 0f; private var caught = 0f; private var dash = 0f; private var last = -1; private var watchful = false

    /** Comes in from the edge, quickly at first so that you notice. */
    fun arrive(others: List<Swimmer>) { choose(others); start(); hurry = 1f; if (kind.still) { shut = 1f; hiding = .3f } }

    /** Already on its way across, for when the clock has only just opened. */
    fun scatter(others: List<Swimmer>, share: Float) {
        choose(others)
        if (kind == Kind.JELLY) { x = path; y = lerp(TALL - 60, 60f, share) } else { x = lerp(wide * .12f, wide * .88f, if (dir > 0) share else 1 - share); y = path }
        if (kind.eyes > 0) perch(others, share); staring = 1 + rnd.nextFloat() * 4; move(0f)
    }

    private fun choose(others: List<Swimmer>) {
        if (kind == Kind.JELLY) {
            val ways = listOf(wide * .1f, wide * .9f, wide * .24f, wide * .76f)
            path = ways.minBy { w -> others.count { it !== this && it.kind == kind && abs(it.path - w) < 60 } * 10 + ways.indexOf(w) + rnd.nextFloat() * 1.8f }
            near = 1f; dir = if (path > wide / 2) -1 else 1; size = kind.size
            return
        }
        val ways = when (kind) { Kind.FOX, Kind.OWL, Kind.WOLF, Kind.LYNX, Kind.STAG, Kind.OTHER -> listOf(kind.eyes); else -> world.paths }
        val i = ways.indices.minBy { i -> others.count { it !== this && it.kind != Kind.JELLY && abs(it.path - ways[i]) < 30 } * 6 + i * 2.4f + rnd.nextFloat() * 2 }
        path = ways[i] + if (kind.eyes > 0) rnd.nextFloat() * 6 - 3 else rnd.nextFloat() * 14 - 7
        near = if (world == World.HOLE) .74f else if (kind.habitat == Habitat.WOOD) 1f else when (i) { ways.size - 1 -> .74f; ways.size - 2 -> .86f; else -> 1f }
        size = kind.size * near
        if (laps == 0) dir = if (others.count { it.dir > 0 } > others.count { it.dir < 0 }) -1 else if (others.isEmpty() && rnd.nextBoolean()) -1 else 1
    }

    private fun start() {
        when (kind) { Kind.JELLY -> { x = path; y = TALL + kind.up * size + 4 }; Kind.OWL, Kind.OTHER -> { y = path; perch(emptyList()) }; else -> { last = -1; x = if (dir > 0) -kind.front * size - 4 else wide + kind.front * size + 4; y = path } }
        move(0f)
    }

    /** Picks a gap where there's nobody else, near [share] of the way across if that matters. */
    private fun perch(others: List<Swimmer>, share: Float = -1f) {
        val was = x; val gaps = Trees.gaps(wide, kind.behind, trees)
        x = gaps.filter { share >= 0 || abs(it - was) > 60 }.minBy { at -> others.sumOf { (if (it === this || abs(it.x - at) > 62) 0 else if (it.kind.behind == kind.behind) 5000 else 1000).toInt() } + (if (share >= 0) abs(at - share * wide) else rnd.nextFloat() * 400) }
        y = path; last = Trees.gap(x, wide, kind.behind, trees); left = (if (kind == Kind.OTHER) 34 else 22) + rnd.nextFloat() * 26
    }

    /** True once there's nothing of it left on the screen. */
    fun gone() = when (kind) { Kind.JELLY -> y < -kind.down * size - 4; Kind.OWL, Kind.OTHER -> false; else -> if (dir > 0) x > wide + kind.back * size + 4 else x < -kind.back * size - 4 }

    fun step(dt: Float, speed: Float, others: List<Swimmer>) {
        t += dt * lerp(1f, speed, .5f)
        val inside = when (kind) { Kind.JELLY -> y < TALL - kind.down * size * .55f; Kind.OWL, Kind.OTHER -> true; else -> if (dir > 0) x > kind.front * size * .8f + 12 else x < wide - kind.front * size * .8f - 12 }
        if (inside) hurry = max(0f, hurry - dt * .55f)
        if (kind.habitat == Habitat.WOOD) live(dt, others)
        move(dt * speed)
        // Even the slowest of them comes in briskly, so that you notice.
        if (kind == Kind.JELLY) y -= dt * 42 * hurry else if (!kind.still) x += dir * dt * 58 * hurry
        if (gone()) { laps++; choose(others); start() }
    }

    /** Turns to face the way it's being sent. */
    fun face(way: Int) { dir = way }

    /** Keeps breathing and blinking, but stays where it is. */
    fun idle(dt: Float) { t += dt * .8f; if (kind.habitat == Habitat.WOOD) { eyes(dt); caught = 1f } }

    /** Looks at something, such as your finger. */
    fun watch(px: Float, py: Float) { toX = ((px - x) / 160).coerceIn(-1f, 1f); toY = ((py - y) / 120).coerceIn(-1f, 1f); lookIn = 1.6f; caught = 1f }

    /** How animals behave when they think you haven't seen them. */
    private fun live(dt: Float, others: List<Swimmer>) {
        eyes(dt)
        if (kind.still) {
            left -= dt; if (left < 0 && hiding == 0f) hiding = .01f
            if (hiding > 0) { hiding += dt; if (hiding > .8f && left < 0) { laps++; perch(others) }; if (hiding > 2.2f) hiding = 0f }
            return
        }
        staring -= dt; dash = max(0f, dash - dt)
        val walk = when (kind) { Kind.FOX -> 20f; Kind.WOLF -> 15f; Kind.LYNX -> 12f; else -> 8f }
        // They only stop where there's nothing in the way, and not where somebody else already has.
        val at = Trees.gap(x + dir * pace * .3f, wide, kind.behind, trees)
        if (at >= 0 && at != last) { last = at; if (rnd.nextFloat() < .8f && others.none { it !== this && it.kind.behind == kind.behind && abs(it.x - x) < 50 }) { staring = (if (kind == Kind.STAG) 6 else 3) + rnd.nextFloat() * 6; watchful = true } }
        // A lynx creeps, then all at once it doesn't.
        if (watchful && staring < 0) { watchful = false; if (kind == Kind.LYNX && rnd.nextFloat() < .5f) dash = .8f }
        val want = if (dash > 0) 58f else if (staring > 0) 0f else walk
        pace += (want - pace) * min(1f, dt * if (dash > 0) 7f else 3.3f)
    }

    private fun eyes(dt: Float) {
        blinkIn -= dt; if (blinkIn < 0 && blink < 0) { blink = 0f; blinkIn = (if (kind == Kind.OTHER) 14 else if (kind == Kind.OWL) 5 else 3) + rnd.nextFloat() * 5; if (rnd.nextFloat() < .22f && kind != Kind.OTHER) blinkIn = .22f }
        val long = when (kind) { Kind.OTHER -> 1.5f; Kind.OWL -> .55f; else -> .24f }
        if (blink >= 0) { blink += dt / long; if (blink > 1) blink = -1f }
        val closing = if (hiding > 0) unit(min(hiding * 2.6f, (2.2f - hiding) * 2.2f)) else 0f
        shut = max(closing, if (blink < 0) 0f else sin(blink * PI.toFloat()).pow(.6f))
        lookIn -= dt; if (lookIn < 0) { lookIn = 1.2f + rnd.nextFloat() * 3.5f; if (staring > 0 && rnd.nextFloat() < .55f || kind == Kind.OTHER) { toX = 0f; toY = 0f } else { toX = (rnd.nextFloat() * 1.4f - .7f + dir * if (pace > 4) .5f else 0f).coerceIn(-1f, 1f); toY = rnd.nextFloat() * .7f - .35f }; if (rnd.nextFloat() < .4f) toLean = (rnd.nextFloat() * 2 - 1) * if (kind == Kind.OWL) 30 else 5 }
        val quick = min(1f, dt * 9); lookX += (toX - lookX) * quick; lookY += (toY - lookY) * quick; lean += (toLean - lean) * min(1f, dt * 1.8f)
        caught = max(0f, caught - dt * .25f); wideEyed += (lerp(.36f + .10f * sin(t * .37f + phase), 1f, caught) - wideEyed) * min(1f, dt * 4)
    }

    /** Where each goes in [dt] seconds, and how. Speeds are in units a second, on a screen about 880 wide. */
    private fun move(dt: Float) {
        val s = t + phase
        val forward: Float
        when (kind) {
            // Long, heavy swells, pushed along by its tail.
            Kind.WHALE -> { forward = 9f * (1 + .14f * sin(t * .75f + 1)); y = path + 11 * sin(s * TAU / 27); pitch = slope(11 * TAU / 27 * cos(s * TAU / 27), forward) * .55f }
            // Flies, banking up and down on each long glide.
            Kind.MANTA -> { forward = 13f * (1 + .22f * sin(t * .95f + .8f)); y = path + 20 * sin(s * TAU / 21); pitch = slope(20 * TAU / 21 * cos(s * TAU / 21), forward) * .6f }
            // A surge with every stroke, then a glide.
            Kind.TURTLE -> { forward = 7f * (1 + .75f * cos(t * 1.15f + .5f)); y = path + 8 * sin(s * TAU / 17); pitch = 5 * cos(s * TAU / 17) + 2 * sin(t * 1.15f) }
            // Shoots forward on each jet, then coasts until it's nearly stopped.
            Kind.SQUID -> { val c = (t / JET).mod(1f); forward = 3.5f + 40 * unit(c / .06f) * exp(-c * 4.6f); y = path + 9 * sin(s * TAU / 23); pitch = 4 * cos(s * TAU / 23) }
            // Mostly waits. Now and then it moves on a little.
            Kind.ANGLER -> { forward = 1.2f + 9 * max(0f, sin(s * TAU / 31)).pow(2); y = path + 6 * sin(s * TAU / 19) + 1.5f * sin(t * .9f); pitch = 3 * sin(s * TAU / 24) }
            // Climbs on every squeeze and sinks a little in between.
            Kind.JELLY -> {
                val push = max(0f, squeeze(t) - squeeze(t - .35f)) * 2.6f
                y -= dt * (24 * push - 1.2f + 2.6f); x = path + 13 * sin(s * TAU / 34); pitch = 5 * cos(s * TAU / 34) * dir
                return
            }

            // Nothing in space pushes itself along. Each keeps whatever drift and spin it was left with.
            Kind.COMET -> { forward = 19f; y = path + 16 * (x / wide - .5f) * dir; pitch = slope(16 / wide * 19, 19f) }
            Kind.RINGED -> { forward = 4f; y = path + 5 * sin(s * TAU / 70); pitch = 2 * sin(s * TAU / 90) }
            Kind.STATION -> { forward = 4.6f; y = path + 5 * sin(s * TAU / 60); pitch = 7 * sin(s * TAU / 75) }
            Kind.PROBE -> { forward = 6f; y = path + 5 * sin(s * TAU / 50); pitch = (s * 1.7f).mod(360f) }
            Kind.ASTRONAUT -> { forward = 4.8f; y = path + 7 * sin(s * TAU / 44); pitch = (-s * 2.3f).mod(360f) }
            Kind.GALAXY -> { forward = 3.4f; y = path + 3 * sin(s * TAU / 80); pitch = 0f }

            // A trot, a prowl, a stalk or a slow walk, with a bob to each step.
            Kind.FOX -> { forward = pace; y = path + 1.8f * abs(sin(t * 5.2f)) * unit(pace / 16) ; pitch = lean + 1.5f * sin(t * 5.2f) * unit(pace / 16) }
            Kind.WOLF -> { forward = pace; y = path + 2 * sin(t * 3.1f) * unit(pace / 12) + 1.2f * sin(s * .5f); pitch = lean + sin(t * 1.55f) * unit(pace / 12) }
            Kind.LYNX -> { forward = pace; y = path + 1.4f * sin(t * 2.6f) * unit(pace / 10) - 3 * unit((pace - 16) / 40); pitch = lean }
            Kind.STAG -> { forward = pace; y = path + 3 * sin(t * 1.9f) * unit(pace / 7) + 2 * sin(s * .4f); pitch = lean * .8f }
            Kind.OWL -> { y = path + .8f * sin(s * .8f); pitch = lean; return }
            Kind.OTHER -> { y = path + 1.5f * sin(s * TAU / 38); pitch = 4 * sin(s * TAU / 55); return }
        }
        x += dir * forward * dt
    }

    private fun slope(vy: Float, vx: Float) = atan2(vy, vx) * 180 / PI.toFloat()
}
