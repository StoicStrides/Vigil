package app.vigil

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.database.MatrixCursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import java.io.File
import java.io.FileNotFoundException
import java.time.Instant
import java.time.LocalDateTime
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.util.concurrent.Executors

/**
 * Copies of the whole set-up. Vigil keeps some for itself, and puts one a day in a folder as well if you've chosen one,
 * where they outlive the app. Nothing's written unless something's changed.
 */
object Backups {
    /** One that Vigil's kept for itself. [why] says what it was for. */
    class Copy(val file: File, val time: Long, val why: String)
    private const val KEPT = 20; private const val OUTSIDE = 30; private const val DAY = 20 * 3_600_000L; const val START = "Vigil backup "
    private val writer = Executors.newSingleThreadExecutor { Thread(it, "backups").apply { isDaemon = true } }

    private fun home(c: Context) = File(c.filesDir, "backups").apply { mkdirs() }
    fun all(c: Context): List<Copy> = home(c).listFiles().orEmpty().mapNotNull { f -> f.name.substringBefore(' ').toLongOrNull()?.let { Copy(f, it, f.name.substringAfter(' ', "").removeSuffix(Kit.END)) } }.sortedByDescending { it.time }

    /** Keeps a copy now. The newest [KEPT] stay. */
    fun keep(c: Context, why: String): Boolean = runCatching {
        val text = Store.of(c).kit(); val f = File(home(c), "${System.currentTimeMillis()} $why${Kit.END}"); val half = File(c.cacheDir, "half"); half.writeText(text)
        // Never a half-written one: it only gets its name once it's all there.
        check(half.renameTo(f)); for (old in all(c).drop(KEPT)) old.file.delete(); true
    }.getOrDefault(false)

    /** For when the clock closes: a copy if it's been a day and something's changed since. */
    fun daily(c: Context) {
        val app = c.applicationContext; val s = Store.of(app)
        writer.execute { val last = all(app).firstOrNull()?.time ?: 0; if (s.changed > last && System.currentTimeMillis() - last > DAY) { keep(app, "Every day"); if (s.folder.isNotEmpty()) outside(app) } }
    }
    fun now(c: Context, done: (String) -> Unit) { val app = c.applicationContext; writer.execute { val a = keep(app, "Saved by you"); val b = Store.of(app).folder.isEmpty() || outside(app); android.os.Handler(app.mainLooper).post { done(if (!a) "It couldn't be saved. The phone may be full." else if (!b) "Saved in Vigil, but not in your folder. Choose the folder again." else "Saved.") } } }

    /** Today's copy in the folder that was chosen. Only files that Vigil named are ever replaced or cleared away. */
    private fun outside(c: Context): Boolean = runCatching {
        val tree = Uri.parse(Store.of(c).folder); val r = c.contentResolver; val name = START + DateTimeFormatter.ISO_LOCAL_DATE.format(LocalDateTime.now()) + Kit.END
        val dir = DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree)); val there = mutableListOf<Pair<String, Uri>>()
        r.query(DocumentsContract.buildChildDocumentsUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree)), arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME, DocumentsContract.Document.COLUMN_DOCUMENT_ID), null, null, null)?.use { while (it.moveToNext()) { val n = it.getString(0) ?: continue; if (n.startsWith(START) && n.endsWith(Kit.END)) there += n to DocumentsContract.buildDocumentUriUsingTree(tree, it.getString(1)) } }
        val at = there.firstOrNull { it.first == name }?.second ?: DocumentsContract.createDocument(r, dir, "application/octet-stream", name)!!
        r.openOutputStream(at, "wt")!!.use { it.write(Store.of(c).kit().toByteArray()) }
        for ((_, old) in there.filter { it.first != name }.sortedByDescending { it.first }.drop(OUTSIDE - 1)) runCatching { DocumentsContract.deleteDocument(r, old) }
        true
    }.getOrDefault(false)

    fun read(c: Context, from: Uri): Kit.Pack {
        val bytes = try { c.contentResolver.openInputStream(from)?.use { it.readNBytes(Kit.MOST + 1) } } catch (e: Exception) { null } ?: throw Kit.Bad("Vigil couldn't open that file.")
        if (bytes.size > Kit.MOST) throw Kit.Bad("That's too big to be a Vigil set-up."); return Kit.read(String(bytes))
    }

    /** "Today at 23:40", or the date. */
    fun day(t: Long): String { if (t <= 0) return "a while ago"; val at = Instant.ofEpochMilli(t).atZone(ZoneId.systemDefault()); val days = LocalDateTime.now().toLocalDate().toEpochDay() - at.toLocalDate().toEpochDay(); val time = DateTimeFormatter.ofPattern("HH:mm").format(at); return when (days) { 0L -> "today at $time"; 1L -> "yesterday at $time"; else -> DateTimeFormatter.ofLocalizedDate(FormatStyle.LONG).format(at) + " at $time" } }

    /** Hands the set-up to whichever app you pick, such as Filex. */
    fun send(c: Context, people: Boolean) {
        File(c.cacheDir, "send").apply { mkdirs() }.resolve(NAME).writeText(Store.of(c).kit(people)); val at = Uri.Builder().scheme("content").authority(c.packageName + ".send").appendPath(NAME).build()
        c.startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("application/octet-stream").putExtra(Intent.EXTRA_STREAM, at).apply { clipData = android.content.ClipData.newRawUri(null, at); addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION) }, null).putExtra(Intent.EXTRA_EXCLUDE_COMPONENTS, arrayOf(android.content.ComponentName(c, SettingsActivity::class.java))))
    }
    const val NAME = "Vigil set-up${Kit.END}"
}

/** Lets the app that you send your set-up with read that one file, and nothing else. */
class SendProvider : ContentProvider() {
    private fun file(u: Uri): File { if (u.pathSegments != listOf(Backups.NAME)) throw FileNotFoundException(); return File(context!!.cacheDir, "send").resolve(Backups.NAME) }
    override fun onCreate() = true
    override fun getType(u: Uri) = "application/octet-stream"
    override fun openFile(u: Uri, mode: String): ParcelFileDescriptor { if (mode != "r") throw FileNotFoundException("Read only"); return ParcelFileDescriptor.open(file(u), ParcelFileDescriptor.MODE_READ_ONLY) }
    override fun query(u: Uri, want: Array<String>?, s: String?, a: Array<String>?, o: String?) = file(u).let { f -> val all = (want ?: arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE)).filter { it == OpenableColumns.DISPLAY_NAME || it == OpenableColumns.SIZE }; MatrixCursor(all.toTypedArray()).apply { addRow(all.map { if (it == OpenableColumns.SIZE) f.length() else f.name }) } }
    override fun insert(u: Uri, v: ContentValues?): Uri? = null
    override fun update(u: Uri, v: ContentValues?, s: String?, a: Array<String>?) = 0
    override fun delete(u: Uri, s: String?, a: Array<String>?) = 0
}
