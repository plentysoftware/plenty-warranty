package org.plentysoftware.warranty

import android.content.Context
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.json.JSONObject
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectClient
import org.plentysoftware.connect.ConnectProtocol
import org.plentysoftware.connect.ConnectPull
import org.plentysoftware.connect.ConnectRestore
import org.plentysoftware.connect.ConnectSync
import org.plentysoftware.share.Sharing
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Warranties and Plenty Connect, both ways.
 *
 * Yours go up (only what changed), each shared the way you picked: only you, the household, or some people, each able
 * to change it or only see it. Ones kept on this phone only never go up. Their files (receipts, photos, manuals, claim
 * documents) go up once each and come down to every phone that can see them.
 *
 * What's shared with you comes down, marked with whose it is; yours from your other phones too. A change made here
 * to one you can change goes back up, and the last change wins. Someone else's change to yours comes down to you.
 *
 * Also kept on the server: your reminder settings (yours alone, so your other phones remind you the same way), and
 * the household's reminder settings (one for everyone, only admins can change them).
 */
object WarrantySync {
    const val KIND = "warranties"
    private const val EVERY = 10 * 60 * 1000L
    private const val PULL = "warranties-v1"
    private val running = AtomicBoolean(false)
    private val again = AtomicBoolean(false)
    private val json = Json { ignoreUnknownKeys = true }

    fun soon(context: Context) = ConnectSync.soon(context)

    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || !Connect.sends(app, KIND) || (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY)) {
            done?.invoke(null)
            return
        }
        if (!running.compareAndSet(false, true)) {
            if (force) again.set(true)
            done?.invoke(null)
            return
        }
        Thread {
            val problem = try {
                // done, perhaps with some warranties the server turned down (said in plain words)
                run(app, client).also { Connect.setLastSync(app, System.currentTimeMillis()) }
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
            if (again.getAndSet(false) && problem == null) maybeSync(app, force = true)
        }.start()
    }

    private fun run(app: Context, client: ConnectClient): String? {
        val store = WarrantyStore.get(app)
        val prefs = WarrantyPrefs(app)
        // who you are on the server now (an admin can change the household's reminder settings)
        val you = client.hello()["you"] as? JsonObject
        val admin = (you?.get("person") as? JsonObject)?.get("admin")?.jsonPrimitive?.booleanOrNull
        if (admin != null) prefs.isAdmin = admin
        // your warranties from an old install or a phone that's off the server become this phone's own first
        ConnectRestore.run(app, client, Restore(store, client, prefs))
        pull(app, store, prefs, client)
        pushFiles(app, store, client)
        val refused = push(app, store, prefs, client)
        pushDeletes(app, client)
        pullFiles(app, store, client)
        store.tidyFiles()
        return summary(app, refused)
    }

    /**
     * What to show for the warranties the server didn't keep: the first one by name with the server's reason (its own
     * words when it gave some, see [org.plentysoftware.connect.ConnectProblem]), and how many more there were.
     */
    internal fun summary(context: Context, refused: List<Pair<String, String>>): String? {
        val (name, why) = refused.firstOrNull() ?: return null
        val first = context.getString(if (name.isBlank()) R.string.wr_sync_unnamed else R.string.wr_sync_named, name.trim(), why)
        val more = refused.size - 1
        return if (more == 0) first else first + " " + context.resources.getQuantityString(R.plurals.wr_sync_more, more, more)
    }

    /** The server's reason for one warranty it didn't keep: its own words, or Warranty's for the codes it knows. */
    internal fun reason(context: Context, r: JsonObject, sentId: String): String {
        val problem = org.plentysoftware.connect.ConnectProblem.of(r, sentId, KIND, "")
        val code = problem?.code ?: r["error"]?.jsonPrimitive?.contentOrNull ?: ""
        return problem?.message?.takeIf { it.isNotBlank() } ?: refusal(context, code)
    }

    /** What the server's answer for a warranty it didn't take means, in plain words (server 0.20.0's errors too). */
    fun refusal(context: Context, error: String): String = context.getString(when (error) {
        "full" -> R.string.wr_sync_full
        "too-big" -> R.string.wr_sync_too_big
        "private-only" -> R.string.wr_sync_private_only
        else -> R.string.wr_sync_refused
    })

    /**
     * Your warranties from an old install or an old phone (off the server), taken over as this phone's own (see
     * ConnectRestore): the copy already here (or a new one, on a fresh install) is named with this phone's prefix, and
     * the server moves the record onto that name with its history and sharing. Receipts come down after (pullFiles).
     * The household's settings aren't yours: they're left where they are. Your reminder settings come back too and move
     * onto this phone's name ("<this phone>.reminders"), the one it sends them as, so a reinstall or a new phone never
     * leaves the old one behind or makes a second.
     */
    internal class Restore(
        private val store: WarrantyStore,
        private val client: ConnectClient,
        private val prefs: WarrantyPrefs,
    ) : ConnectRestore.App {
        override val collections = listOf(KIND)
        private val before = HashMap<String, Warranty?>() // local id -> what was here before, for discard()

        override fun isHere(change: ConnectPull.Change, localId: String) = store.get(localId) != null

        override fun restore(change: ConnectPull.Change): String? {
            val own = client.prefix ?: return null
            if (change.id == Household.ID) return null
            val data = change.data?.let { JSONObject(it.toString()) } ?: return null
            if (isReminders(change.id, data)) {
                prefs.takeReminders(data)
                return REMINDERS_LOCAL_ID
            }
            if ((data.optString("kind").ifEmpty { "warranty" }) != "warranty") return null
            val here = store.byRemote(change.id)
            val localId = here?.id ?: localIdOf(change.id, own)
            before[localId] = here
            val w = (here ?: Warranty.fromJson(data).copy(id = localId)).copy(
                remote = own + localId, rev = change.rev, dirty = false,
                owner = "", ownerId = change.owner, share = change.share, viewOnly = false, phoneOnly = false,
            )
            store.save(w, touch = false)
            return localId
        }

        override fun discard(change: ConnectPull.Change, localId: String) {
            if (localId == REMINDERS_LOCAL_ID) return
            val was = before[localId]
            if (was != null) store.save(was, touch = false) else store.forget(localId)
        }
    }

    /** This phone's reminder settings record is "<this phone>.reminders": its own part of the id. */
    internal const val REMINDERS_LOCAL_ID = "reminders"

    /** Whether a record is someone's reminder settings (not a warranty, and not the household's). */
    internal fun isReminders(id: String, data: JSONObject?): Boolean =
        id != Household.ID && id.endsWith(".$REMINDERS_LOCAL_ID") && (data == null || data.optString("kind") == "prefs")

    /** After leaving the server: what came from it goes; yours stay (from your other phones too, now this phone's). */
    fun forget(context: Context) {
        val store = WarrantyStore.get(context)
        store.all().filter { it.remote.isNotEmpty() && !it.isMine }.forEach { store.forget(it.id) }
        store.saveAll(store.all().filter { it.remote.isNotEmpty() }.map { it.copy(remote = "", rev = 0, dirty = false) })
        synchronized(this) { pending(context).delete() }
        WarrantyPrefs(context).isAdmin = false
        ConnectPull(context, Connect.client(context), PULL).reset()
    }

    // -------------------------------------------------------------------------------------------- down

    fun localIdOf(serverId: String, myPrefix: String): String =
        if (serverId.startsWith(myPrefix)) serverId.removePrefix(myPrefix) else "s" + ConnectProtocol.b64u(ConnectProtocol.sha256(serverId.toByteArray())).take(22)

    private fun pull(app: Context, store: WarrantyStore, prefs: WarrantyPrefs, client: ConnectClient) {
        val me = client.personId
        val myPrefix = client.prefix ?: return
        val names = client.people.toMap()
        ConnectPull(app, client, PULL).pull(listOf(KIND)) { changes ->
            for (ch in changes) {
                val data = if (ch.deleted) null else ch.data?.let { JSONObject(it.toString()) }
                val kind = data?.optString("kind")?.ifEmpty { null } ?: "warranty"
                when {
                    ch.id == Household.ID -> prefs.householdJson = data?.takeIf { kind == "defaults" }?.toString()
                    kind == "prefs" -> if (ch.owner == me && data != null) prefs.takeReminders(data)
                    ch.id.endsWith(".reminders") -> {}
                    kind == "warranty" -> warrantyDown(app, store, ch, data, me, myPrefix, names)
                }
            }
        }
    }

    private fun warrantyDown(app: Context, store: WarrantyStore, ch: ConnectPull.Change, data: JSONObject?, me: String?, myPrefix: String, names: Map<String, String>) {
        val id = localIdOf(ch.id, myPrefix)
        val known = store.byRemote(ch.id) ?: store.get(id)?.takeIf { it.remote.isEmpty() && ch.id.startsWith(myPrefix) }
        if (ch.deleted || data == null) {
            if (known != null) store.forget(known.id)
            return
        }
        // changed here and not sent yet: yours goes up next, and wins
        if (known != null && known.dirty) return
        // what this phone itself sent: nothing new in it
        if (known != null && known.rev >= ch.rev && known.remote == ch.id) return
        val theirs = Warranty.fromJson(data)
        // files: the copies already here stay; new ones are fetched after (pullFiles)
        val here = (known?.files.orEmpty() + known?.claims?.flatMap { it.files }.orEmpty()).associateBy { it.hash.ifEmpty { it.id } }
        fun keep(a: Attachment) = a.copy(file = here[a.hash.ifEmpty { a.id }]?.file.orEmpty())
        val owner = when {
            ch.owner == me -> ""
            ch.owner == "household" -> app.getString(R.string.wr_household)
            else -> names[ch.owner] ?: app.getString(R.string.wr_someone)
        }
        store.save(
            theirs.copy(
                id = known?.id ?: id,
                files = theirs.files.map(::keep),
                claims = theirs.claims.map { c -> c.copy(files = c.files.map(::keep)) },
                remote = ch.id, rev = ch.rev, dirty = false,
                owner = owner, ownerId = ch.owner, share = ch.share,
                viewOnly = ch.owner != me && !Sharing.canEdit(ch.share, ch.owner, me),
                phoneOnly = false,
            ),
            touch = false,
        )
    }

    /** Files of warranties that came down, not on this phone yet. */
    private fun pullFiles(app: Context, store: WarrantyStore, client: ConnectClient) {
        for (w in store.all()) {
            var changed = false
            fun fetch(a: Attachment): Attachment {
                if (a.hash.isEmpty() || store.fileOf(a) != null) return a
                return try {
                    val dest = File(store.folder, a.id.take(8) + "-" + a.hash.take(6).replace(Regex("[^A-Za-z0-9]"), "x") + "." + Files.ext(a.mime, a.name))
                    client.downloadFile(a.hash, dest)
                    changed = true
                    a.copy(file = dest.name, size = dest.length())
                } catch (_: Exception) {
                    a
                }
            }
            val files = w.files.map(::fetch)
            val claims = w.claims.map { c -> c.copy(files = c.files.map(::fetch)) }
            if (changed) store.save(w.copy(files = files, claims = claims), touch = false)
        }
    }

    // -------------------------------------------------------------------------------------------- up

    /** Each file goes up once (big ones in pieces); its hash is kept with it. */
    private fun pushFiles(app: Context, store: WarrantyStore, client: ConnectClient) {
        for (w in store.all()) {
            if (w.phoneOnly || w.viewOnly) continue
            var changed = false
            fun send(a: Attachment): Attachment {
                // already on the server (unless it came from your other phone, and this phone hasn't sent it yet)
                if (a.hash.isNotEmpty() && !store.needsUpload(a.hash)) return a
                val f = store.fileOf(a) ?: return a
                return try {
                    val hash = client.uploadFile(f, a.mime)
                    store.toUpload(a.hash, false)
                    if (hash == a.hash) a else {
                        changed = true
                        a.copy(hash = hash)
                    }
                } catch (e: ConnectClient.ConnectException) {
                    // the household's space is full, or the server is too old: the warranty still goes up, without it
                    a
                }
            }
            val files = w.files.map(::send)
            val claims = w.claims.map { c -> c.copy(files = c.files.map(::send)) }
            // a file sent is a change to send (where the warranty is already up, it has to say so)
            if (changed) store.save(w.copy(files = files, claims = claims, dirty = w.dirty || w.remote.isNotEmpty()), touch = false)
        }
    }

    private fun shareOf(w: Warranty): String = when {
        w.isMine && Sharing.isShared(w.share) -> w.share
        else -> Sharing.PRIVATE
    }

    /**
     * Sends what changed here. Returns each warranty the server turned down (its name and the reason in plain words);
     * they stay changed, and go again.
     */
    private fun push(app: Context, store: WarrantyStore, prefs: WarrantyPrefs, client: ConnectClient): List<Pair<String, String>> {
        val myPrefix = client.prefix ?: return emptyList()
        val refused = ArrayList<Pair<String, String>>()
        val up = store.all().filter { !it.phoneOnly && !it.viewOnly && (it.remote.isEmpty() || it.dirty) }
        val changes = ArrayList<Pair<Warranty, JsonObject>>()
        for (w in up) {
            val remote = w.remote.ifEmpty { myPrefix + w.id.take(110) }
            changes.add(w to buildJsonObject {
                put("c", KIND)
                put("id", remote)
                put("base", w.rev)
                // only the owner says who it's shared with
                if (w.isMine) put("share", shareOf(w))
                put("deleted", false)
                put("data", json.parseToJsonElement(w.data().toString()))
            })
        }
        // your reminder settings, when you've changed them here
        // the same name restore moves an old install's onto (own prefix + REMINDERS_LOCAL_ID)
        val prefsId = myPrefix + REMINDERS_LOCAL_ID
        if (prefs.remindersUpdated > 0 && prefs.remindersUpdated > Connect.lastSync(app)) {
            send(client, listOf(buildJsonObject {
                put("c", KIND); put("id", prefsId); put("base", 0); put("share", "private"); put("deleted", false)
                put("data", json.parseToJsonElement(prefs.remindersJson().toString()))
            }))
        }
        for (batch in changes.chunked(200)) {
            val results = send(client, batch.map { it.second })
            batch.forEachIndexed { i, (w, change) ->
                val r = results.getOrNull(i) ?: return@forEachIndexed
                val remote = change["id"]!!.jsonPrimitive.content
                val now = store.get(w.id) ?: return@forEachIndexed
                when {
                    r["ok"]?.jsonPrimitive?.booleanOrNull == true -> {
                        val rev = r["rev"]?.jsonPrimitive?.longOrNull ?: 0
                        // changed again while it was going up: it goes again next time
                        val still = now.updated != w.updated
                        store.save(now.copy(remote = remote, rev = rev, dirty = still, share = r["share"]?.jsonPrimitive?.contentOrNull ?: now.share), touch = false)
                    }
                    r["error"]?.jsonPrimitive?.contentOrNull == "view-only" -> {
                        // it was made view only for you: the server's copy comes down again
                        store.save(now.copy(viewOnly = true, dirty = false, rev = 0), touch = false)
                        ConnectPull(app, client, PULL).reset()
                    }
                    r["error"]?.jsonPrimitive?.contentOrNull == "taken" -> {
                        // the id is someone else's (a copy from another server): it goes up as a new one of yours
                        store.save(now.copy(id = newId(), remote = "", rev = 0, dirty = false).also { store.forget(now.id) }, touch = false)
                    }
                    // too big, the household's space is full, or not allowed: kept here, tried again next time
                    else -> if (r["error"] != null) refused.add(now.name to reason(app, r, remote))
                }
            }
        }
        return refused
    }

    /** Admins: the household's reminder settings, for everyone. */
    fun saveHousehold(context: Context, d: Household.Defaults, done: (String?) -> Unit) {
        val app = context.applicationContext
        Thread {
            val problem = try {
                val client = Connect.client(app)
                // the last change wins: an admin's is the household's from now on
                val r = send(client, listOf(buildJsonObject {
                    put("c", KIND); put("id", Household.ID); put("base", 0); put("owner", "household"); put("share", "household:view"); put("deleted", false)
                    put("data", json.parseToJsonElement(d.toJson().toString()))
                })).firstOrNull()
                if (r?.get("ok")?.jsonPrimitive?.booleanOrNull == true) {
                    WarrantyPrefs(app).householdJson = d.toJson().toString()
                    null
                } else app.getString(R.string.wr_household_not_saved)
            } catch (e: Exception) {
                e.message ?: app.getString(R.string.wr_household_not_saved)
            }
            done(problem)
        }.start()
    }

    private fun send(client: ConnectClient, changes: List<JsonObject>): List<JsonObject> {
        if (changes.isEmpty()) return emptyList()
        val answer = client.call("POST", "/api/v1/sync", buildJsonObject {
            put("lastWins", true)
            put("changes", JsonArray(changes))
        }).jsonObject
        return (answer["results"] as? JsonArray).orEmpty().map { it.jsonObject }
    }

    // -------------------------------------------------------------------------------------------- deletes

    private fun pending(context: Context) = File(context.filesDir, "warranty_remote_deletes.txt")

    /** Deleted here: deleted on the server at the next sync (the owner's, or one you can change). */
    fun deleteRemote(context: Context, serverId: String) {
        if (serverId.isEmpty()) return
        synchronized(this) { pending(context).appendText("$serverId\n") }
        soon(context)
    }

    private fun pushDeletes(context: Context, client: ConnectClient) {
        val f = pending(context)
        val ids = synchronized(this) { if (f.exists()) f.readLines().filter { it.isNotBlank() }.distinct() else emptyList() }
        if (ids.isEmpty()) return
        send(client, ids.map { id -> buildJsonObject { put("c", KIND); put("id", id); put("base", 0); put("deleted", true) } })
        synchronized(this) {
            val left = if (f.exists()) f.readLines().filter { it.isNotBlank() && it !in ids } else emptyList()
            if (left.isEmpty()) f.delete() else f.writeText(left.joinToString("\n", postfix = "\n"))
        }
    }
}
