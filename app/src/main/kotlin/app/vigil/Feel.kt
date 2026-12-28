package app.vigil

import android.content.Context
import android.os.Build
import android.os.VibrationAttributes
import android.os.VibrationEffect
import android.os.VibrationEffect.Composition.PRIMITIVE_CLICK
import android.os.VibrationEffect.Composition.PRIMITIVE_LOW_TICK
import android.os.VibrationEffect.Composition.PRIMITIVE_QUICK_FALL
import android.os.VibrationEffect.Composition.PRIMITIVE_QUICK_RISE
import android.os.VibrationEffect.Composition.PRIMITIVE_SLOW_RISE
import android.os.VibrationEffect.Composition.PRIMITIVE_SPIN
import android.os.VibrationEffect.Composition.PRIMITIVE_THUD
import android.os.VibrationEffect.Composition.PRIMITIVE_TICK
import android.os.VibratorManager

/** What everything feels like under your finger. Each creature has a touch of its own. */
class Feel(context: Context) {
    private val store = Store.of(context)
    private val motor = context.getSystemService(VibratorManager::class.java).defaultVibrator
    private val touch = VibrationAttributes.createForUsage(VibrationAttributes.USAGE_TOUCH)
    private class P(val what: Int, val how: Float, val wait: Int = 0)

    private fun send(plain: Int, vararg p: P) {
        if (!store.haptics || !motor.hasVibrator()) return
        val e = if (motor.areAllPrimitivesSupported(*p.map { it.what }.toIntArray())) VibrationEffect.startComposition().apply { p.forEach { addPrimitive(it.what, it.how, it.wait) } }.compose() else VibrationEffect.createPredefined(plain)
        runCatching { motor.vibrate(e, touch) }
    }

    fun tick() = send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_LOW_TICK, .35f))
    fun press() = send(VibrationEffect.EFFECT_CLICK, P(PRIMITIVE_CLICK, .45f))
    fun back() = send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_QUICK_FALL, .4f))
    /** The point in a swipe where letting go will send it away. */
    fun edge() = send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_TICK, .7f))

    fun meet(k: Kind) = when (k) {
        Kind.WHALE -> send(VibrationEffect.EFFECT_HEAVY_CLICK, P(PRIMITIVE_SLOW_RISE, .55f), P(PRIMITIVE_THUD, .5f), P(PRIMITIVE_QUICK_FALL, .4f))
        Kind.JELLY -> send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_QUICK_RISE, .22f), P(PRIMITIVE_LOW_TICK, .4f, 40), P(PRIMITIVE_LOW_TICK, .28f, 110), P(PRIMITIVE_LOW_TICK, .16f, 130))
        Kind.SQUID -> send(VibrationEffect.EFFECT_CLICK, P(PRIMITIVE_CLICK, .9f), P(PRIMITIVE_QUICK_FALL, .6f))
        Kind.TURTLE -> send(VibrationEffect.EFFECT_DOUBLE_CLICK, P(PRIMITIVE_TICK, .6f), P(PRIMITIVE_TICK, .35f, 130))
        Kind.MANTA -> send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_QUICK_RISE, .45f), P(PRIMITIVE_QUICK_FALL, .35f, 60))
        Kind.ANGLER -> send(VibrationEffect.EFFECT_HEAVY_CLICK, P(PRIMITIVE_SPIN, .35f), P(PRIMITIVE_THUD, .8f))

        Kind.COMET -> send(VibrationEffect.EFFECT_CLICK, P(PRIMITIVE_QUICK_RISE, .5f), P(PRIMITIVE_CLICK, .6f), P(PRIMITIVE_LOW_TICK, .3f, 50), P(PRIMITIVE_LOW_TICK, .15f, 60))
        Kind.RINGED -> send(VibrationEffect.EFFECT_HEAVY_CLICK, P(PRIMITIVE_SLOW_RISE, .35f), P(PRIMITIVE_THUD, .35f))
        // Its lamp, twice, a long way off.
        Kind.PROBE -> send(VibrationEffect.EFFECT_DOUBLE_CLICK, P(PRIMITIVE_TICK, .5f), P(PRIMITIVE_TICK, .25f, 220))
        // A heartbeat.
        Kind.ASTRONAUT -> send(VibrationEffect.EFFECT_DOUBLE_CLICK, P(PRIMITIVE_THUD, .35f), P(PRIMITIVE_THUD, .55f, 110))
        // Old metal, moving.
        Kind.STATION -> send(VibrationEffect.EFFECT_HEAVY_CLICK, P(PRIMITIVE_CLICK, .35f), P(PRIMITIVE_SPIN, .25f, 30), P(PRIMITIVE_LOW_TICK, .5f))
        Kind.GALAXY -> send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_SPIN, .3f), P(PRIMITIVE_SPIN, .15f))

        // Three quick steps, a pounce, one heavy hoof, a head turning, a heavier step, and something that isn't there.
        Kind.FOX -> send(VibrationEffect.EFFECT_DOUBLE_CLICK, P(PRIMITIVE_TICK, .4f), P(PRIMITIVE_TICK, .5f, 60), P(PRIMITIVE_TICK, .65f, 60))
        Kind.LYNX -> send(VibrationEffect.EFFECT_CLICK, P(PRIMITIVE_LOW_TICK, .3f), P(PRIMITIVE_CLICK, .7f, 120))
        Kind.STAG -> send(VibrationEffect.EFFECT_HEAVY_CLICK, P(PRIMITIVE_THUD, .9f))
        Kind.OWL -> send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_QUICK_RISE, .3f), P(PRIMITIVE_LOW_TICK, .5f, 70))
        Kind.WOLF -> send(VibrationEffect.EFFECT_HEAVY_CLICK, P(PRIMITIVE_SLOW_RISE, .3f), P(PRIMITIVE_CLICK, .8f))
        Kind.OTHER -> send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_LOW_TICK, .12f), P(PRIMITIVE_SLOW_RISE, .18f, 180))

        // Wings against your finger, a fish turning under it, and thunder a long way off.
        Kind.DEATH, Kind.LUNA, Kind.TIGER, Kind.EMPEROR, Kind.HAWK, Kind.ATLAS -> send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_LOW_TICK, .30f), P(PRIMITIVE_LOW_TICK, .42f, 26), P(PRIMITIVE_LOW_TICK, .36f, 26), P(PRIMITIVE_LOW_TICK, .24f, 28), P(PRIMITIVE_LOW_TICK, .12f, 34))
        Kind.KOHAKU, Kind.TANCHO, Kind.OGON, Kind.SHOWA, Kind.ASAGI, Kind.SANKE -> send(VibrationEffect.EFFECT_CLICK, P(PRIMITIVE_QUICK_FALL, .45f), P(PRIMITIVE_LOW_TICK, .3f, 70))
        Kind.LEVIATHAN, Kind.WRAITH, Kind.WYRM, Kind.CROWN, Kind.STRIDER, Kind.ANTLER -> send(VibrationEffect.EFFECT_HEAVY_CLICK, P(PRIMITIVE_SLOW_RISE, .30f), P(PRIMITIVE_THUD, .85f), P(PRIMITIVE_SPIN, .22f, 60), P(PRIMITIVE_LOW_TICK, .3f, 90), P(PRIMITIVE_LOW_TICK, .14f, 120))
    }

    fun leave(k: Kind) = when (k) {
        Kind.WHALE -> send(VibrationEffect.EFFECT_HEAVY_CLICK, P(PRIMITIVE_THUD, .6f), P(PRIMITIVE_QUICK_FALL, .7f, 40))
        Kind.SQUID -> send(VibrationEffect.EFFECT_CLICK, P(PRIMITIVE_CLICK, 1f), P(PRIMITIVE_QUICK_FALL, .9f))
        Kind.JELLY -> send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_LOW_TICK, .4f), P(PRIMITIVE_LOW_TICK, .5f, 90), P(PRIMITIVE_LOW_TICK, .3f, 90))
        Kind.COMET -> send(VibrationEffect.EFFECT_CLICK, P(PRIMITIVE_CLICK, .8f), P(PRIMITIVE_QUICK_FALL, .8f))
        Kind.FOX, Kind.WOLF, Kind.LYNX, Kind.STAG -> send(VibrationEffect.EFFECT_DOUBLE_CLICK, P(PRIMITIVE_TICK, .7f), P(PRIMITIVE_TICK, .45f, 55), P(PRIMITIVE_TICK, .25f, 60), P(PRIMITIVE_LOW_TICK, .15f, 65))
        Kind.OWL -> send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_QUICK_RISE, .35f), P(PRIMITIVE_QUICK_FALL, .3f), P(PRIMITIVE_QUICK_RISE, .2f, 40))
        Kind.OTHER -> send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_SLOW_RISE, .15f))
        Kind.LEVIATHAN, Kind.WRAITH, Kind.WYRM, Kind.CROWN, Kind.STRIDER, Kind.ANTLER -> send(VibrationEffect.EFFECT_HEAVY_CLICK, P(PRIMITIVE_THUD, 1f), P(PRIMITIVE_LOW_TICK, .4f, 80), P(PRIMITIVE_LOW_TICK, .2f, 110))
        else -> send(VibrationEffect.EFFECT_CLICK, P(PRIMITIVE_CLICK, .5f), P(PRIMITIVE_QUICK_FALL, .55f))
    }

    /** Off to begin with: a phone that buzzes on a stand rattles. */
    fun arrive(k: Kind) { if (store.buzz) meet(k) }
}
