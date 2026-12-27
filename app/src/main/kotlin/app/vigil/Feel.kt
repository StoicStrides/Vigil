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
    }

    fun leave(k: Kind) = when (k) {
        Kind.WHALE -> send(VibrationEffect.EFFECT_HEAVY_CLICK, P(PRIMITIVE_THUD, .6f), P(PRIMITIVE_QUICK_FALL, .7f, 40))
        Kind.SQUID -> send(VibrationEffect.EFFECT_CLICK, P(PRIMITIVE_CLICK, 1f), P(PRIMITIVE_QUICK_FALL, .9f))
        Kind.JELLY -> send(VibrationEffect.EFFECT_TICK, P(PRIMITIVE_LOW_TICK, .4f), P(PRIMITIVE_LOW_TICK, .5f, 90), P(PRIMITIVE_LOW_TICK, .3f, 90))
        else -> send(VibrationEffect.EFFECT_CLICK, P(PRIMITIVE_CLICK, .5f), P(PRIMITIVE_QUICK_FALL, .55f))
    }

    /** Off to begin with: a phone that buzzes on a stand rattles. */
    fun arrive(k: Kind) { if (store.buzz) meet(k) }
}
