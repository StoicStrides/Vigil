package app.vigil

import kotlin.math.PI
import kotlin.math.cos

/** What's going on outside, worked out from the time alone, because the app has no internet and doesn't ask where you are. */
object Sky {
    /** How much of the moon is lit tonight, from 0 to 1. [minute] is counted from 1970. */
    fun moon(minute: Long): Float { val days = minute / 1440.0 - 10962.7597; val p = (days / 29.530588853).let { it - kotlin.math.floor(it) }; return ((1 - cos(2 * PI * p)) / 2).toFloat() }
    /** How dark it is at this hour: 0 through the day, 1 at night, and in between around seven and eighteen. */
    fun dark(hour: Float): Float {
        val k = if (hour < 12) unit((hour - 6) / 2.4f) else unit((hour - 16.8f) / 2.4f); val soft = k * k * (3 - 2 * k)
        return if (hour < 12) 1 - soft else soft
    }
    /** Whether something passes tonight. It's always the same nights, but nobody could tell you which. */
    fun rare(day: Long) = (day * 2654435761L ushr 7).mod(100L) == 41L
}
