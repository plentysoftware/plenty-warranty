package org.plentysoftware.warranty

import org.json.JSONArray
import org.json.JSONObject
import java.time.LocalDate
import java.time.format.DateTimeParseException
import java.time.temporal.ChronoUnit
import java.util.UUID

fun newId(): String = UUID.randomUUID().toString()

/** A file kept with a warranty or a claim: a receipt, a photo of the thing, its manual, anything else. */
data class Attachment(
    val id: String = newId(),
    val name: String,
    /** [RECEIPT], [PHOTO], [MANUAL] or [OTHER]. */
    val kind: String = RECEIPT,
    val mime: String = "application/octet-stream",
    val size: Long = 0,
    /** The file's name in the app's attachments folder ("" while it's only on the server). */
    val file: String = "",
    /** The file on Plenty Connect (its SHA-256, base64url), once it's been sent or came from there. */
    val hash: String = "",
) {
    val isImage get() = mime.startsWith("image/")
    val isPdf get() = mime == "application/pdf"

    fun toJson(local: Boolean = true): JSONObject = JSONObject()
        .put("id", id).put("name", name).put("kind", kind).put("mime", mime).put("size", size)
        .apply {
            if (local) put("file", file)
            if (hash.isNotEmpty()) put("hash", hash)
        }

    companion object {
        const val RECEIPT = "receipt"
        const val PHOTO = "photo"
        const val MANUAL = "manual"
        const val OTHER = "other"
        val KINDS = listOf(RECEIPT, PHOTO, MANUAL, OTHER)

        fun fromJson(o: JSONObject) = Attachment(
            id = o.optString("id").ifEmpty { newId() },
            name = o.optString("name").take(200).ifEmpty { "File" },
            kind = o.optString("kind").takeIf { it in KINDS } ?: OTHER,
            mime = o.optString("mime").ifEmpty { "application/octet-stream" }.take(100),
            size = o.optLong("size", 0).coerceAtLeast(0),
            file = Files.safeName(o.optString("file")),
            hash = o.optString("hash").takeIf { it.matches(HASH) }.orEmpty(),
        )

        val HASH = Regex("[A-Za-z0-9_-]{43}")
    }
}

/** A claim made on a warranty: when, how it's going, the reference, what happened in the end. */
data class Claim(
    val id: String = newId(),
    val date: String = Dates.today().toString(),
    val status: String = SUBMITTED,
    val number: String = "",
    val description: String = "",
    val resolution: String = "",
    val resolvedDate: String = "",
    val files: List<Attachment> = emptyList(),
    val updated: Long = System.currentTimeMillis(),
) {
    val isOpen get() = status == SUBMITTED || status == IN_PROGRESS

    fun toJson(local: Boolean = true): JSONObject = JSONObject()
        .put("id", id).put("date", date).put("status", status).put("number", number).put("description", description)
        .put("resolution", resolution).put("resolvedDate", resolvedDate).put("updated", updated)
        .put("files", JSONArray(files.map { it.toJson(local) }))

    companion object {
        // the same as Warracker's, so claims move across unchanged
        const val SUBMITTED = "Submitted"
        const val IN_PROGRESS = "In Progress"
        const val APPROVED = "Approved"
        const val DENIED = "Denied"
        const val RESOLVED = "Resolved"
        const val CANCELLED = "Cancelled"
        val STATUSES = listOf(SUBMITTED, IN_PROGRESS, APPROVED, DENIED, RESOLVED, CANCELLED)

        fun status(s: String?): String = STATUSES.firstOrNull { it.equals(s?.trim(), ignoreCase = true) } ?: when (s?.trim()?.lowercase()) {
            "open", "new" -> SUBMITTED
            "inprogress", "in_progress", "pending" -> IN_PROGRESS
            "closed", "done", "fixed", "replaced", "refunded" -> RESOLVED
            "rejected" -> DENIED
            "canceled" -> CANCELLED
            else -> SUBMITTED
        }

        fun fromJson(o: JSONObject) = Claim(
            id = o.optString("id").ifEmpty { newId() },
            date = Dates.parse(o.optString("date"))?.toString() ?: Dates.today().toString(),
            status = status(o.optString("status")),
            number = o.optString("number").take(200),
            description = o.optString("description").take(20_000),
            resolution = o.optString("resolution").take(20_000),
            resolvedDate = Dates.parse(o.optString("resolvedDate"))?.toString().orEmpty(),
            files = o.optJSONArray("files").objects().map(Attachment::fromJson),
            updated = o.optLong("updated", System.currentTimeMillis()),
        )
    }
}

/**
 * One warranty: the thing, where and when it was bought, how long it's covered (or for life), its files and claims.
 * The sync fields say where it lives: [remote] is its id on Plenty Connect, [owner] whose it is ("" for yours).
 */
data class Warranty(
    val id: String = newId(),
    val name: String = "",
    val brand: String = "",
    val model: String = "",
    val serials: List<String> = emptyList(),
    val category: String = "",
    val tags: List<String> = emptyList(),
    /** Where it was bought (Warracker's "vendor"). */
    val vendor: String = "",
    /** Manufacturer, Extended, Store, Insurance... free words; Warracker's "warranty type". */
    val type: String = "",
    val purchaseDate: String = "",
    val price: Double? = null,
    val currency: String = "",
    val lifetime: Boolean = false,
    val years: Int = 0,
    val months: Int = 0,
    val days: Int = 0,
    /** An end date typed in by hand: wins over the length. */
    val expiresOn: String = "",
    val url: String = "",
    val notes: String = "",
    val archived: Boolean = false,
    /** Days before the end to be reminded; null: the usual ones (Notification settings). */
    val remind: List<Int>? = null,
    /** The file shown as its picture (an attachment's id), or "" for the first photo. */
    val cover: String = "",
    val files: List<Attachment> = emptyList(),
    val claims: List<Claim> = emptyList(),
    val created: Long = System.currentTimeMillis(),
    val updated: Long = System.currentTimeMillis(),
    // ---- where it lives
    val remote: String = "",
    val rev: Long = 0,
    val dirty: Boolean = false,
    /** "" for yours; otherwise whose it is, in words ("Sarah", "Household"). */
    val owner: String = "",
    val ownerId: String = "",
    val share: String = "private",
    val viewOnly: Boolean = false,
    /** Kept on this phone only: never sent to Plenty Connect. */
    val phoneOnly: Boolean = false,
) {
    val isMine get() = owner.isEmpty()
    val isHousehold get() = share.startsWith("household")

    /** When it ends, or null (for life, or no purchase date to count from). */
    fun expires(): LocalDate? {
        if (lifetime) return null
        Dates.parse(expiresOn)?.let { return it }
        val bought = Dates.parse(purchaseDate) ?: return null
        if (years == 0 && months == 0 && days == 0) return null
        return bought.plusYears(years.toLong()).plusMonths(months.toLong()).plusDays(days.toLong())
    }

    /** Days until it ends (0 on the last day, negative after), or null. */
    fun daysLeft(today: LocalDate = Dates.today()): Long? = expires()?.let { ChronoUnit.DAYS.between(today, it) }

    fun status(today: LocalDate = Dates.today(), soonDays: Int = 30): Status = when {
        lifetime -> Status.LIFETIME
        else -> when (val d = daysLeft(today)) {
            null -> Status.NO_DATE
            else -> if (d < 0) Status.EXPIRED else if (d <= soonDays) Status.SOON else Status.ACTIVE
        }
    }

    val openClaims get() = claims.count { it.isOpen }

    fun photo(): Attachment? = files.firstOrNull { it.id == cover && it.isImage } ?: files.firstOrNull { it.kind == Attachment.PHOTO && it.isImage }

    /** Everything a search looks through. */
    fun matches(q: String): Boolean {
        if (q.isBlank()) return true
        val words = q.lowercase().split(Regex("\\s+")).filter { it.isNotEmpty() }
        val hay = listOf(name, brand, model, category, vendor, type, notes, owner, url).plus(serials).plus(tags).plus(files.map { it.name })
            .plus(claims.flatMap { listOf(it.number, it.description) }).joinToString("\n").lowercase()
        return words.all { hay.contains(it) }
    }

    /** What's kept on this phone, everything included. */
    fun toJson(): JSONObject = data(local = true)
        .put("id", id).put("remote", remote).put("rev", rev).put("dirty", dirty).put("owner", owner).put("ownerId", ownerId)
        .put("share", share).put("viewOnly", viewOnly).put("phoneOnly", phoneOnly)

    /** What goes to Plenty Connect, a backup file or another phone: the warranty itself, not how this phone keeps it. */
    fun data(local: Boolean = false): JSONObject = JSONObject()
        .put("kind", "warranty")
        .put("name", name).put("brand", brand).put("model", model).put("serials", JSONArray(serials)).put("category", category)
        .put("tags", JSONArray(tags)).put("vendor", vendor).put("type", type).put("purchaseDate", purchaseDate)
        // no price, or the usual reminders: sent as null, so the server (which keeps fields an app leaves out) clears it
        .put("price", price ?: JSONObject.NULL)
        .put("currency", currency).put("lifetime", lifetime).put("years", years).put("months", months).put("days", days)
        .put("expiresOn", expiresOn).put("url", url).put("notes", notes).put("archived", archived)
        .put("remind", remind?.let { JSONArray(it) } ?: JSONObject.NULL)
        .put("cover", cover)
        .put("files", JSONArray(files.map { it.toJson(local) }))
        .put("claims", JSONArray(claims.map { it.toJson(local) }))
        .put("created", created).put("updated", updated)
        // for the server's web page and its downloads: the end date worked out
        .put("expires", expires()?.toString() ?: if (lifetime) "lifetime" else "")

    companion object {
        /** A warranty from its JSON (this phone's, a backup's or the server's), every field checked and kept to size. */
        fun fromJson(o: JSONObject): Warranty {
            fun str(k: String, max: Int = 500) = o.optString(k).let { if (it == "null") "" else it }.trim().take(max)
            fun list(k: String, max: Int) = o.optJSONArray(k)?.let { a -> (0 until minOf(a.length(), max)).map { a.optString(it).trim().take(200) }.filter { it.isNotEmpty() } }.orEmpty()
            return Warranty(
                id = str("id", 100).ifEmpty { newId() },
                name = str("name", 300),
                brand = str("brand", 200),
                model = str("model", 200),
                serials = list("serials", 50),
                category = str("category", 100),
                tags = list("tags", 50),
                vendor = str("vendor", 200),
                type = str("type", 100),
                purchaseDate = Dates.parse(str("purchaseDate"))?.toString().orEmpty(),
                price = if (o.has("price") && !o.isNull("price")) o.optDouble("price").takeIf { !it.isNaN() && it >= 0 && it < 1e12 } else null,
                currency = Money.code(str("currency", 10)),
                lifetime = o.optBoolean("lifetime"),
                years = o.optInt("years").coerceIn(0, 100),
                months = o.optInt("months").coerceIn(0, 1200),
                days = o.optInt("days").coerceIn(0, 36500),
                expiresOn = Dates.parse(str("expiresOn"))?.toString().orEmpty(),
                url = str("url", 2000).takeIf { it.isEmpty() || it.startsWith("https://") || it.startsWith("http://") }.orEmpty(),
                notes = str("notes", 50_000),
                archived = o.optBoolean("archived"),
                remind = o.optJSONArray("remind")?.let { a -> Reminders.clean((0 until a.length()).map { a.optInt(it, -1) }) },
                cover = str("cover", 100),
                files = o.optJSONArray("files").objects().take(200).map(Attachment::fromJson),
                claims = o.optJSONArray("claims").objects().take(200).map(Claim::fromJson),
                created = o.optLong("created", System.currentTimeMillis()),
                updated = o.optLong("updated", System.currentTimeMillis()),
                remote = str("remote", 200),
                rev = o.optLong("rev", 0),
                dirty = o.optBoolean("dirty"),
                owner = str("owner", 100),
                ownerId = str("ownerId", 100),
                share = str("share", 2000).ifEmpty { "private" },
                viewOnly = o.optBoolean("viewOnly"),
                phoneOnly = o.optBoolean("phoneOnly"),
            )
        }
    }
}

enum class Status { ACTIVE, SOON, EXPIRED, LIFETIME, NO_DATE }

fun JSONArray?.objects(): List<JSONObject> = if (this == null) emptyList() else (0 until length()).mapNotNull { optJSONObject(it) }

/** Dates as the app keeps them (2026-03-01), and the many ways people and other apps write them. */
object Dates {
    var clock: () -> LocalDate = { LocalDate.now() }
    fun today(): LocalDate = clock()

    /** "Day first" (01/03/2026 is 1 March, as in Australia) unless the phone's region writes the month first. */
    var monthFirst = false

    private val MONTHS = listOf("jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec")

    fun parse(s: String?): LocalDate? {
        val t = s?.trim().orEmpty()
        if (t.isEmpty() || t.equals("null", true)) return null
        // 2026-03-01, or 2026-03-01T10:00:00Z
        Regex("""^(\d{4})-(\d{1,2})-(\d{1,2})""").find(t)?.let { m ->
            return of(m.groupValues[1].toInt(), m.groupValues[2].toInt(), m.groupValues[3].toInt())
        }
        // 2026/03/01
        Regex("""^(\d{4})[/.](\d{1,2})[/.](\d{1,2})$""").find(t)?.let { m ->
            return of(m.groupValues[1].toInt(), m.groupValues[2].toInt(), m.groupValues[3].toInt())
        }
        // 01/03/2026, 1.3.26, 03-01-2026
        Regex("""^(\d{1,2})[/.\-](\d{1,2})[/.\-](\d{2,4})$""").find(t)?.let { m ->
            var a = m.groupValues[1].toInt()
            var b = m.groupValues[2].toInt()
            val y = year(m.groupValues[3])
            // one of them can only be a day
            if (a > 12 && b <= 12) return of(y, b, a)
            if (b > 12 && a <= 12) return of(y, a, b)
            if (monthFirst) a = b.also { b = a }
            return of(y, b, a)
        }
        // 1 March 2026, 1 Mar 26, March 1, 2026
        Regex("""^(\d{1,2})\s+([A-Za-z]{3,})\.?,?\s+(\d{2,4})$""").find(t)?.let { m ->
            val mo = month(m.groupValues[2]) ?: return null
            return of(year(m.groupValues[3]), mo, m.groupValues[1].toInt())
        }
        Regex("""^([A-Za-z]{3,})\.?\s+(\d{1,2}),?\s+(\d{2,4})$""").find(t)?.let { m ->
            val mo = month(m.groupValues[1]) ?: return null
            return of(year(m.groupValues[3]), mo, m.groupValues[2].toInt())
        }
        return try {
            LocalDate.parse(t)
        } catch (_: DateTimeParseException) {
            null
        }
    }

    private fun month(w: String): Int? = MONTHS.indexOf(w.take(3).lowercase()).takeIf { it >= 0 }?.plus(1)
    private fun year(s: String): Int = s.toInt().let { if (s.length <= 2) 2000 + it else it }
    private fun of(y: Int, m: Int, d: Int): LocalDate? = try {
        if (y !in 1900..2200) null else LocalDate.of(y, m, d)
    } catch (_: Exception) {
        null
    }
}

/** Money: currency codes and amounts as people type them. */
object Money {
    fun code(s: String?): String = s?.trim()?.uppercase()?.takeIf { it.matches(Regex("[A-Z]{3}")) }.orEmpty()

    /** "$1,299.00", "1299", "1.299,00 €" → 1299.0. */
    fun parse(s: String?): Double? {
        var t = s?.trim().orEmpty().replace(Regex("[^0-9.,\\-]"), "")
        if (t.isEmpty()) return null
        val lastComma = t.lastIndexOf(',')
        val lastDot = t.lastIndexOf('.')
        t = when {
            lastComma > lastDot && t.length - lastComma - 1 in 1..2 -> t.replace(".", "").replace(',', '.')
            else -> t.replace(",", "")
        }
        return t.toDoubleOrNull()?.takeIf { it >= 0 && it < 1e12 }
    }

    fun format(amount: Double, currency: String): String {
        val f = java.text.NumberFormat.getCurrencyInstance()
        try {
            if (currency.isNotEmpty()) f.currency = java.util.Currency.getInstance(currency)
        } catch (_: Exception) {
        }
        return f.format(amount)
    }
}

/** Names safe to keep as files: no folders, nothing odd. */
object Files {
    fun safeName(s: String?): String = s.orEmpty().substringAfterLast('/').substringAfterLast('\\')
        .replace(Regex("[^A-Za-z0-9._ -]"), "_").trim().trimStart('.').take(120)

    fun ext(mime: String, name: String): String {
        val fromName = name.substringAfterLast('.', "").lowercase().takeIf { it.length in 1..5 && it.all(Char::isLetterOrDigit) }
        return fromName ?: when (mime) {
            "image/jpeg" -> "jpg"
            "image/png" -> "png"
            "image/webp" -> "webp"
            "image/heic" -> "heic"
            "application/pdf" -> "pdf"
            "text/plain" -> "txt"
            else -> "bin"
        }
    }

    fun mimeOf(name: String): String = when (name.substringAfterLast('.', "").lowercase()) {
        "jpg", "jpeg" -> "image/jpeg"
        "png" -> "image/png"
        "webp" -> "image/webp"
        "heic" -> "image/heic"
        "gif" -> "image/gif"
        "pdf" -> "application/pdf"
        "txt" -> "text/plain"
        "doc" -> "application/msword"
        "docx" -> "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        else -> "application/octet-stream"
    }
}
