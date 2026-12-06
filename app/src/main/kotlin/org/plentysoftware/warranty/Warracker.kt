package org.plentysoftware.warranty

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.PlentyNet
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder

/**
 * Bringing everything across from a Warracker server: signs in with your Warracker name and password (used once, never
 * kept), reads every warranty (archived ones too) with its claims, and downloads each one's files (receipt, manual,
 * photo, other document, and each claim's documents). Nothing on the Warracker server is changed.
 */
class Warracker(base: String, private val notReached: String, private val signInRefused: String) {
    private val base = base.trim().trimEnd('/').let { if (it.startsWith("http://") || it.startsWith("https://")) it else "https://$it" }
    private var token: String? = null

    init {
        // https, or plain http only to an address on your own network (a name is looked up: every address it has must
        // be at home). Made away from the screen (bringAcross), so the lookup is fine here.
        if (!PlentyNet.safeToConnect(this.base)) throw IllegalArgumentException(notReached)
    }

    class Failed(message: String) : Exception(message)

    private fun open(path: String, method: String = "GET", body: JSONObject? = null): HttpURLConnection {
        val c = URL(base + path).openConnection() as HttpURLConnection
        c.requestMethod = method
        c.connectTimeout = 15_000
        c.readTimeout = 60_000
        c.instanceFollowRedirects = false
        c.setRequestProperty("Accept", "application/json")
        token?.let { c.setRequestProperty("Authorization", "Bearer $it") }
        if (body != null) {
            c.doOutput = true
            c.setRequestProperty("Content-Type", "application/json")
            c.outputStream.use { it.write(body.toString().toByteArray()) }
        }
        return c
    }

    private fun json(path: String, method: String = "GET", body: JSONObject? = null): Any? {
        val c = open(path, method, body)
        try {
            val code = c.responseCode
            val text = (if (code in 200..299) c.inputStream else c.errorStream)?.use { it.readUpTo(32L * 1024 * 1024) }?.toString(Charsets.UTF_8).orEmpty()
            if (code == 401 || code == 403) throw Failed(
                try {
                    JSONObject(text).optString("message")
                } catch (_: Exception) {
                    ""
                }.ifEmpty { signInRefused }
            )
            if (code !in 200..299) return null
            val t = text.trim()
            return if (t.startsWith("[")) JSONArray(t) else if (t.startsWith("{")) JSONObject(t) else null
        } finally {
            c.disconnect()
        }
    }

    /** Signs in. Throws [Failed] with Warracker's own words when the name or password is wrong. */
    fun signIn(user: String, password: String) {
        val answer: Any? = try {
            json("/api/auth/login", "POST", JSONObject().put("username", user).put("password", password))
        } catch (e: Failed) {
            throw e
        } catch (e: Exception) {
            throw Failed(notReached)
        }
        val o = answer as? JSONObject ?: throw Failed(notReached)
        token = o.optString("token").takeIf { it.isNotEmpty() } ?: throw Failed(o.optString("message").ifEmpty { notReached })
    }

    /** Every warranty, archived ones too, each with its claims. */
    fun warranties(): List<JSONObject> {
        val all = LinkedHashMap<Int, JSONObject>()
        (json("/api/warranties?include_archived=true") as? JSONArray).objects().forEach { all[it.optInt("id")] = it }
        // older Warracker lists the archived ones on their own
        (json("/api/warranties/archived") as? JSONArray).objects().forEach { if (it.optInt("id") !in all) all[it.optInt("id")] = it.put("is_archived", true) }
        for ((id, w) in all) {
            val claims = try {
                json("/api/warranties/$id/claims") as? JSONArray
            } catch (_: Exception) {
                null
            }
            if (claims != null) w.put("claims", claims)
        }
        return all.values.toList()
    }

    /** One of its files, into [dest]. False when it can't be had (gone, or kept in Paperless-ngx). */
    fun download(path: String, dest: File): Boolean {
        val p = path.removePrefix("/").removePrefix("uploads/")
        if (p.isEmpty() || p.contains("..")) return false
        val c = open("/api/secure-file/" + p.split('/').joinToString("/") { URLEncoder.encode(it, "UTF-8").replace("+", "%20") })
        try {
            if (c.responseCode !in 200..299) return false
            c.inputStream.use { input ->
                dest.outputStream().use { out -> LimitedStream(input, WarrantyStore.MAX_FILE).copyTo(out) }
            }
            return true
        } catch (_: Exception) {
            dest.delete()
            return false
        } finally {
            c.disconnect()
        }
    }

    fun signOut() {
        try {
            json("/api/auth/logout", "POST", JSONObject())
        } catch (_: Exception) {
        }
        token = null
    }

    companion object {
        /** A file of Warracker's, marked so the importer knows to download it. */
        const val REMOTE = "warracker:"

        /** Warracker's warranty as one of ours (its files still on Warracker: [REMOTE] + their path). */
        fun map(o: JSONObject, currency: String): Warranty {
            fun s(k: String) = o.optString(k).let { if (it == "null") "" else it.trim() }
            val years = o.optInt("warranty_duration_years", 0)
            val months = o.optInt("warranty_duration_months", 0)
            val days = o.optInt("warranty_duration_days", 0)
            val noLength = years == 0 && months == 0 && days == 0
            val files = ArrayList<Attachment>()
            fun file(k: String, kind: String) {
                val p = s(k)
                if (p.isEmpty()) return
                val name = p.substringAfterLast('/')
                files.add(Attachment(name = name, kind = kind, mime = Files.mimeOf(name), file = REMOTE + p))
            }
            file("invoice_path", Attachment.RECEIPT)
            file("product_photo_path", Attachment.PHOTO)
            file("manual_path", Attachment.MANUAL)
            file("other_document_path", Attachment.OTHER)
            // documents kept as links, and ones in Paperless-ngx, are noted (Paperless-ngx is coming later)
            val links = listOf("invoice_url" to "Invoice", "manual_url" to "Manual", "other_document_url" to "Other document")
                .mapNotNull { (k, label) -> s(k).takeIf { it.startsWith("http") }?.let { "$label: $it" } }
            val paperless = listOf("paperless_invoice_id", "paperless_manual_id", "paperless_photo_id", "paperless_other_id").count { o.optInt(it, 0) > 0 }
            val notes = listOfNotNull(
                s("notes").ifEmpty { null },
                links.takeIf { it.isNotEmpty() }?.joinToString("\n"),
                if (paperless > 0) "$paperless document(s) kept in Paperless-ngx (not brought across)." else null,
            ).joinToString("\n\n")
            val claims = o.optJSONArray("claims").objects().map { c ->
                Claim(
                    date = Dates.parse(c.optString("claim_date"))?.toString() ?: Dates.today().toString(),
                    status = Claim.status(c.optString("status")),
                    number = c.optString("claim_number").let { if (it == "null") "" else it },
                    description = c.optString("description").let { if (it == "null") "" else it },
                    resolution = c.optString("resolution").let { if (it == "null") "" else it },
                    resolvedDate = Dates.parse(c.optString("resolution_date"))?.toString().orEmpty(),
                    files = c.optJSONArray("documents").objects().mapNotNull { d ->
                        val p = d.optString("file_path").let { if (it == "null") "" else it }
                        if (p.isEmpty()) null else {
                            val name = d.optString("original_filename").let { if (it == "null" || it.isEmpty()) p.substringAfterLast('/') else it }
                            Attachment(name = name, kind = Attachment.OTHER, mime = Files.mimeOf(name), file = REMOTE + p)
                        }
                    },
                )
            }
            val tags = o.optJSONArray("tags")?.let { a ->
                (0 until a.length()).mapNotNull { i -> (a.opt(i) as? JSONObject)?.optString("name") ?: a.optString(i) }.filter { it.isNotBlank() }
            }.orEmpty()
            val serials = o.optJSONArray("serial_numbers")?.let { a -> (0 until a.length()).map { a.optString(it).trim() }.filter { it.isNotEmpty() } }.orEmpty()
            return Warranty(
                name = s("product_name").ifEmpty { "Warranty" },
                purchaseDate = Dates.parse(s("purchase_date"))?.toString().orEmpty(),
                lifetime = o.optBoolean("is_lifetime"),
                years = years.coerceIn(0, 100), months = months.coerceIn(0, 1200), days = days.coerceIn(0, 36500),
                expiresOn = if (noLength) Dates.parse(s("expiration_date"))?.toString().orEmpty() else "",
                price = if (o.isNull("purchase_price")) null else o.optDouble("purchase_price").takeIf { !it.isNaN() && it >= 0 },
                currency = Money.code(s("currency")).ifEmpty { currency },
                serials = serials, tags = tags,
                url = s("product_url").takeIf { it.startsWith("http") }.orEmpty(),
                vendor = s("vendor"), type = s("warranty_type"), model = s("model_number"),
                notes = notes,
                archived = o.optBoolean("is_archived") || s("archived_at").isNotEmpty(),
                files = files, claims = claims,
                cover = files.firstOrNull { it.kind == Attachment.PHOTO }?.id.orEmpty(),
            )
        }

        /**
         * The whole move: sign in, read, download the files, add the warranties (ones already here are skipped).
         * [progress] gets how far it is. Returns how many were added.
         */
        fun bringAcross(context: Context, url: String, user: String, password: String, progress: (Int, Int) -> Unit): Int {
            val w = Warracker(url, context.getString(R.string.wr_warracker_unreachable), context.getString(R.string.wr_warracker_refused))
            w.signIn(user, password)
            try {
                val list = w.warranties()
                val currency = WarrantyPrefs(context).currency
                val tmp = File(context.cacheDir, "warracker-" + System.nanoTime()).apply { mkdirs() }
                try {
                    var done = 0
                    val mapped = list.map { map(it, currency) }
                    val got = HashMap<String, File>()
                    for (x in mapped) {
                        progress(done++, mapped.size)
                        for (a in x.files + x.claims.flatMap { it.files }) {
                            val p = a.file.removePrefix(REMOTE)
                            if (p in got) continue
                            val f = File(tmp, "f" + got.size)
                            if (w.download(p, f)) got[p] = f
                        }
                    }
                    progress(mapped.size, mapped.size)
                    return Importer.add(context, mapped) { key -> got[key.removePrefix(REMOTE)] }
                } finally {
                    tmp.deleteRecursively()
                }
            } finally {
                w.signOut()
            }
        }
    }
}
