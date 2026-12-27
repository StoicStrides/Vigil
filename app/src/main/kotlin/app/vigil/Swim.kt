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

/** The sea is always this tall, in its own units. How wide it is depends on the screen. */
const val TALL = 400f

/** [back], [front], [up] and [down] are how far the drawing reaches from its middle, facing right. */
enum class Kind(val label: String, val back: Float, val front: Float, val up: Float, val down: Float, val size: Float, val tag: Float, val ink: Int) {
    JELLY("Jellyfish", 52f, 52f, 46f, 114f, .92f, -58f, 0xFFD6B2FF.toInt()),
    WHALE("Humpback whale", 140f, 118f, 30f, 64f, .95f, 62f, 0xFFB6DBFF.toInt()),
    ANGLER("Anglerfish", 100f, 97f, 77f, 58f, .8f, 60f, 0xFFFFCC5B.toInt()),
    TURTLE("Sea turtle", 62f, 80f, 78f, 72f, .72f, 56f, 0xFFABFFD4.toInt()),
    MANTA("Manta ray", 143f, 76f, 83f, 65f, .7f, 56f, 0xFF8EE6FF.toInt()),
    SQUID("Giant squid", 203f, 117f, 38f, 38f, .68f, 38f, 0xFFFFAC8B.toInt());

    val id get() = name.lowercase()
}

fun lerp(a: Float, b: Float, k: Float) = a + (b - a) * k
fun unit(v: Float) = min(1f, max(0f, v))
private const val TAU = (2 * PI).toFloat()

/** How tightly a jellyfish's bell is squeezed, from 0 to 1. */
fun squeeze(t: Float) = ((sin(t * 1.3f) + 1) / 2).pow(1.6f)

/** A squid's jet: a sudden squeeze, then a slow refill. */
const val JET = 5.4f
fun jet(t: Float): Float { val c = (t / JET).mod(1f); return if (c < .1f) c / .1f else unit(1 - (c - .1f) / .55f).pow(1.5f) }

/**
 * One creature on its way across. It moves in its own manner until it's completely off the screen, then comes back
 * from the other side, on whichever path is clearest.
 */
class Swimmer(val kind: Kind, private val wide: Float, private val rnd: Random = Random.Default) {
    var x = 0f; private set
    var y = 0f; private set
    var dir = 1; private set
    /** Nose up or down, in degrees. */
    var pitch = 0f; private set
    /** Its own clock, which every stroke follows. */
    var t = rnd.nextFloat() * 30; private set
    /** 1 is near. Smaller is further away, for paths that pass behind the time. */
    var near = 1f; private set
    var laps = 0; private set
    private var path = 0f
    private var hurry = 0f
    private var phase = rnd.nextFloat() * TAU
    val size get() = kind.size * near

    /** Comes in from the edge, quickly at first so that you notice. */
    fun arrive(others: List<Swimmer>) { choose(others); start(); hurry = 1f }

    /** Already on its way across, for when the clock has only just opened. */
    fun scatter(others: List<Swimmer>, share: Float) {
        choose(others)
        if (kind == Kind.JELLY) { x = path; y = lerp(TALL - 60, 60f, share) } else { x = lerp(wide * .12f, wide * .88f, if (dir > 0) share else 1 - share); y = path }
        move(0f)
    }

    private fun choose(others: List<Swimmer>) {
        if (kind == Kind.JELLY) {
            val ways = listOf(wide * .1f, wide * .9f, wide * .24f, wide * .76f)
            path = ways.minBy { w -> others.count { it !== this && it.kind == kind && abs(it.path - w) < 60 } * 10 + ways.indexOf(w) + rnd.nextFloat() * 1.8f }
            near = 1f; dir = if (path > wide / 2) -1 else 1
            return
        }
        // Below the time first, then above it, then behind it.
        val ways = listOf(300f, 252f, 64f, 158f)
        val i = ways.indices.minBy { i -> others.count { it !== this && it.kind != Kind.JELLY && abs(it.path - ways[i]) < 30 } * 6 + i * 2.4f + rnd.nextFloat() * 2 }
        path = ways[i] + rnd.nextFloat() * 14 - 7
        near = when (i) { 2 -> .86f; 3 -> .74f; else -> 1f }
        if (laps == 0) dir = if (others.count { it.dir > 0 } > others.count { it.dir < 0 }) -1 else if (others.isEmpty() && rnd.nextBoolean()) -1 else 1
    }

    private fun start() {
        if (kind == Kind.JELLY) { x = path; y = TALL + kind.up * size + 4 } else { x = if (dir > 0) -kind.front * size - 4 else wide + kind.front * size + 4; y = path }
        move(0f)
    }

    /** True once there's nothing of it left on the screen. */
    fun gone() = if (kind == Kind.JELLY) y < -kind.down * size - 4 else if (dir > 0) x > wide + kind.back * size + 4 else x < -kind.back * size - 4

    fun step(dt: Float, speed: Float, others: List<Swimmer>) {
        t += dt * lerp(1f, speed, .5f)
        val in60 = if (kind == Kind.JELLY) y < TALL - kind.down * size * .55f else if (dir > 0) x > kind.front * size * .8f else x < wide - kind.front * size * .8f
        if (in60) hurry = max(0f, hurry - dt * .55f)
        move(dt * speed)
        // Even the slowest of them comes in briskly, so that you notice.
        if (kind == Kind.JELLY) y -= dt * 42 * hurry else x += dir * dt * 58 * hurry
        if (gone()) { laps++; choose(others); start() }
    }

    /** Turns to face the way it's being sent. */
    fun face(way: Int) { dir = way }

    /** Keeps breathing, but stays where it is. */
    fun idle(dt: Float) { t += dt * .8f }

    /** Where each kind goes in [dt] seconds, and how. Speeds are in units a second, on a screen about 880 wide. */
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
        }
        x += dir * forward * dt
    }

    private fun slope(vy: Float, vx: Float) = atan2(vy, vx) * 180 / PI.toFloat()
}
