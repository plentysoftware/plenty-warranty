package org.plentysoftware.warranty

import android.content.Context
import android.graphics.Paint
import android.graphics.Typeface
import android.graphics.pdf.PdfDocument
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import org.plentysoftware.share.PlentyFiles
import java.io.File
import java.io.OutputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Settings > Your data, and Move your data: everything (warranties, their files and claims) as one .zip. Bringing
 * one in adds what isn't here; it also takes a Warracker or other spreadsheet (.csv).
 */
object WarrantyData : PlentyDataSource {
    override val appName = "Plenty Warranty"
    override val kind = "warranties"

    private fun stamp() = SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date())

    override fun export(context: Context): PlentyExport {
        val f = PlentyFiles.temp(context, ".zip")
        val store = WarrantyStore.get(context)
        f.outputStream().use { out -> Backup.write(out, store.all()) { a -> store.fileOf(a)?.inputStream() } }
        return PlentyExport("plenty-warranty-${stamp()}.zip", "application/zip", f)
    }

    override fun import(context: Context, bytes: ByteArray, name: String?): String = Importer.any(context, bytes.inputStream(), name)

    override fun importFile(context: Context, file: File, name: String?): String = file.inputStream().use { Importer.any(context, it, name) }

    /** What starts a warranty sent with Send to a phone nearby (the rest is a Plenty Warranty backup, in base64). */
    const val SEND_PREFIX = "PLENTYWARRANTY1:"

    /** The most a warranty sent to a phone nearby carries with its files (more than this: sent without its files). */
    const val SEND_MAX = 40L * 1024 * 1024

    /**
     * One warranty for Send to a phone nearby: it and its claims, with its receipts and other files when they fit
     * ([SEND_MAX]), as a Plenty Warranty backup. Who it's shared with on your server doesn't go. Returns the text and
     * whether its files went too.
     */
    fun sendText(context: Context, w: Warranty): Pair<String, Boolean> {
        val store = WarrantyStore.get(context)
        val clean = w.copy(share = "private", phoneOnly = false, remote = "", rev = 0, dirty = false, owner = "", ownerId = "", viewOnly = false)
        val size = (w.files + w.claims.flatMap { it.files }).sumOf { store.fileOf(it)?.length() ?: 0L }
        val withFiles = size <= SEND_MAX
        val out = java.io.ByteArrayOutputStream()
        Backup.write(out, listOf(clean)) { a -> if (withFiles) store.fileOf(a)?.inputStream() else null }
        return SEND_PREFIX + android.util.Base64.encodeToString(out.toByteArray(), android.util.Base64.NO_WRAP) to withFiles
    }

    /** A warranty sent from another phone (scanned on Move to a new phone > Receive): added as a new one of yours. */
    override fun importText(context: Context, text: String): String? {
        val t = text.trim()
        if (!t.startsWith(SEND_PREFIX)) return null
        val bytes = try {
            android.util.Base64.decode(t.removePrefix(SEND_PREFIX), android.util.Base64.NO_WRAP)
        } catch (_: Exception) {
            return null
        }
        if (bytes.size > org.plentysoftware.share.PlentyFiles.MAX_BYTES) return null
        return Importer.backup(context, bytes.inputStream())
    }
}

object Importer {
    /** A backup .zip, its .json, or a spreadsheet: whichever it is. Returns what happened, in words. */
    fun any(context: Context, input: java.io.InputStream, name: String?): String {
        val b = java.io.BufferedInputStream(input)
        b.mark(8)
        val head = ByteArray(2).also { b.read(it) }
        b.reset()
        val lower = name.orEmpty().lowercase()
        val isZip = head[0] == 'P'.code.toByte() && head[1] == 'K'.code.toByte()
        return if (isZip || lower.endsWith(".json") || head[0] == '{'.code.toByte()) backup(context, b) else sheet(context, b)
    }

    fun sheet(context: Context, input: java.io.InputStream): String {
        val bytes = input.readUpTo(20L * 1024 * 1024) ?: throw IllegalArgumentException(context.getString(R.string.wr_import_not_sheet))
        val r = SheetImport.read(bytes.toString(Charsets.UTF_8), WarrantyPrefs(context).currency, context.getString(R.string.wr_import_not_sheet))
        val added = add(context, r.warranties) { null }
        return context.resources.getQuantityString(R.plurals.wr_imported, added, added)
    }

    fun backup(context: Context, input: java.io.InputStream): String {
        val store = WarrantyStore.get(context)
        val tmp = File(context.cacheDir, "import-" + System.nanoTime()).apply { mkdirs() }
        try {
            val list = Backup.read(input, context.getString(R.string.wr_import_not_backup)) { path, data ->
                File(tmp, path.removePrefix("files/").replace('/', '_')).outputStream().use { data.copyTo(it) }
            }
            val added = add(context, list) { path -> File(tmp, path.removePrefix("files/").replace('/', '_')).takeIf { it.exists() } }
            return context.resources.getQuantityString(R.plurals.wr_imported, added, added)
        } finally {
            tmp.deleteRecursively()
            store.tidyFiles()
        }
    }

    /**
     * Adds warranties brought in (as new ones of yours), skipping ones already here. [fileAt]: the file for an
     * attachment's [Attachment.file] (its path in the zip, or a downloaded one), or null if there isn't one.
     */
    fun add(context: Context, list: List<Warranty>, fileAt: (String) -> File?): Int {
        val store = WarrantyStore.get(context)
        val prefs = WarrantyPrefs(context)
        val have = store.all()
        var added = 0
        val place = prefs.newPlace
        for (w in list) {
            if (w.name.isBlank() || have.any { Backup.same(it, w) }) continue
            fun take(a: Attachment): Attachment? {
                val f = fileAt(a.file) ?: return null
                return try {
                    f.inputStream().use { store.addFile(it, a.name, a.mime, a.kind) }.copy(id = a.id)
                } catch (_: Exception) {
                    null
                }
            }
            val files = w.files.mapNotNull(::take)
            val claims = w.claims.map { c -> c.copy(files = c.files.mapNotNull(::take)) }
            store.save(
                w.copy(
                    id = newId(), files = files, claims = claims, cover = w.cover.takeIf { id -> files.any { it.id == id } }.orEmpty(),
                    remote = "", rev = 0, dirty = false, owner = "", ownerId = "", viewOnly = false,
                    // shared with the household stays so; shared with people of another server can't be (they aren't here)
                    share = if (place == "household") "household" else w.share.substringBefore(';').takeIf { it.startsWith("household") } ?: "private",
                    phoneOnly = place == "phone", currency = w.currency.ifEmpty { prefs.currency },
                ),
                touch = false,
            )
            added++
        }
        if (added > 0) WarrantySync.soon(context)
        return added
    }
}

/** Your warranties as a list on paper (A4): what, where from, when it ends, and how much, page after page. */
object Pdf {
    fun write(context: Context, list: List<Warranty>, out: OutputStream) {
        val doc = PdfDocument()
        val w = 595
        val h = 842
        val m = 40f
        val title = Paint().apply { textSize = 18f; typeface = Typeface.DEFAULT_BOLD; isAntiAlias = true }
        val head = Paint().apply { textSize = 9f; typeface = Typeface.DEFAULT_BOLD; isAntiAlias = true }
        val body = Paint().apply { textSize = 9f; isAntiAlias = true }
        val small = Paint().apply { textSize = 7.5f; isAntiAlias = true; color = 0xFF555555.toInt() }
        val line = Paint().apply { color = 0xFFCCCCCC.toInt(); strokeWidth = 0.5f }
        // what, bought, from, ends, price
        val cols = floatArrayOf(m, m + 190, m + 265, m + 365, m + 445)
        val prefs = WarrantyPrefs(context)
        var pageNo = 0
        var page: PdfDocument.Page? = null
        var y = 0f
        fun fit(s: String, p: Paint, width: Float): String {
            if (p.measureText(s) <= width) return s
            var t = s
            while (t.isNotEmpty() && p.measureText("$t…") > width) t = t.dropLast(1)
            return "$t…"
        }
        fun newPage() {
            page?.let { doc.finishPage(it) }
            pageNo++
            page = doc.startPage(PdfDocument.PageInfo.Builder(w, h, pageNo).create())
            val c = page!!.canvas
            y = m + 10
            if (pageNo == 1) {
                c.drawText(context.getString(R.string.wr_pdf_title), m, y, title)
                y += 16
                c.drawText(context.getString(R.string.wr_pdf_made, Words.date(Dates.today()), list.size), m, y, small)
                y += 22
            }
            listOf(R.string.wr_pdf_what, R.string.wr_pdf_bought, R.string.wr_pdf_from, R.string.wr_pdf_ends, R.string.wr_pdf_price).forEachIndexed { i, s ->
                c.drawText(context.getString(s), cols[i], y, head)
            }
            y += 6
            c.drawLine(m, y, w - m, y, line)
            y += 12
        }
        newPage()
        for (x in list) {
            if (y > h - m - 30) newPage()
            val c = page!!.canvas
            c.drawText(fit(x.name, body, 182f), cols[0], y, body)
            c.drawText(x.purchaseDate.let { Dates.parse(it)?.let(Words::date) ?: "" }, cols[1], y, body)
            c.drawText(fit(x.vendor, body, 95f), cols[2], y, body)
            c.drawText(if (x.lifetime) context.getString(R.string.wr_lifetime) else x.expires()?.let(Words::date) ?: "", cols[3], y, body)
            c.drawText(x.price?.let { Money.format(it, x.currency.ifEmpty { prefs.currency }) } ?: "", cols[4], y, body)
            val extra = listOfNotNull(
                listOf(x.brand, x.model).filter { it.isNotEmpty() }.joinToString(" ").ifEmpty { null },
                x.serials.takeIf { it.isNotEmpty() }?.let { context.getString(R.string.wr_pdf_serial, it.joinToString(", ")) },
                x.owner.takeIf { it.isNotEmpty() },
            ).joinToString(" · ")
            if (extra.isNotEmpty()) {
                y += 10
                c.drawText(fit(extra, small, w - 2 * m), cols[0], y, small)
            }
            y += 6
            c.drawLine(m, y, w - m, y, line)
            y += 12
        }
        page?.let { doc.finishPage(it) }
        try {
            doc.writeTo(out)
        } finally {
            doc.close()
        }
    }
}
