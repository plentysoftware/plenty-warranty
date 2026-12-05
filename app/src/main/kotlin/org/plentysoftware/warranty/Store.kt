package org.plentysoftware.warranty

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import android.provider.OpenableColumns
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.bin.PlentyBin
import java.io.File
import java.io.InputStream

/**
 * Every warranty on this phone, kept in one JSON file in the app's private storage, and their files in a folder
 * beside it. Deleted warranties go to the Plenty recycle bin for 30 days (their files stay until the bin lets go).
 */
class WarrantyStore private constructor(private val context: Context) {
    private val file = File(context.filesDir, "warranties.json")
    val folder = File(context.filesDir, "attachments").apply { mkdirs() }
    private var cache: MutableList<Warranty>? = null
    private val listeners = ArrayList<() -> Unit>()

    companion object {
        const val BIN_KIND = "warranty"
        /** One file at most: 50 MB (a long PDF manual fits; a video doesn't). */
        const val MAX_FILE = 50L * 1024 * 1024
        @Volatile
        private var one: WarrantyStore? = null
        fun get(context: Context): WarrantyStore = one ?: synchronized(this) { one ?: WarrantyStore(context.applicationContext).also { one = it } }
    }

    fun onChange(l: () -> Unit) = synchronized(listeners) { listeners.add(l) }
    fun offChange(l: () -> Unit) = synchronized(listeners) { listeners.remove(l) }
    private fun changed() = synchronized(listeners) { listeners.toList() }.forEach { it() }

    @Synchronized
    fun all(): List<Warranty> {
        cache?.let { return it.toList() }
        val list = try {
            if (file.exists()) JSONArray(file.readText()).objects().map(Warranty::fromJson).toMutableList() else ArrayList()
        } catch (_: Exception) {
            // a damaged file is kept aside, never written over
            file.copyTo(File(context.filesDir, "warranties.damaged.${System.currentTimeMillis()}.json"), overwrite = true)
            ArrayList()
        }
        cache = list
        return list.toList()
    }

    fun get(id: String): Warranty? = all().firstOrNull { it.id == id }
    fun byRemote(remote: String): Warranty? = if (remote.isEmpty()) null else all().firstOrNull { it.remote == remote }

    @Synchronized
    private fun write(list: List<Warranty>) {
        val tmp = File(file.parentFile, file.name + ".tmp")
        tmp.writeText(JSONArray(list.map { it.toJson() }).toString())
        if (!tmp.renameTo(file)) {
            file.delete()
            tmp.renameTo(file)
        }
        cache = list.toMutableList()
    }

    /**
     * Saves a warranty (new or changed). [touch]: a change made here, so it's marked changed and goes to the server at
     * the next sync. Sync itself saves with touch off.
     */
    fun save(w: Warranty, touch: Boolean = true) {
        synchronized(this) {
            val list = all().toMutableList()
            val i = list.indexOfFirst { it.id == w.id }
            val out = if (touch) w.copy(updated = System.currentTimeMillis(), dirty = w.remote.isNotEmpty() && !w.viewOnly) else w
            if (i >= 0) list[i] = out else list.add(out)
            write(list)
        }
        changed()
        // changed here: off to the server a few seconds later (sync's own saves don't start another)
        if (touch && !w.phoneOnly) WarrantySync.soon(context)
    }

    fun saveAll(ws: List<Warranty>) {
        synchronized(this) {
            val byId = ws.associateBy { it.id }
            val list = all().map { byId[it.id] ?: it }.toMutableList()
            ws.filter { w -> list.none { it.id == w.id } }.forEach { list.add(it) }
            write(list)
        }
        changed()
    }

    /** Takes it off this phone without the bin (it went from the server, or it's someone else's). */
    fun forget(id: String) {
        synchronized(this) { write(all().filter { it.id != id }) }
        changed()
    }

    /** Deletes it: into the recycle bin, and off the server at the next sync if it was there. */
    fun delete(id: String) {
        val w = get(id) ?: return
        PlentyBin.put(context, BIN_KIND, w.name.ifEmpty { context.getString(R.string.wr_untitled) }, listOf(w.brand, w.model).filter { it.isNotEmpty() }.joinToString(" "), w.toJson().toString())
        if (w.remote.isNotEmpty() && !w.viewOnly) WarrantySync.deleteRemote(context, w.remote)
        forget(id)
    }

    /** Back from the bin: as a new warranty of yours (the server's copy went when it was deleted). */
    fun restore(data: String): Boolean = try {
        val w = Warranty.fromJson(JSONObject(data))
        val back = w.copy(remote = "", rev = 0, dirty = false, owner = "", ownerId = "", viewOnly = false,
            share = if (w.isMine) w.share else "private", id = if (get(w.id) != null) newId() else w.id)
        save(back, touch = false)
        WarrantySync.soon(context)
        true
    } catch (_: Exception) {
        false
    }

    // ------------------------------------------------------------------------------------------------ files

    fun fileOf(a: Attachment): File? = a.file.takeIf { it.isNotEmpty() }?.let { File(folder, it) }?.takeIf { it.exists() }

    /** Copies a file in (from the camera, the file picker, another app) and returns it as an attachment. */
    fun addFile(uri: Uri, kind: String): Attachment {
        val cr = context.contentResolver
        var name = if (uri.scheme == "file") uri.lastPathSegment ?: "File" else "File"
        var size = if (uri.scheme == "file") uri.path?.let { File(it).length() } ?: -1L else -1L
        if (uri.scheme == "file" && !(uri.path ?: "").startsWith(context.cacheDir.path)) throw IllegalArgumentException(context.getString(R.string.wr_file_unreadable))
        if (uri.scheme == "content") try {
            cr.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use { c ->
                if (c.moveToFirst()) {
                    c.getString(0)?.let { name = it }
                    if (!c.isNull(1)) size = c.getLong(1)
                }
            }
        } catch (_: Exception) {
        }
        if (size > MAX_FILE) throw IllegalArgumentException(context.getString(R.string.wr_file_too_big))
        val mime = cr.getType(uri)?.takeIf { it.contains('/') } ?: Files.mimeOf(name)
        return cr.openInputStream(uri)?.use { addFile(it, name, mime, kind) } ?: throw IllegalArgumentException(context.getString(R.string.wr_file_unreadable))
    }

    fun addFile(input: InputStream, name: String, mime: String, kind: String, hash: String = ""): Attachment {
        val id = newId()
        val safe = Files.safeName(name).ifEmpty { "file" }
        val local = id.take(8) + "." + Files.ext(mime, safe)
        val dest = File(folder, local)
        var total = 0L
        try {
            dest.outputStream().use { out ->
                val buf = ByteArray(64 * 1024)
                while (true) {
                    val n = input.read(buf)
                    if (n < 0) break
                    total += n
                    if (total > MAX_FILE) throw IllegalArgumentException(context.getString(R.string.wr_file_too_big))
                    out.write(buf, 0, n)
                }
            }
        } catch (e: Exception) {
            dest.delete()
            throw e
        }
        return Attachment(id = id, name = safe, kind = kind, mime = mime, size = total, file = local, hash = hash)
    }

    /** A small picture of an image file, or null. */
    fun thumb(a: Attachment, px: Int): Bitmap? {
        val f = fileOf(a) ?: return null
        if (!a.isImage) return null
        return try {
            val o = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeFile(f.path, o)
            var s = 1
            while (o.outWidth / (s * 2) >= px && o.outHeight / (s * 2) >= px) s *= 2
            BitmapFactory.decodeFile(f.path, BitmapFactory.Options().apply { inSampleSize = s })
        } catch (_: Throwable) {
            null
        }
    }

    /** Files nothing points at any more (not a warranty here, not one in the recycle bin): gone. */
    fun tidyFiles() {
        val used = HashSet<String>()
        fun take(w: Warranty) {
            w.files.forEach { used.add(it.file) }
            w.claims.forEach { c -> c.files.forEach { used.add(it.file) } }
        }
        all().forEach(::take)
        PlentyBin.all(context).filter { it.kind == BIN_KIND }.forEach { e ->
            try {
                take(Warranty.fromJson(JSONObject(e.data)))
            } catch (_: Exception) {
            }
        }
        val dayAgo = System.currentTimeMillis() - 24 * 3600 * 1000L
        folder.listFiles()?.forEach { f -> if (f.name !in used && f.lastModified() < dayAgo) f.delete() }
    }
}

/** Plenty Warranty's own settings (the shared ones, like the look, are in the shared code). */
class WarrantyPrefs(context: Context) {
    private val p = context.getSharedPreferences("warranty_prefs", Context.MODE_PRIVATE)

    var currency: String
        get() = p.getString("currency", null) ?: try {
            java.util.Currency.getInstance(java.util.Locale.getDefault()).currencyCode
        } catch (_: Exception) {
            "AUD"
        }
        set(v) = p.edit().putString("currency", v).apply()
    /** The usual length of a new warranty, in months (0: none). 1 year: the usual maker's warranty in Australia. */
    var defaultMonths: Int
        get() = p.getInt("default_months", 12)
        set(v) = p.edit().putInt("default_months", v).apply()
    var sort: String
        get() = p.getString("sort", "ends") ?: "ends"
        set(v) = p.edit().putString("sort", v).apply()
    var filter: String
        get() = p.getString("filter", "all") ?: "all"
        set(v) = p.edit().putString("filter", v).apply()
    /** Where new warranties go: "private" (yours), "household" (the family's), or "phone". */
    var newPlace: String
        get() = p.getString("new_place", null) ?: Household.defaults(this).newPlace
        set(v) = p.edit().putString("new_place", v).apply()
    var dayFirst: Boolean
        get() = p.getBoolean("day_first", !java.util.Locale.getDefault().country.equals("US", true))
        set(v) = p.edit().putBoolean("day_first", v).apply()

    // ---- reminders: yours when you've set them, otherwise the household's (an admin sets those), otherwise ours
    var ownReminders: Boolean
        get() = p.getBoolean("own_reminders", false)
        set(v) = p.edit().putBoolean("own_reminders", v).apply()
    var remindDays: List<Int>
        get() = Reminders.parse(p.getString("remind_days", null)) ?: Household.defaults(this).remind
        set(v) = p.edit().putString("remind_days", v.joinToString(",")).apply()
    var remindHour: Int
        get() = p.getInt("remind_hour", Household.defaults(this).hour)
        set(v) = p.edit().putInt("remind_hour", v).apply()
    var soonDays: Int
        get() = p.getInt("soon_days", Household.defaults(this).soonDays)
        set(v) = p.edit().putInt("soon_days", v).apply()
    var remindExpired: Boolean
        get() = p.getBoolean("remind_expired", Household.defaults(this).expired)
        set(v) = p.edit().putBoolean("remind_expired", v).apply()
    /** Days an open claim can sit before a nudge (0: never). */
    var claimDays: Int
        get() = p.getInt("claim_days", Household.defaults(this).claimDays)
        set(v) = p.edit().putInt("claim_days", v).apply()
    /** "mine" or "all": whose warranties remind you (all: shared ones you can change too). */
    var remindWhose: String
        get() = p.getString("remind_whose", null) ?: "mine"
        set(v) = p.edit().putString("remind_whose", v).apply()

    /** Back to the household's (or the usual) reminders. */
    fun useHousehold() = p.edit().remove("remind_days").remove("remind_hour").remove("soon_days").remove("remind_expired").remove("claim_days").putBoolean("own_reminders", false).apply()

    // ---- from the server
    var householdJson: String?
        get() = p.getString("household_defaults", null)
        set(v) = p.edit().putString("household_defaults", v).apply()
    var isAdmin: Boolean
        get() = p.getBoolean("is_admin", false)
        set(v) = p.edit().putBoolean("is_admin", v).apply()

    // ---- Warracker (the address and name only; the password is never kept)
    var warrackerUrl: String
        get() = p.getString("warracker_url", "") ?: ""
        set(v) = p.edit().putString("warracker_url", v).apply()
    var warrackerUser: String
        get() = p.getString("warracker_user", "") ?: ""
        set(v) = p.edit().putString("warracker_user", v).apply()

    /** Your reminder settings, to go to your other phones (Plenty Connect keeps them as yours). */
    fun remindersJson(): JSONObject = JSONObject()
        .put("kind", "prefs").put("own", ownReminders)
        .put("remind", JSONArray(remindDays)).put("hour", remindHour).put("soonDays", soonDays)
        .put("expired", remindExpired).put("claimDays", claimDays).put("whose", remindWhose)
        .put("updated", p.getLong("reminders_updated", 0))

    fun touchReminders() = p.edit().putLong("reminders_updated", System.currentTimeMillis()).apply()
    val remindersUpdated get() = p.getLong("reminders_updated", 0)

    /** Your reminder settings from another phone of yours (newer than these). */
    fun takeReminders(o: JSONObject) {
        if (o.optLong("updated") <= remindersUpdated) return
        val e = p.edit()
        if (o.optBoolean("own")) {
            Reminders.clean(o.optJSONArray("remind")?.let { a -> (0 until a.length()).map { a.optInt(it, -1) } } ?: emptyList()).let { e.putString("remind_days", it.joinToString(",")) }
            e.putInt("remind_hour", o.optInt("hour", 9).coerceIn(0, 23))
            e.putInt("soon_days", o.optInt("soonDays", 30).coerceIn(1, 365))
            e.putBoolean("remind_expired", o.optBoolean("expired", true))
            e.putInt("claim_days", o.optInt("claimDays", 14).coerceIn(0, 365))
            e.putBoolean("own_reminders", true)
        } else {
            e.remove("remind_days").remove("remind_hour").remove("soon_days").remove("remind_expired").remove("claim_days").putBoolean("own_reminders", false)
        }
        o.optString("whose").takeIf { it == "mine" || it == "all" }?.let { e.putString("remind_whose", it) }
        e.putLong("reminders_updated", o.optLong("updated"))
        e.apply()
    }
}

/**
 * What the household's admins set for everyone (on the server's web page, or in Plenty Warranty's notification
 * settings): when reminders come, and where new warranties go. Anyone can change their own; these are the start.
 */
object Household {
    /** Its id on Plenty Connect: one for the whole household, owned by the household, only admins can change it. */
    const val ID = "household.warranty-defaults"

    data class Defaults(
        val remind: List<Int> = listOf(30, 7),
        val hour: Int = 9,
        val soonDays: Int = 30,
        val expired: Boolean = true,
        val claimDays: Int = 14,
        val newPlace: String = "private",
    ) {
        fun toJson(): JSONObject = JSONObject().put("kind", "defaults").put("name", "Reminder settings for everyone")
            .put("remind", JSONArray(remind)).put("hour", hour).put("soonDays", soonDays).put("expired", expired)
            .put("claimDays", claimDays).put("newPlace", newPlace)

        companion object {
            fun fromJson(o: JSONObject) = Defaults(
                remind = Reminders.clean(o.optJSONArray("remind")?.let { a -> (0 until a.length()).map { a.optInt(it, -1) } } ?: listOf(30, 7)),
                hour = o.optInt("hour", 9).coerceIn(0, 23),
                soonDays = o.optInt("soonDays", 30).coerceIn(1, 365),
                expired = o.optBoolean("expired", true),
                claimDays = o.optInt("claimDays", 14).coerceIn(0, 365),
                newPlace = o.optString("newPlace").takeIf { it == "private" || it == "household" } ?: "private",
            )
        }
    }

    fun defaults(prefs: WarrantyPrefs): Defaults = prefs.householdJson?.let {
        try {
            Defaults.fromJson(JSONObject(it))
        } catch (_: Exception) {
            null
        }
    } ?: Defaults()
}
