package app.vigil

import android.content.res.Resources
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.DashPathEffect
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.text.TextPaint
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sin

/** What the time can look like. [fit] is how big each needs to be to feel the same size as the others, and [foot] is how far under its middle there's room for something else. */
enum class Style(val label: String, val fit: Float = 1f, val foot: Float = .62f) {
    GLASS("Glass"), THIN("Thin"), SERIF("Serif"), OUTLINE("Outline"), STACKED("Stacked", .72f, .96f), HOUR("Big hour", .80f, .74f), WORDS("Words", .86f, .74f),
    ORBITS("Orbits", 1.1f, .84f), STARS("Stars", 1f, .56f), DOTS("Dots", 1f, .54f), ROMAN("Roman", .8f, .52f), ECLIPSE("Eclipse", 1.05f, .70f), DAY("Daylight", .9f, .70f);
    val id get() = name.lowercase()
    /** Whether there are two dots between the numbers for the battery to fill. */
    val dots get() = this == GLASS || this == THIN || this == SERIF || this == OUTLINE || this == DAY
    companion object { fun of(id: String) = entries.firstOrNull { it.id == id } ?: GLASS }
}

/** What the battery can look like. */
enum class Power(val label: String) {
    OFF("Off"), NUMBER("Number"), LINE("Line"), FILL("Fill"), COLON("Colon"), MOON("Moon"), STARS("Stars"), ORBIT("Orbit"), TIDE("Tide"), EDGE("Edge"), WORDS("Words"), SCENE("The scene");
    val id get() = name.lowercase()
    companion object { fun of(id: String) = entries.firstOrNull { it.id == id } ?: OFF }
}

/** What's left in the battery, whether it's going up, and how many minutes until it's full if that's known. */
class Charge(val level: Float, val charging: Boolean, val minutes: Int) {
    fun words(): String { val p = (level * 100).roundToInt(); return when { !charging -> "$p% left"; p >= 100 -> "full"; minutes < 0 -> "charging, $p%"; minutes < 2 -> "nearly full"; minutes < 60 -> "full in $minutes minutes"; else -> "full in ${minutes / 60} h ${minutes % 60} min" } }
}

object Said {
    private val ONES = listOf("twelve", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen")
    private val TENS = listOf("", "", "twenty", "thirty", "forty", "fifty")
    fun hour(h: Int) = ONES[h % 12]
    fun minute(m: Int) = when { m == 0 -> "o'clock"; m < 10 -> "oh ${ONES[m]}"; m < 20 -> ONES[m]; m % 10 == 0 -> TENS[m / 10]; else -> "${TENS[m / 10]}-${ONES[m % 10]}" }
    fun roman(n: Int): String { var left = n; val s = StringBuilder(); for ((v, t) in listOf(50 to "L", 40 to "XL", 10 to "X", 9 to "IX", 5 to "V", 4 to "IV", 1 to "I")) while (left >= v) { s.append(t); left -= v }; return s.toString().ifEmpty { "·" } }
}

/** Draws the time in every style but the glass one, which has pictures of its own, and the battery in all of them. */
class Face(res: Resources) {
    private val thin = res.getFont(R.font.saira_200); private val light = res.getFont(R.font.saira_300); private val bold = res.getFont(R.font.saira_500); private val old = res.getFont(R.font.cormorant_300)
    private val pen = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER }; private val ink = Paint(Paint.ANTI_ALIAS_FLAG); private val line = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE; strokeCap = Paint.Cap.ROUND; strokeJoin = Paint.Join.ROUND }
    private val path = Path(); private val box = RectF()
    /** How full the column is that takes the place of the two dots, or less than 0 for the dots themselves, and how bright those are. */
    var column = -1f; var dots = 1f

    private fun shade(c: Int, k: Float) = Color.rgb((Color.red(c) * k).toInt().coerceAtMost(255), (Color.green(c) * k).toInt().coerceAtMost(255), (Color.blue(c) * k).toInt().coerceAtMost(255))
    private class Bit(val text: String, val x: Float, val y: Float, val size: Float, val font: Int)

    /** [c] is in the scene's units. [colour] is already as bright as it should be, so that everything drawn here is solid. [fill] is how full the numbers are, or 1. */
    fun time(c: Canvas, style: Style, h: Int, m: Int, clock24: Boolean, x: Float, y: Float, z: Float, colour: Int, fill: Float, t: Float) {
        val hour = (if (clock24) h else (h + 11) % 12 + 1).toString(); val minute = m.toString().padStart(2, '0'); val foot = y + z * .352f
        when (style) {
            Style.GLASS -> Unit
            Style.THIN -> write(c, listOf(Bit("$hour:$minute", x, foot, z, 0)), colour, fill, y, z, t)
            Style.SERIF -> write(c, listOf(Bit("$hour:$minute", x, foot, z * 1.14f, 3)), colour, fill, y, z, t)
            Style.OUTLINE -> write(c, listOf(Bit("$hour:$minute", x, foot, z, 2)), colour, fill, y, z, t, max(.9f, z * .010f))
            Style.STACKED -> write(c, listOf(Bit(hour, x, y - z * .06f, z * .82f, 0), Bit(minute, x, y + z * .62f, z * .82f, 0)), colour, fill, y + z * .28f, z * 1.9f, t)
            Style.HOUR -> write(c, listOf(Bit(hour, x - z * .34f, y + z * .47f, z * 1.35f, 0), Bit(minute, x + z * (if (hour.length > 1) .82f else .52f), y - z * .10f, z * .5f, 1)), colour, fill, y, z * 1.35f, t)
            Style.WORDS -> write(c, listOf(Bit(Said.hour(h), x, y - z * .06f, z * .52f, 0), Bit(Said.minute(m), x, y + z * .46f, z * .52f, 0)), colour, fill, y + z * .1f, z * 1.4f, t)
            Style.ROMAN -> write(c, listOf(Bit(Said.roman((h + 11) % 12 + 1) + if (m == 0) "" else "  ·  ${Said.roman(m)}", x, y + z * .24f, z * .74f, 3)), colour, fill, y, z * .74f, t)
            Style.ORBITS -> {
                line.strokeWidth = .8f; line.color = shade(colour, .34f); c.drawCircle(x, y, z * .30f, line); c.drawCircle(x, y, z * .52f, line)
                for (i in 0 until 12) { val a = i / 12f * TURN; ink.color = shade(colour, if (i % 3 == 0) .85f else .5f); c.drawCircle(x + cos(a) * z * .62f, y + sin(a) * z * .62f, if (i % 3 == 0) 1.6f else .9f, ink) }
                for ((k, a) in listOf((h % 12 + m / 60f) / 12, m / 60f).withIndex()) {
                    val r = z * if (k == 0) .30f else .52f; val at = a * 360 - 90; box.set(x - r, y - r, x + r, y + r); line.strokeWidth = if (k == 0) 1.8f else 1.2f
                    for (j in 1..25) { line.color = shade(colour, .34f + .5f * (1 - j / 26f)); c.drawArc(box, at - j * 2f, 2.1f, false, line) }
                    ink.color = colour; val s = at * PI.toFloat() / 180; c.drawCircle(x + cos(s) * r, y + sin(s) * r, z * if (k == 0) .06f else .034f, ink)
                }
            }
            Style.STARS -> {
                val s = hour.padStart(2, ' ') + minute; val w = z * .30f; val gap = z * .50f; var px = x - gap * 2 + (if (hour.length < 2) -gap / 2 else 0f) + gap * .06f; var n = 0
                for (i in 0 until 4) {
                    if (i == 2) px += z * .14f; val p = SIGNS[s[i]] ?: run { px += gap; null } ?: continue
                    path.rewind(); for (j in p.indices step 2) if (j == 0) path.moveTo(px + p[0] * w, y - w + p[1] * w) else path.lineTo(px + p[j] * w, y - w + p[j + 1] * w); line.strokeWidth = .9f; line.color = shade(colour, .36f); c.drawPath(path, line)
                    for (j in p.indices step 2) { ink.color = shade(colour, .66f + .34f * sin(t * (1 + chance(n) * 1.4f) + n * 2.1f)); c.drawCircle(px + p[j] * w, y - w + p[j + 1] * w, 1.3f + 1.9f * chance(n + 3), ink); n++ }
                    px += gap
                }
            }
            Style.DOTS -> {
                val s = "$hour:$minute"; val u = z * .125f; var px = x - (s.sumOf { (if (it == ':') 2 else 4).toInt() } - 1) * u / 2
                for (ch in s) { val on = GRID[ch]; for (r in 0 until 5) for (q in 0 until if (on == null) 1 else 3) { val lit = if (on == null) r == 1 || r == 3 else on[r * 3 + q] == '1'; if (!lit && on == null) continue; ink.color = if (!lit) shade(colour, .09f) else shade(colour, if ((4.5f - r) / 5 > fill) .25f else 1f); c.drawCircle(px + (q + .5f) * u, y + (r - 2) * u, u * if (lit) .34f else .14f, ink) }; px += (if (on == null) 2 else 4) * u }
            }
            Style.ECLIPSE -> {
                val r = z * .46f; c.save(); path.rewind(); path.addCircle(x, y, r, Path.Direction.CW); c.clipPath(path); ink.color = colour; c.drawCircle(x, y, r, ink); ink.color = Color.BLACK; c.drawCircle(x + lerp(-.02f, 2.03f, m / 60f) * r, y - r * .04f, r * 1.01f, ink); c.restore(); line.color = shade(colour, .55f); line.strokeWidth = .9f; c.drawCircle(x, y, r, line)
                pen.typeface = thin; pen.textSize = z * .34f; pen.style = Paint.Style.STROKE; pen.strokeWidth = 5f; pen.color = Color.BLACK; c.drawText(hour, x + r * .42f, y + z * .12f, pen); pen.style = Paint.Style.FILL; pen.color = colour; c.drawText(hour, x + r * .42f, y + z * .12f, pen)
            }
            Style.DAY -> {
                val r = z * 1.02f; val k = (h + m / 60f) / 24; val by = y + z * .46f; box.set(x - r, by - r, x + r, by + r); line.strokeWidth = 1f; line.color = shade(colour, .28f); c.drawArc(box, 180f, 180f, false, line); line.strokeWidth = 1.8f; line.color = colour; c.drawArc(box, 180f, 180 * k, false, line)
                val a = PI.toFloat() * (1 + k); ink.color = colour; c.drawCircle(x + cos(a) * r, by + sin(a) * r, z * .045f, ink); write(c, listOf(Bit("$hour:$minute", x, by - z * .06f, z * .52f, 0)), colour, fill, by - z * .24f, z * .52f, t)
            }
        }
    }

    /** Anything written can be the battery as well, lit as far up as there's charge. */
    private fun write(c: Canvas, bits: List<Bit>, colour: Int, fill: Float, y: Float, z: Float, t: Float, stroke: Float = 0f) {
        fun go(col: Int) { pen.color = col; pen.style = if (stroke > 0) Paint.Style.STROKE else Paint.Style.FILL; pen.strokeWidth = stroke; for (b in bits) { pen.typeface = when (b.font) { 0 -> thin; 1 -> light; 2 -> bold; else -> old }; pen.fontFeatureSettings = if (b.font == 3) "lnum" else null; pen.textSize = b.size; val mid = b.text.indexOf(':'); if (mid < 0 || column < 0 && dots >= 1) c.drawText(b.text, b.x, b.y, pen) else { val left = b.text.substring(0, mid); val right = b.text.substring(mid + 1); var at = b.x - pen.measureText(b.text) / 2; pen.textAlign = Paint.Align.LEFT; c.drawText(left, at, b.y, pen); at += pen.measureText(left); val step = pen.measureText(":"); if (column >= 0) colon(c, at + step / 2, b.y, b.size, col, column) else { pen.color = shade(col, dots); c.drawText(":", at, b.y, pen); pen.color = col }; c.drawText(right, at + step, b.y, pen); pen.textAlign = Paint.Align.CENTER } }; pen.style = Paint.Style.FILL }
        if (fill >= 1) { go(colour); return }
        go(shade(colour, .24f)); c.save(); c.clipRect(-4000f, lerp(y + z * .36f, y - z * .36f, fill) + 1.4f * sin(t * 1.3f), 4000f, 4000f); go(colour); c.restore()
    }

    /** How far this style reaches each side of its middle, for one unit of its size. */
    fun half(s: Style, orbit: Boolean) = (AROUND[s] ?: AROUND.getValue(Style.GLASS)).first * if (orbit) 1f else .80f

    /** How tall the lit part is, for the glass numbers. */
    fun cut(y: Float, z: Float, fill: Float, t: Float) = lerp(y + z * .36f, y - z * .36f, fill) + 1.4f * sin(t * 1.3f)

    /** The battery on its own, around a time that's [z] big at [x], [y]. [dx] and [dy] are how far everything has wandered. */
    fun power(c: Canvas, p: Power, style: Style, charge: Charge, x: Float, y: Float, z: Float, foot: Float, colour: Int, wide: Float, dx: Float, dy: Float, t: Float, alive: Float) {
        val b = y + z * foot; val l = charge.level; val low = shade(colour, .24f)
        when (p) {
            Power.OFF, Power.FILL, Power.SCENE, Power.COLON -> Unit
            Power.NUMBER, Power.WORDS -> { pen.typeface = light; pen.textSize = max(13.5f, z * .12f); pen.color = shade(colour, .85f); c.drawText(if (p == Power.WORDS) charge.words() else "${(l * 100).roundToInt()}%", x, b + z * .07f, pen) }
            Power.LINE -> { val r = z * 1.05f; line.strokeWidth = 1.6f; line.color = low; c.drawLine(x - r, b, x + r, b, line); line.color = colour; c.drawLine(x - r, b, x - r + 2 * r * l, b, line); if (charge.charging && alive > .01f) { val k = (t * 2.42f / TURN).mod(1f); ink.color = shade(colour, alive); c.drawCircle(x - r + 2 * r * l * k, b, 1.5f + 1.1f * sin(k * PI.toFloat()), ink) } }
            Power.MOON -> { val r = max(7f, z * .105f); val by = b + z * .05f; c.save(); path.rewind(); path.addCircle(x, by, r, Path.Direction.CW); c.clipPath(path); ink.color = colour; c.drawCircle(x, by, r, ink); ink.color = Color.BLACK; c.drawCircle(x - 2.05f * r * l, by, r * 1.02f, ink); c.restore(); line.color = shade(colour, .34f); line.strokeWidth = .9f; c.drawCircle(x, by, r, line) }
            Power.STARS -> for (i in 0 until 10) { val on = i < l * 10; val g = z * .19f; val px = x + (i - 4.5f) * g; val by = b + z * .05f * sin(i * 2.3f + 1); if (i > 0 && on) { line.color = shade(colour, .26f); line.strokeWidth = .7f; c.drawLine(px - g, b + z * .05f * sin((i - 1) * 2.3f + 1), px, by, line) }; ink.color = shade(colour, if (on) lerp(.84f, .68f + .32f * sin(t * ((1 + chance(i)) * 100).toInt() / 100 + i * 2), alive) else .18f); c.drawCircle(px, by, if (on) 1.5f + 1.3f * chance(i + 5) else 1.1f, ink) }
            Power.ORBIT -> { val (kx, ky, down) = AROUND[style] ?: AROUND.getValue(Style.GLASS); val rx = min(z * kx, wide * .47f); val ry = z * ky; c.save(); c.translate(x, y + z * down); c.rotate(-5.7f); box.set(-rx, -ry, rx, ry); line.strokeWidth = 1f; line.color = shade(colour, .18f); c.drawOval(box, line); line.strokeWidth = 1.4f; line.color = shade(colour, .78f); c.drawArc(box, -90f, 360 * l, false, line); val a = -PI.toFloat() / 2 + TURN * l; ink.color = colour; c.drawCircle(cos(a) * rx, sin(a) * ry, max(2.4f, z * .026f), ink); c.restore() }
            // These two reach right across, so they're faint, and they move with everything else.
            Power.TIDE -> { val top = lerp(TALL - 4, TALL * .16f, l) + dy * .6f; line.strokeWidth = 1.3f; for (j in 0 until 3) { path.rewind(); for (i in 0..72) { val px = i / 72f * wide; val q = top + j * 7 + sin(px * .018f + t * (.8f - j * .2f) + j + dx * .05f) * (3 + j) * lerp(.35f, 1f, alive); if (i == 0) path.moveTo(px, q) else path.lineTo(px, q) }; line.color = shade(colour, floatArrayOf(.62f, .27f, .14f)[j]); c.drawPath(path, line) } }
            Power.EDGE -> { val g = 9f + 3.5f * (dx / 48); val v = 9f + 3.5f * (dy / 22); val r = 26f; box.set(g, v, wide - g, TALL - v); path.rewind(); path.moveTo(wide / 2, box.bottom); path.lineTo(box.left + r, box.bottom); path.arcTo(box.left, box.bottom - 2 * r, box.left + 2 * r, box.bottom, 90f, 90f, false); path.arcTo(box.left, box.top, box.left + 2 * r, box.top + 2 * r, 180f, 90f, false); path.arcTo(box.right - 2 * r, box.top, box.right, box.top + 2 * r, 270f, 90f, false); path.arcTo(box.right - 2 * r, box.bottom - 2 * r, box.right, box.bottom, 0f, 90f, false); path.close()
                val round = 2 * (box.width() + box.height()) - 8 * r + TURN * r; line.strokeWidth = 1.4f; line.color = shade(colour, .10f); c.drawPath(path, line); line.color = shade(colour, .62f); line.pathEffect = DashPathEffect(floatArrayOf(max(.1f, round * l), round), 0f); c.drawPath(path, line); line.pathEffect = null }
        }
    }

    /** The two dots of the glass and thin styles, as a little column that fills. */
    fun colon(c: Canvas, x: Float, foot: Float, z: Float, colour: Int, l: Float) { line.strokeWidth = z * .035f; line.color = shade(colour, .24f); c.drawLine(x, foot - z * .62f, x, foot - z * .06f, line); line.color = colour; c.drawLine(x, foot - z * .06f, x, foot - z * lerp(.061f, .62f, l), line) }

    private companion object {
        const val TURN = (2 * PI).toFloat()
        /** How far an orbit has to reach to go round each of them, and how far down its middle is. */
        val AROUND = mapOf(Style.GLASS to Triple(1.50f, .56f, 0f), Style.STACKED to Triple(1.10f, .98f, .05f), Style.HOUR to Triple(1.55f, .82f, 0f), Style.WORDS to Triple(1.95f, .84f, .10f), Style.ORBITS to Triple(1.05f, .80f, 0f), Style.ROMAN to Triple(2.55f, .80f, 0f), Style.ECLIPSE to Triple(1.05f, .78f, 0f), Style.DAY to Triple(1.62f, .98f, 0f))
        fun chance(n: Int) = abs(sin(n * 127.1f + 311.7f) * 43758.547f).let { it - it.toInt() }
        /** Each number as a few stars, joined up. */
        val SIGNS = mapOf('0' to floatArrayOf(0f, 0f, 1f, 0f, 1f, 2f, 0f, 2f, 0f, 0f), '1' to floatArrayOf(.2f, .4f, .6f, 0f, .6f, 2f), '2' to floatArrayOf(0f, .3f, .5f, 0f, 1f, .5f, 0f, 2f, 1f, 2f), '3' to floatArrayOf(0f, 0f, 1f, .2f, .45f, .95f, 1f, 1.5f, 0f, 2f), '4' to floatArrayOf(.7f, 2f, .7f, 0f, 0f, 1.35f, 1f, 1.35f), '5' to floatArrayOf(1f, 0f, .1f, 0f, 0f, .9f, 1f, 1.25f, .7f, 2f, 0f, 1.9f), '6' to floatArrayOf(.8f, 0f, 0f, 1.2f, .3f, 2f, 1f, 1.6f, .6f, 1f, 0f, 1.2f), '7' to floatArrayOf(0f, 0f, 1f, 0f, .4f, 2f), '8' to floatArrayOf(.5f, 1f, 0f, .4f, .5f, 0f, 1f, .4f, .5f, 1f, 0f, 1.6f, .5f, 2f, 1f, 1.6f, .5f, 1f), '9' to floatArrayOf(1f, .8f, .4f, 1f, 0f, .4f, .7f, 0f, 1f, .8f, .2f, 2f))
        val GRID = mapOf('0' to "111101101101111", '1' to "010110010010111", '2' to "111001111100111", '3' to "111001111001111", '4' to "101101111001001", '5' to "111100111001111", '6' to "111100111101111", '7' to "111001001001001", '8' to "111101111101111", '9' to "111101111001111")
    }
}
