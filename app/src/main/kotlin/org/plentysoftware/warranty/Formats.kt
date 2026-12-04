package org.plentysoftware.warranty

import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.io.OutputStream
import java.util.zip.ZipEntry
import java.util.zip.ZipInputStream
import java.util.zip.ZipOutputStream

/** Spreadsheet rows: read any CSV (commas, semicolons or tabs; quotes; line breaks inside quotes) and write one. */
object Csv {
    fun read(text: String): List<List<String>> {
        val t = text.removePrefix("﻿")
        val firstLine = t.lineSequence().firstOrNull().orEmpty()
        val sep = listOf(',', ';', '\t').maxByOrNull { c -> firstLine.count { it == c } } ?: ','
        val rows = ArrayList<List<String>>()
        var row = ArrayList<String>()
        val cell = StringBuilder()
        var quoted = false
        var i = 0
        while (i < t.length) {
            val c = t[i]
            if (quoted) {
                if (c == '"') {
                    if (i + 1 < t.length && t[i + 1] == '"') {
                        cell.append('"'); i++
                    } else quoted = false
                } else cell.append(c)
            } else when (c) {
                '"' -> quoted = true
                sep -> { row.add(cell.toString()); cell.setLength(0) }
                '\r' -> {}
                '\n' -> {
                    row.add(cell.toString()); cell.setLength(0)
                    if (row.any { it.isNotBlank() }) rows.add(row)
                    row = ArrayList()
                }
                else -> cell.append(c)
            }
            i++
        }
        row.add(cell.toString())
        if (row.any { it.isNotBlank() }) rows.add(row)
        return rows
    }

    fun cell(s: String): String {
        // a cell starting like a formula is kept as words (so a spreadsheet never runs it)
        val v = if (s.isNotEmpty() && s[0] in "=+-@\t\r" && s.toDoubleOrNull() == null) "'$s" else s
        return if (v.any { it == ',' || it == '"' || it == '\n' || it == '\r' }) "\"" + v.replace("\"", "\"\"") + "\"" else v
    }

    fun write(rows: List<List<String>>): String = rows.joinToString("\r\n") { r -> r.joinToString(",") { cell(it) } } + "\r\n"
}

/**
 * Warracker's spreadsheet, so warranties move both ways: Warracker reads what this writes (its Import), and this reads
 * Warracker's Export. Its columns are kept as they are; Plenty Warranty's own extras are added at the end (Warracker
 * skips columns it doesn't know).
 */
object WarrackerCsv {
    val COLUMNS = listOf(
        "ProductName", "PurchaseDate", "WarrantyDurationYears", "WarrantyDurationMonths", "WarrantyDurationDays",
        "ExpirationDate", "IsLifetime", "PurchasePrice", "SerialNumber", "ProductURL", "Vendor", "Tags", "Notes",
        "Currency", "ModelNumber", "WarrantyType",
    )
    val EXTRA = listOf("Brand", "Category", "Archived", "Claims")

    /** A list in one cell: commas between, or JSON when one of them has a comma in it (as Warracker writes them). */
    fun listCell(items: List<String>): String = if (items.any { it.contains(',') }) JSONArray(items).toString() else items.joinToString(",")

    fun parseList(s: String): List<String> {
        val t = s.trim()
        if (t.startsWith("[")) try {
            val a = JSONArray(t)
            return (0 until a.length()).map { a.optString(it).trim() }.filter { it.isNotEmpty() }
        } catch (_: Exception) {
        }
        return t.split(',').map { it.trim() }.filter { it.isNotEmpty() }
    }

    fun write(list: List<Warranty>): String {
        val rows = ArrayList<List<String>>()
        rows.add(COLUMNS + EXTRA)
        for (w in list) {
            rows.add(listOf(
                w.name, w.purchaseDate,
                if (w.lifetime) "" else w.years.toString(), if (w.lifetime) "" else w.months.toString(), if (w.lifetime) "" else w.days.toString(),
                w.expires()?.toString().orEmpty(), if (w.lifetime) "TRUE" else "FALSE",
                w.price?.let { "%.2f".format(java.util.Locale.US, it) }.orEmpty(),
                listCell(w.serials), w.url, w.vendor, listCell(w.tags), w.notes, w.currency, w.model, w.type,
                w.brand, w.category, if (w.archived) "TRUE" else "FALSE",
                JSONArray(w.claims.map { it.toJson(local = false).apply { remove("files"); remove("updated") } }).toString().takeIf { w.claims.isNotEmpty() }.orEmpty(),
            ))
        }
        return Csv.write(rows)
    }
}

/**
 * Any spreadsheet of warranties: Warracker's, or one made by hand or by another app. Columns are matched by their
 * names (many ways of saying each), so the order doesn't matter.
 */
object SheetImport {
    private val NAMES = mapOf(
        "name" to listOf("productname", "product", "name", "item", "itemname", "title", "description", "thing"),
        "purchase" to listOf("purchasedate", "datepurchased", "purchased", "bought", "dateofpurchase", "date", "boughton", "purchaseddate"),
        "years" to listOf("warrantydurationyears", "years", "warrantyyears", "durationyears"),
        "months" to listOf("warrantydurationmonths", "months", "warrantymonths", "durationmonths", "warrantylength", "warrantyperiod", "warranty", "duration", "length"),
        "days" to listOf("warrantydurationdays", "days", "warrantydays", "durationdays"),
        "expires" to listOf("expirationdate", "expirydate", "expires", "expiry", "expiration", "warrantyexpires", "warrantyends", "enddate", "ends", "warrantyend", "validuntil"),
        "lifetime" to listOf("islifetime", "lifetime", "lifetimewarranty"),
        "price" to listOf("purchaseprice", "price", "cost", "amount", "paid", "value"),
        "serials" to listOf("serialnumber", "serialnumbers", "serial", "serialno", "sn", "serials"),
        "url" to listOf("producturl", "url", "link", "website"),
        "vendor" to listOf("vendor", "store", "retailer", "shop", "seller", "boughtfrom", "purchasedfrom", "merchant", "where"),
        "tags" to listOf("tags", "labels"),
        "notes" to listOf("notes", "note", "comments", "comment", "memo"),
        "currency" to listOf("currency", "currencycode"),
        "model" to listOf("modelnumber", "model", "modelno", "partnumber", "sku"),
        "type" to listOf("warrantytype", "type", "coverage", "covertype"),
        "brand" to listOf("brand", "manufacturer", "make", "maker"),
        "category" to listOf("category", "room", "group", "kind"),
        "archived" to listOf("archived", "isarchived"),
        "claims" to listOf("claims"),
    )

    private fun key(h: String) = h.lowercase().replace(Regex("[^a-z]"), "")

    class Result(val warranties: List<Warranty>, val skipped: Int)

    /** Reads the rows; [currency] for rows that don't say. Throws with plain words when it isn't a warranty list. */
    fun read(text: String, currency: String, notASheet: String): Result {
        val rows = Csv.read(text)
        if (rows.size < 2) throw IllegalArgumentException(notASheet)
        val head = rows[0].map(::key)
        val col = HashMap<String, Int>()
        // exact names first, then the looser ones, each column used once
        for ((field, names) in NAMES) {
            for (n in names) {
                val i = head.indexOf(n)
                if (i >= 0 && i !in col.values) {
                    col[field] = i; break
                }
            }
        }
        if ("name" !in col) throw IllegalArgumentException(notASheet)
        val out = ArrayList<Warranty>()
        var skipped = 0
        for (r in rows.drop(1).take(10_000)) {
            fun get(f: String) = col[f]?.let { r.getOrNull(it) }?.trim()?.removePrefix("'").orEmpty()
            val name = get("name")
            if (name.isEmpty()) {
                skipped++; continue
            }
            val lifetime = get("lifetime").lowercase() in setOf("true", "yes", "y", "1", "lifetime")
            var years = get("years").toIntOrNull() ?: 0
            var months = 0
            var days = get("days").toIntOrNull() ?: 0
            val m = get("months")
            // "Warranty: 2 years", "24 months", "90 days" in one cell
            if (m.isNotEmpty()) {
                val n = Regex("""(\d+(?:\.\d+)?)""").find(m)?.value?.toDoubleOrNull() ?: 0.0
                when {
                    m.contains("year", true) || m.contains("yr", true) -> years += n.toInt()
                    m.contains("day", true) -> days += n.toInt()
                    m.contains("week", true) -> days += (n * 7).toInt()
                    m.contains("life", true) -> {}
                    else -> months = n.toInt()
                }
            }
            val claims = get("claims").takeIf { it.startsWith("[") }?.let {
                try {
                    JSONArray(it).objects().map(Claim::fromJson)
                } catch (_: Exception) {
                    null
                }
            }.orEmpty()
            out.add(Warranty(
                name = name.take(300),
                purchaseDate = Dates.parse(get("purchase"))?.toString().orEmpty(),
                lifetime = lifetime || m.contains("life", true),
                years = years.coerceIn(0, 100), months = months.coerceIn(0, 1200), days = days.coerceIn(0, 36500),
                expiresOn = if (years == 0 && months == 0 && days == 0) Dates.parse(get("expires"))?.toString().orEmpty() else "",
                price = Money.parse(get("price")),
                currency = Money.code(get("currency")).ifEmpty { currency },
                serials = WarrackerCsv.parseList(get("serials")).take(50),
                url = get("url").takeIf { it.startsWith("https://") || it.startsWith("http://") }.orEmpty(),
                vendor = get("vendor").take(200),
                tags = WarrackerCsv.parseList(get("tags")).take(50),
                notes = get("notes").take(50_000),
                model = get("model").take(200),
                type = get("type").take(100),
                brand = get("brand").take(200),
                category = get("category").take(100),
                archived = get("archived").lowercase() in setOf("true", "yes", "1"),
                claims = claims,
            ))
        }
        return Result(out, skipped)
    }
}

/**
 * Plenty Warranty's own backup: one .zip with warranties.json (everything) and each file in files/. Reading one back
 * adds what isn't here already; nothing here is changed.
 */
object Backup {
    const val JSON = "warranties.json"

    /** Writes the zip; [fileOf] gives each attachment's file on this phone (or null when it's only on the server). */
    fun write(out: OutputStream, list: List<Warranty>, open: (Attachment) -> InputStream?) {
        ZipOutputStream(out).use { zip ->
            zip.putNextEntry(ZipEntry(JSON))
            val o = JSONObject().put("app", "warranty").put("version", 1)
                .put("warranties", JSONArray(list.map { w ->
                    w.data(local = false).put("id", w.id).put("share", w.share).put("phoneOnly", w.phoneOnly)
                        .put("files", JSONArray(w.files.map { it.toJson(false).put("path", path(it)) }))
                        .put("claims", JSONArray(w.claims.map { c -> c.toJson(false).put("files", JSONArray(c.files.map { it.toJson(false).put("path", path(it)) })) }))
                }))
            zip.write(o.toString(2).toByteArray())
            zip.closeEntry()
            val done = HashSet<String>()
            for (a in list.flatMap { w -> w.files + w.claims.flatMap { it.files } }) {
                val p = path(a)
                if (!done.add(p)) continue
                val input = open(a) ?: continue
                input.use {
                    zip.putNextEntry(ZipEntry(p))
                    it.copyTo(zip)
                    zip.closeEntry()
                }
            }
        }
    }

    fun path(a: Attachment) = "files/" + a.id.take(36).replace(Regex("[^A-Za-z0-9-]"), "") + "." + Files.ext(a.mime, a.name)

    /**
     * Reads a backup (the zip, or its warranties.json alone) a piece at a time. Each file in it goes to [keep] (its
     * path in the zip and its bytes, as a stream), never all in memory; files over [maxFile] are left out.
     */
    fun read(input: InputStream, notBackup: String, maxFile: Long = WarrantyStore.MAX_FILE, keep: (String, InputStream) -> Unit): List<Warranty> {
        val b = java.io.BufferedInputStream(input)
        b.mark(4)
        val zip = b.read() == 'P'.code && b.read() == 'K'.code
        b.reset()
        if (!zip) return parse((b.readUpTo(16L * 1024 * 1024) ?: throw IllegalArgumentException(notBackup)).toString(Charsets.UTF_8), notBackup)
        var json: String? = null
        ZipInputStream(b).use { z ->
            var count = 0
            while (true) {
                val e = z.nextEntry ?: break
                if (e.isDirectory || ++count > 50_000) continue
                val name = e.name
                if (name.contains("..") || name.startsWith("/") || name.contains('\\')) continue
                when {
                    name == JSON -> json = (z.readUpTo(64L * 1024 * 1024) ?: throw IllegalArgumentException(notBackup)).toString(Charsets.UTF_8)
                    name.startsWith("files/") && (e.size < 0 || e.size <= maxFile) -> keep(name, LimitedStream(z, maxFile))
                }
            }
        }
        return parse(json ?: throw IllegalArgumentException(notBackup), notBackup)
    }

    fun parse(text: String, notBackup: String): List<Warranty> {
        val o = try {
            JSONObject(text.removePrefix("﻿"))
        } catch (_: Exception) {
            throw IllegalArgumentException(notBackup)
        }
        if (o.optString("app") != "warranty") throw IllegalArgumentException(notBackup)
        return o.optJSONArray("warranties").objects().take(10_000).map { j ->
            val w = Warranty.fromJson(j)
            // the paths inside the zip ride along in the file field until the files are taken in
            fun att(a: JSONObject) = Attachment.fromJson(a).copy(file = a.optString("path"))
            w.copy(
                files = j.optJSONArray("files").objects().map(::att),
                claims = j.optJSONArray("claims").objects().map { c -> Claim.fromJson(c).copy(files = c.optJSONArray("files").objects().map(::att)) },
            )
        }
    }

    /** The same warranty, already here (an earlier import of this file): not added twice. */
    fun same(a: Warranty, b: Warranty): Boolean =
        a.id == b.id || (a.name.trim().equals(b.name.trim(), true) && a.purchaseDate == b.purchaseDate && a.serials.toSet() == b.serials.toSet())
}

/** Reads at most [max] bytes, or null when there's more (so a huge file can't fill the phone). */
fun InputStream.readUpTo(max: Long): ByteArray? {
    val out = ByteArrayOutputStream()
    val buf = ByteArray(64 * 1024)
    var total = 0L
    while (true) {
        val n = read(buf)
        if (n < 0) break
        total += n
        if (total > max) return null
        out.write(buf, 0, n)
    }
    return out.toByteArray()
}

/** Lets at most [max] bytes through; more is an error (a zip entry that says it's small but isn't). */
class LimitedStream(private val inner: InputStream, private val max: Long) : InputStream() {
    private var n = 0L
    override fun read(): Int {
        val c = inner.read()
        if (c >= 0 && ++n > max) throw java.io.IOException("too big")
        return c
    }

    override fun read(b: ByteArray, off: Int, len: Int): Int {
        val r = inner.read(b, off, len)
        if (r > 0) {
            n += r
            if (n > max) throw java.io.IOException("too big")
        }
        return r
    }

    // the zip entry is closed by the zip, not here
    override fun close() {}
}
