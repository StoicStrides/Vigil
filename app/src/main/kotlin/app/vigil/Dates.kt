package app.vigil

import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Typeface
import android.icu.text.SimpleDateFormat
import android.icu.util.Calendar
import android.text.format.DateFormat
import java.util.Date
import java.util.Locale
import kotlin.math.max

/** The ways that the date can be written. */
enum class Dated(val label: String) {
    FULL("Tuesday 29 December"), SHORT("Tue 29 Dec"), NUMBERS("29 · 12"), DAY("Tuesday"), WORDS("The twenty-ninth"), ROMAN("XXIX · XII"), STACKED("Stacked"), WEEK("The week"), YEAR("The year");
    val id get() = name.lowercase()
    companion object { fun of(id: String) = entries.firstOrNull { it.id == id } ?: FULL }
}

/** The date, written or drawn. Everything's worked out once, when the day or the style changes. */
class Dates(private val thin: Typeface, private val regular: Typeface, private val bold: Typeface, private val old: Typeface) {
    private val pen = Paint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER }; private val dot = Paint(Paint.ANTI_ALIAS_FLAG)
    private var made = ""; private var style = Dated.FULL; private var words = ""; private var top = ""; private var foot = ""; private var letters = emptyList<String>(); private var today = 0; private var through = 0f; private var months = FloatArray(0)
    /** Where it last was, so that a finger can find it. */
    val box = RectF()
    val line get() = words

    fun set(now: Date, s: Dated, l: Locale) {
        val c = Calendar.getInstance(l); c.time = now; val day = c.get(Calendar.DAY_OF_YEAR); val key = "$s $l ${c.get(Calendar.YEAR)} $day"; if (key == made) return
        made = key; style = s
        fun f(p: String) = SimpleDateFormat(p, l).format(now)
        fun best(p: String) = f(DateFormat.getBestDateTimePattern(l, p))
        val d = c.get(Calendar.DAY_OF_MONTH); val m = c.get(Calendar.MONTH) + 1
        words = when (s) {
            Dated.SHORT -> best("EEEdMMM"); Dated.DAY -> f("EEEE"); Dated.STACKED -> "$d"; Dated.YEAR -> best("dMMM")
            Dated.NUMBERS -> best("ddMM").split(Regex("\\D+")).filter { it.isNotEmpty() }.joinToString(" · ")
            // Only written out where these are the words for it.
            Dated.WORDS -> if (l.language == "en") "the ${nth(d)} of ${f("MMMM")}" else best("EEEEdMMMM")
            Dated.ROMAN -> "${roman(d)} · ${roman(m)}"
            else -> best("EEEEdMMMM")
        }
        top = f("EEE").uppercase(l); foot = f("MMM").uppercase(l)
        val first = c.firstDayOfWeek; today = (c.get(Calendar.DAY_OF_WEEK) - first).mod(7); letters = List(7) { i -> val w = c.clone() as Calendar; w.add(Calendar.DAY_OF_YEAR, i - today); SimpleDateFormat("EEEEE", l).format(w.time) }
        val all = c.getActualMaximum(Calendar.DAY_OF_YEAR); through = (day - .5f) / all; months = FloatArray(11) { i -> val w = c.clone() as Calendar; w.set(Calendar.DAY_OF_MONTH, 1); w.set(Calendar.MONTH, i + 1); (w.get(Calendar.DAY_OF_YEAR) - 1f) / all }
    }

    private fun face(f: String) = when (f) { "thin" -> thin; "regular" -> regular; "bold" -> bold; "old" -> old; else -> if (style == Dated.WORDS || style == Dated.ROMAN) old else if (style == Dated.STACKED) thin else regular }
    /** How much taller the old letters have to be to look the same size. */
    private fun grown(f: String) = if (face(f) === old) 1.28f else 1f

    /** How far it reaches each side of its middle, and how tall it is, when its writing is [z] tall. */
    fun half(z: Float, f: String): Float { pen.typeface = face(f); pen.letterSpacing = .01f; pen.textSize = 100f; val w = pen.measureText(words) / 200 * grown(f); return z * when (style) { Dated.STACKED -> max(w * BIG, 1.3f); Dated.WEEK -> 5.2f; Dated.YEAR -> 7.5f; else -> w } }
    fun tall(z: Float) = z * when (style) { Dated.STACKED -> BIG * .78f + 2.1f; Dated.WEEK -> 1.45f; Dated.YEAR -> 1.75f; else -> .95f }

    /** Draws it with its middle at [x] and its top at [y]. */
    fun draw(c: Canvas, x: Float, y: Float, z: Float, f: String, colour: Int, k: Float) {
        val h = half(z, f); box.set(x - h, y, x + h, y + tall(z)); if (k < .004f) return
        pen.typeface = face(f); pen.letterSpacing = .01f; pen.textSize = z * grown(f); pen.color = shade(colour, k)
        when (style) {
            Dated.STACKED -> {
                pen.textSize = z * BIG * grown(f); write(c, words, x, y + z * (1.05f + BIG * .74f), k); pen.typeface = if (face(f) === old) old else regular; pen.letterSpacing = .18f; pen.textSize = z * .78f * grown(f); pen.color = shade(colour, k * .72f)
                write(c, top, x + z * .07f, y + z * .66f, k); write(c, foot, x + z * .07f, y + z * (BIG * .78f + 1.95f), k)
            }
            Dated.WEEK -> for (i in 0 until 7) { val px = x + (i - 3) * z * 1.6f; pen.color = shade(colour, k * if (i == today) 1f else if (i < today) .26f else .46f); write(c, letters[i], px, y + z * .76f, k); if (i == today) { dot.color = shade(colour, k); c.drawCircle(px, y + z * 1.28f, z * .085f, dot) } }
            Dated.YEAR -> {
                val l = x - z * 7.3f; val w = z * 14.6f; val at = l + w * through; val by = y + z * 1.42f; dot.strokeWidth = max(1f, z * .055f); dot.color = shade(colour, k * .24f); c.drawLine(l, by, l + w, by, dot); for (m in months) c.drawLine(l + w * m, by - z * .16f, l + w * m, by + z * .16f, dot)
                dot.color = shade(colour, k * .85f); c.drawLine(l, by, at, by, dot); dot.color = shade(colour, k); c.drawCircle(at, by, z * .16f, dot); pen.textSize = z * .82f * grown(f); val half = pen.measureText(words) / 2; write(c, words, at.coerceIn(l + half, max(l + half, l + w - half)), y + z * .72f, k)
            }
            else -> write(c, words, x, y + z * .76f, k)
        }
    }
    /** With a dark edge, so that whatever passes behind can be told from it. */
    private fun write(c: Canvas, t: String, x: Float, y: Float, k: Float) {
        // The old letters are too fine for one.
        if (pen.typeface === old) { c.drawText(t, x, y, pen); return }
        val was = pen.color; pen.style = Paint.Style.STROKE; pen.strokeWidth = 5f; pen.strokeJoin = Paint.Join.ROUND; pen.color = Color.argb((solid(k) * 255).toInt(), 0, 0, 0); c.drawText(t, x, y, pen); pen.style = Paint.Style.FILL; pen.color = was; c.drawText(t, x, y, pen)
    }
    /** Dim, but not see-through, or whatever's behind would show in the letters. */
    private fun solid(k: Float) = (k * 3).coerceIn(0f, 1f)
    private fun shade(c: Int, k: Float): Int { val a = solid(k); val d = if (a <= 0) 0f else (k / a).coerceAtMost(1f); return Color.argb((a * 255).toInt(), (Color.red(c) * d).toInt(), (Color.green(c) * d).toInt(), (Color.blue(c) * d).toInt()) }

    companion object {
        private const val BIG = 3.1f
        private val ONES = listOf("", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth", "thirteenth", "fourteenth", "fifteenth", "sixteenth", "seventeenth", "eighteenth", "nineteenth")
        fun nth(d: Int) = when { d < 20 -> ONES[d]; d == 20 -> "twentieth"; d < 30 -> "twenty-" + ONES[d - 20]; d == 30 -> "thirtieth"; else -> "thirty-first" }
        fun roman(n: Int): String { var left = n; return buildString { for ((v, s) in listOf(10 to "X", 9 to "IX", 5 to "V", 4 to "IV", 1 to "I")) while (left >= v) { append(s); left -= v } } }
    }
}
