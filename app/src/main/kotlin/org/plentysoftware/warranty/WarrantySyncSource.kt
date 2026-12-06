package org.plentysoftware.warranty

import android.content.Context
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.longOrNull
import org.json.JSONObject
import org.plentysoftware.sync.FileRef
import org.plentysoftware.sync.PlentySyncSource
import java.io.File
import java.io.InputStream

/**
 * Other ways to sync (Settings > Plenty Connect > Other ways to sync): your warranties kept in step with your other
 * phone (paired with a QR code, over Wi-Fi) or through a folder, with their claims and every receipt, photo, manual
 * and claim document.
 *
 * A warranty goes as Plenty Connect keeps it ([Warranty.data]), each file named by what's in it (its SHA-256, the way
 * Plenty Connect names files), so a receipt already on both phones isn't sent twice. Left out (never sent, and never
 * deleted on the other phone either): warranties kept on "This phone only", and ones other people share with you
 * (those come from their owner, through Plenty Connect).
 */
object WarrantySyncSource : PlentySyncSource {
    override val collections = listOf(WarrantySync.KIND)

    /** A warranty names no other record. */
    override val refs: Set<String> = emptySet()

    /** The warranty's own id, so one made on the other phone keeps it here too. */
    private const val UID = "uid"
    private const val SHARE = "share"
    private val json = Json { ignoreUnknownKeys = true }

    /** Whether [w] may go to your other phone: yours, and not kept on this phone only. */
    fun allowed(w: Warranty): Boolean = w.isMine && !w.viewOnly && !w.phoneOnly

    /** A warranty as your other phone gets it. */
    fun syncData(store: WarrantyStore, w: Warranty): JsonObject {
        fun named(a: Attachment) = a.toJson(local = false).put("hash", store.hashOf(a))
        val o = w.data(local = false)
            .put("files", org.json.JSONArray(w.files.map(::named)))
            .put("claims", org.json.JSONArray(w.claims.map { c -> c.toJson(local = false).put("files", org.json.JSONArray(c.files.map(::named))) }))
            .put(UID, w.id)
            .put(SHARE, w.share)
        return json.parseToJsonElement(o.toString()) as JsonObject
    }

    override fun records(context: Context, collection: String): Map<String, JsonObject> {
        if (collection != WarrantySync.KIND) return emptyMap()
        val store = WarrantyStore.get(context)
        return store.all().filter(::allowed).associate { it.id to syncData(store, it) }
    }

    override fun include(context: Context, collection: String, localId: String, data: JsonObject): Boolean =
        WarrantyStore.get(context).get(localId)?.let(::allowed) ?: true

    /** The id Plenty Connect knows it by, when it's there: a warranty that reached both phones that way stays one. */
    override fun sharedIdOf(context: Context, collection: String, localId: String, data: JsonObject): String? =
        WarrantyStore.get(context).get(localId)?.remote?.takeIf { it.isNotEmpty() }

    override fun changedOf(collection: String, data: JsonObject): Long? = (data["updated"] as? JsonPrimitive)?.longOrNull

    override fun write(context: Context, collection: String, localId: String?, data: JsonObject): String? {
        if (collection != WarrantySync.KIND) return null
        val store = WarrantyStore.get(context)
        val o = try {
            JSONObject(data.toString())
        } catch (_: Exception) {
            return null
        }
        if (o.optString("kind").ifEmpty { "warranty" } != "warranty") return null
        val uid = o.optString(UID).takeIf { it.isNotBlank() && it.length <= 100 && it.none { c -> c == '/' || c == '\\' || c.isISOControl() } }
        val here = (localId ?: uid)?.let { store.get(it) }
        // someone else's, or one kept on this phone only: never changed from another phone
        if (here != null && !allowed(here)) return null
        val id = here?.id ?: uid?.takeIf { store.get(it) == null } ?: newId()
        val theirs = Warranty.fromJson(o)
        // files: the copy here when it's the same file, otherwise waiting for the other phone's (by its hash)
        val mine = here?.let { h -> (h.files + h.claims.flatMap { it.files }).mapNotNull { a -> store.contentHash(a)?.let { it to a } }.toMap() }.orEmpty()
        fun keep(a: Attachment): Attachment {
            val same = mine[a.hash]
            return if (same != null) a.copy(file = same.file, hash = same.hash.ifEmpty { if (store.needsUpload(a.hash)) a.hash else "" })
            else a.copy(file = "")
        }
        val share = o.optString(SHARE).takeIf { it.isNotEmpty() && it.length <= 2000 } ?: here?.share ?: "private"
        val w = theirs.copy(
            id = id,
            files = theirs.files.map(::keep),
            claims = theirs.claims.map { c -> c.copy(files = c.files.map(::keep)) },
            // how it lives on Plenty Connect stays this phone's own
            remote = here?.remote.orEmpty(), rev = here?.rev ?: 0,
            // on the server already: this phone sends the change too (the last change wins, so it's the same either way)
            dirty = here?.remote?.isNotEmpty() == true,
            owner = "", ownerId = here?.ownerId.orEmpty(), share = share, viewOnly = false, phoneOnly = false,
        )
        // a file named by its hash that isn't here yet: it may not be on Plenty Connect yet either
        (w.files + w.claims.flatMap { it.files }).filter { it.file.isEmpty() && it.hash.isNotEmpty() }.forEach { store.toUpload(it.hash, true) }
        store.save(w, touch = false)
        if (w.remote.isNotEmpty() || here == null) WarrantySync.soon(context)
        return id
    }

    override fun delete(context: Context, collection: String, localId: String) {
        val store = WarrantyStore.get(context)
        val w = store.get(localId) ?: return
        // only yours, the same as deleting it here: into the recycle bin for 30 days
        if (allowed(w)) store.delete(localId)
    }

    override fun files(context: Context, collection: String, data: JsonObject): List<FileRef> {
        fun refs(list: Any?): List<FileRef> = (list as? JsonArray).orEmpty().mapNotNull { e ->
            val a = e as? JsonObject ?: return@mapNotNull null
            val hash = (a["hash"] as? JsonPrimitive)?.contentOrNull?.takeIf { FileRef.HASH.matches(it) } ?: return@mapNotNull null
            val size = (a["size"] as? JsonPrimitive)?.longOrNull?.takeIf { it > 0 } ?: -1
            FileRef(hash, size, (a["mime"] as? JsonPrimitive)?.contentOrNull ?: "application/octet-stream")
        }
        val claims = (data["claims"] as? JsonArray).orEmpty().flatMap { c -> refs((c as? JsonObject)?.get("files")) }
        return (refs(data["files"]) + claims).distinctBy { it.hash }
    }

    override fun openFile(context: Context, collection: String, ref: FileRef): InputStream? {
        val store = WarrantyStore.get(context)
        for (w in store.all()) {
            // only the files of warranties that may go to the other phone
            if (!allowed(w)) continue
            for (a in w.files + w.claims.flatMap { it.files }) {
                if (store.fileOf(a) != null && store.hashOf(a) == ref.hash) return store.fileOf(a)?.inputStream()
            }
        }
        return null
    }

    override fun saveFile(context: Context, collection: String, ref: FileRef, file: File): Boolean =
        WarrantyStore.get(context).takeSyncedFile(ref.hash, file)

    override fun synced(context: Context, changed: Int) {
        Reminders.schedule(context)
    }
}
