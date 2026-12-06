package org.plentysoftware.warranty

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ScrollView
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.plentysoftware.connect.Connect
import org.plentysoftware.share.ShareSheet
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.PlentyMenu
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.list
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose

/** One warranty: how long it has left, everything about it, its files and its claims. */
class WarrantyActivity : WarrantyBaseActivity() {
    private lateinit var topBar: PlentyTopBar
    private lateinit var scroll: ScrollView
    private var id = ""
    private val redraw: () -> Unit = { runOnUiThread { if (!isFinishing) draw() } }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        id = intent.getStringExtra(EXTRA_ID).orEmpty()
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        topBar = PlentyTopBar(this)
        topBar.showBack { finish() }
        scroll = ScrollView(this).apply { clipToPadding = false }
        root.addView(topBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        androidx.core.view.WindowCompat.setDecorFitsSystemWindows(window, false)
        androidx.core.view.ViewCompat.setOnApplyWindowInsetsListener(scroll) { v, insets ->
            val b = insets.getInsets(androidx.core.view.WindowInsetsCompat.Type.navigationBars()).bottom
            v.setPadding(Bits.dp(this, 14), Bits.dp(this, 8), Bits.dp(this, 14), b + Bits.dp(this, 24))
            insets
        }
        when (val c = intent.getStringExtra(EXTRA_CLAIM)) {
            null -> {}
            NEW_CLAIM -> scroll.post { editClaim(null) }
            else -> scroll.post { editClaim(c) }
        }
        intent.removeExtra(EXTRA_CLAIM)
    }

    override fun onResume() {
        super.onResume()
        topBar.colour()
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(getProperBackgroundColor())
        scroll.setBackgroundColor(getProperBackgroundColor())
        store.onChange(redraw)
        draw()
    }

    override fun onPause() {
        super.onPause()
        store.offChange(redraw)
    }

    private fun draw() {
        val w = store.get(id) ?: run {
            finish()
            return
        }
        topBar.setTitle(w.name.ifEmpty { getString(R.string.wr_untitled) })
        topBar.setSubtitle(Bits.whose(this, w))
        topBar.clearActions()
        if (!w.viewOnly) topBar.addAction(org.fossify.commons.R.drawable.ic_edit_vector, getString(R.string.wr_edit)) { edit(w) }
        topBar.addAction(org.fossify.commons.R.drawable.ic_share_vector, getString(R.string.wr_share_with)) { shareMenu(w) }
        topBar.addAction(org.fossify.commons.R.drawable.ic_three_dots_vector, getString(R.string.wr_more)) { anchor -> more(w, anchor) }

        val col = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val status = w.status(soonDays = prefs.soonDays)

        // the top: its picture, and how long it has left in big letters
        col.addView(Bits.card(this) {
            addView(Bits.photo(this@WarrantyActivity, w, 84, 18).apply {
                if (w.photo() != null) Bits.clickable(this) { w.photo()?.let(::openFile) }
            })
            val words = LinearLayout(this@WarrantyActivity).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(this@WarrantyActivity, 16), 0, 0, 0)
            }
            words.addView(Bits.pill(this@WarrantyActivity, Words.status(this@WarrantyActivity, status), Words.colour(status)), LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            words.addView(PlentyUi.text(this@WarrantyActivity, Words.left(this@WarrantyActivity, w), 1.35f, bold = true).apply { setPadding(0, Bits.dp(this@WarrantyActivity, 6), 0, 0) })
            w.expires()?.let { words.addView(PlentyUi.text(this@WarrantyActivity, getString(R.string.wr_ends_on, Words.date(it)), 0.9f).apply { alpha = 0.8f }) }
            listOf(w.brand, w.model).filter { it.isNotEmpty() }.joinToString(" ").takeIf { it.isNotEmpty() }?.let {
                words.addView(PlentyUi.text(this@WarrantyActivity, it, 0.9f).apply { alpha = 0.8f })
            }
            addView(words, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        })
        if (w.archived) col.addView(PlentyUi.text(this, getString(R.string.wr_is_archived), 0.85f).apply { alpha = 0.75f; setPadding(Bits.dp(this@WarrantyActivity, 6), Bits.dp(this@WarrantyActivity, 6), 0, 0) })

        // the details
        col.addView(Bits.label(this, getString(R.string.wr_details)))
        col.addView(Bits.card(this, vertical = true) {
            fun fact(what: Int, value: String?) {
                if (!value.isNullOrBlank()) addView(Bits.fact(this@WarrantyActivity, getString(what), value))
            }
            fact(R.string.wr_f_bought, Words.dateOf(w.purchaseDate))
            fact(R.string.wr_f_length, Words.length(this@WarrantyActivity, w))
            fact(R.string.wr_f_store, w.vendor)
            fact(R.string.wr_f_price, w.price?.let { Money.format(it, w.currency.ifEmpty { prefs.currency }) })
            fact(R.string.wr_f_type, w.type)
            fact(R.string.wr_f_category, w.category)
            fact(R.string.wr_f_serials, w.serials.joinToString("\n"))
            fact(R.string.wr_f_tags, w.tags.joinToString(", "))
            if (w.url.isNotEmpty()) addView(Bits.fact(this@WarrantyActivity, getString(R.string.wr_f_url), w.url).apply {
                Bits.clickable(this) { openUrl(w.url) }
            })
            fact(R.string.wr_f_notes, w.notes)
            if (childCount == 0) addView(PlentyUi.text(this@WarrantyActivity, getString(R.string.wr_no_details), 0.9f).apply { alpha = 0.7f })
        })

        // reminders for this one
        val marks = w.remind ?: prefs.remindDays
        col.addView(Bits.row(this, org.fossify.commons.R.drawable.ic_bell_vector, getString(R.string.wr_reminders),
            if (w.lifetime) getString(R.string.wr_remind_lifetime) else (if (w.remind == null) getString(R.string.wr_remind_usual) + " · " else "") + Words.reminders(this, marks)
        ) { if (!w.viewOnly && !w.lifetime) reminders(w) })

        // files
        col.addView(Bits.label(this, getString(R.string.wr_files)))
        if (w.files.isEmpty()) col.addView(PlentyUi.text(this, getString(R.string.wr_no_files), 0.9f).apply { alpha = 0.7f; setPadding(Bits.dp(this@WarrantyActivity, 6), 0, 0, Bits.dp(this@WarrantyActivity, 4)) })
        w.files.forEach { a -> col.addView(fileRow(w, a, null)) }
        if (!w.viewOnly) col.addView(Bits.flow(this, Attachment.KINDS.map { k ->
            Bits.chip(this, getString(R.string.wr_add_x, Words.fileKind(this, k).lowercase()), false) {
                addFiles(k) { list -> store.get(id)?.let { now -> store.save(now.copy(files = now.files + list, cover = now.cover.ifEmpty { list.firstOrNull { it.kind == Attachment.PHOTO && it.isImage }?.id.orEmpty() })) } }
            }
        }).apply { setPadding(0, Bits.dp(this@WarrantyActivity, 6), 0, 0) })

        // claims
        col.addView(Bits.label(this, getString(R.string.wr_claims)))
        if (w.claims.isEmpty()) col.addView(PlentyUi.text(this, getString(R.string.wr_no_claims_here), 0.9f).apply { alpha = 0.7f; setPadding(Bits.dp(this@WarrantyActivity, 6), 0, 0, Bits.dp(this@WarrantyActivity, 4)) })
        w.claims.sortedWith(compareBy<Claim> { !it.isOpen }.thenByDescending { it.date }).forEach { c ->
            val sub = listOfNotNull(Words.dateOf(c.date), c.number.ifEmpty { null }, c.files.size.takeIf { it > 0 }?.let { resources.getQuantityString(R.plurals.wr_files, it, it) }).joinToString(" · ")
            col.addView(Bits.row(this, R.drawable.wr_ic_claim, c.description.lineSequence().firstOrNull()?.take(100)?.ifEmpty { null } ?: getString(R.string.wr_claim), sub,
                Bits.pill(this, Words.claimStatus(this, c.status), Words.claimColour(c.status))) { editClaim(c.id) })
        }
        if (!w.viewOnly) col.addView(Bits.button(this, getString(R.string.wr_add_claim), false, org.fossify.commons.R.drawable.ic_plus_vector) { editClaim(null) },
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@WarrantyActivity, 6) })

        // where it's kept
        col.addView(PlentyUi.text(this, listOfNotNull(
            if (w.isMine) whereKept(w) else getString(R.string.wr_whose, w.owner),
            getString(R.string.wr_added_on, Words.date(java.time.Instant.ofEpochMilli(w.created).atZone(java.time.ZoneId.systemDefault()).toLocalDate())),
        ).joinToString(" · "), 0.8f).apply {
            alpha = 0.65f
            gravity = Gravity.CENTER
            setPadding(0, Bits.dp(this@WarrantyActivity, 24), 0, 0)
        })

        val y = scroll.scrollY
        scroll.removeAllViews()
        scroll.addView(col)
        scroll.post { scroll.scrollTo(0, y) }
    }

    private fun whereKept(w: Warranty): String = when {
        w.phoneOnly -> getString(R.string.wr_phone_only)
        !Connect.client(this).isJoined -> getString(R.string.wr_on_this_phone)
        else -> org.plentysoftware.share.Sharing.label(this, w.share)
    }

    private fun fileRow(w: Warranty, a: Attachment, claim: Claim?): View {
        val here = store.fileOf(a) != null
        val sub = listOfNotNull(Words.fileKind(this, a.kind), a.size.takeIf { it > 0 }?.let(Words::size), if (!here && a.hash.isNotEmpty()) getString(R.string.wr_on_server) else null).joinToString(" · ")
        val icon = when {
            a.isPdf -> org.fossify.commons.R.drawable.ic_file_pdf
            a.isImage -> org.fossify.commons.R.drawable.ic_file_jpg
            else -> org.fossify.commons.R.drawable.ic_file_generic
        }
        val v = Bits.row(this, icon, a.name, sub) { openFile(a) }
        v.setOnLongClickListener {
            val choices = arrayListOf(
                PlentyChoice(getString(R.string.wr_open)) { openFile(a) },
                PlentyChoice(getString(R.string.wr_share)) { shareFiles(listOf(a), a.name) },
            )
            if (!w.viewOnly && claim == null) {
                choices.add(PlentyChoice(getString(R.string.wr_change_kind)) { changeKind(a) })
                if (a.isImage) choices.add(PlentyChoice(getString(R.string.wr_use_as_picture)) { store.get(id)?.let { store.save(it.copy(cover = a.id)) } })
                choices.add(PlentyChoice(getString(R.string.wr_remove_file), danger = true) {
                    store.get(id)?.let { store.save(it.copy(files = it.files.filter { f -> f.id != a.id }, cover = if (it.cover == a.id) "" else it.cover)) }
                })
            }
            PlentyDialogs.choose(this, a.name, null, choices)
            true
        }
        return v
    }

    private fun changeKind(a: Attachment) {
        PlentyDialogs.choose(this, getString(R.string.wr_change_kind), null, Attachment.KINDS.map { k ->
            PlentyChoice(Words.fileKind(this, k)) {
                store.get(id)?.let { w -> store.save(w.copy(files = w.files.map { if (it.id == a.id) it.copy(kind = k) else it })) }
            }
        })
    }

    private fun openUrl(url: String) {
        try {
            startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: Exception) {
            toast(R.string.wr_no_app)
        }
    }

    private fun edit(w: Warranty) = startActivity(Intent(this, EditActivity::class.java).putExtra(EditActivity.EXTRA_ID, w.id))

    private fun editClaim(claimId: String?) {
        val w = store.get(id) ?: return
        if (w.viewOnly && claimId == null) return
        startActivity(Intent(this, ClaimActivity::class.java).putExtra(ClaimActivity.EXTRA_WARRANTY, w.id).putExtra(ClaimActivity.EXTRA_CLAIM, claimId))
    }

    private fun share(w: Warranty) {
        val place = when {
            w.phoneOnly -> ShareSheet.Place.DEVICE
            w.isHousehold || org.plentysoftware.share.Sharing.isShared(w.share) -> ShareSheet.Place.FAMILY
            else -> ShareSheet.Place.ACCOUNT
        }
        ShareSheet.show(this, w.name, w.share, place) { share, p ->
            val now = store.get(id) ?: return@show
            when (p) {
                ShareSheet.Place.DEVICE -> {
                    // off the server: deleted there (your other phones lose it), kept here
                    if (now.remote.isNotEmpty()) WarrantySync.deleteRemote(this, now.remote)
                    store.save(now.copy(phoneOnly = true, share = "private", remote = "", rev = 0, dirty = false), touch = false)
                }
                else -> store.save(now.copy(phoneOnly = false, share = share))
            }
        }
    }

    private fun reminders(w: Warranty) {
        val choices = ArrayList<PlentyChoice>()
        choices.add(PlentyChoice(getString(R.string.wr_remind_usual), Words.reminders(this, prefs.remindDays)) { store.get(id)?.let { store.save(it.copy(remind = null)) } })
        listOf(listOf(90, 30, 7), listOf(30, 7), listOf(60, 14), listOf(7, 1), listOf(0)).forEach { set ->
            choices.add(PlentyChoice(Words.reminders(this, set)) { store.get(id)?.let { store.save(it.copy(remind = set)) } })
        }
        choices.add(PlentyChoice(getString(R.string.wr_remind_none)) { store.get(id)?.let { store.save(it.copy(remind = emptyList())) } })
        PlentyDialogs.choose(this, getString(R.string.wr_remind_this), getString(R.string.wr_remind_this_info), choices)
    }

    /** The ⋮ menu: archive, add to calendar, make a copy, delete. */
    private fun more(w: Warranty, anchor: View) {
        val items = ArrayList<PlentyListItem>()
        if (!w.viewOnly) items.add(PlentyListItem(getString(if (w.archived) R.string.wr_unarchive else R.string.wr_archive), getString(if (w.archived) R.string.wr_unarchive_info else R.string.wr_archive_info)) {
            store.get(id)?.let { store.save(it.copy(archived = !it.archived)) }
        })
        w.expires()?.let { end -> items.add(PlentyListItem(getString(R.string.wr_add_to_calendar), getString(R.string.wr_add_to_calendar_info)) { WarrantyCalendar.add(this, w, end, prefs) }) }
        items.add(PlentyListItem(getString(R.string.wr_copy), getString(R.string.wr_copy_info)) {
            val copy = w.copy(id = newId(), name = w.name, serials = emptyList(), files = emptyList(), claims = emptyList(), cover = "", remote = "", rev = 0, dirty = false,
                owner = "", ownerId = "", viewOnly = false, share = if (w.isMine) w.share else "private", phoneOnly = w.phoneOnly && w.isMine,
                created = System.currentTimeMillis())
            store.save(copy, touch = false)
            WarrantySync.soon(this)
            startActivity(Intent(this, EditActivity::class.java).putExtra(EditActivity.EXTRA_ID, copy.id))
        })
        if (w.isMine || !w.viewOnly) items.add(PlentyListItem(getString(R.string.wr_delete), getString(if (w.isMine) R.string.wr_delete_info else R.string.wr_delete_theirs_info), danger = true) {
            PlentyDialogs.show(this, getString(R.string.wr_delete_q, w.name), getString(R.string.wr_delete_q_info), getString(R.string.wr_delete), {
                store.delete(w.id)
                org.plentysoftware.bin.PlentyBin.tellOnce(this)
                finish()
            }, getString(org.fossify.commons.R.string.cancel))
        })
        if (PlentyMenu.show(anchor, items) == null) PlentyDialogs.list(this, w.name, null, items)
    }

    /**
     * Share with someone: on Plenty Connect (with the household or some people, each able to change it or only see
     * it), to a phone nearby (a QR code their Plenty Warranty reads, over Wi-Fi when it's big), or as words or files
     * to any app.
     */
    private fun shareMenu(w: Warranty) {
        val choices = ArrayList<PlentyChoice>()
        if (w.isMine && Connect.client(this).isJoined) choices.add(PlentyChoice(getString(R.string.wr_share_family), getString(R.string.wr_share_family_info)) { share(w) })
        choices.add(PlentyChoice(getString(R.string.wr_send_nearby), getString(R.string.wr_send_nearby_info)) { sendOnce(w) })
        choices.add(PlentyChoice(getString(R.string.wr_share_details), getString(R.string.wr_share_details_info)) { shareText(w) })
        if (w.files.isNotEmpty()) choices.add(PlentyChoice(getString(R.string.wr_share_files), getString(R.string.wr_share_files_info)) { shareFiles(w.files, w.name) })
        PlentyDialogs.choose(this, getString(R.string.wr_share_with), w.name, choices)
    }

    /** Send to a phone nearby: the warranty with its claims and files, for their Plenty Warranty (nothing goes through a server). */
    private fun sendOnce(w: Warranty) {
        toast(R.string.wr_preparing)
        background({ WarrantyData.sendText(this, w) }) { made, problem ->
            if (made == null) {
                toast(problem ?: getString(R.string.wr_went_wrong))
                return@background
            }
            if (!made.second) toast(R.string.wr_send_without_files)
            org.plentysoftware.share.SendOnce(this, w.name.ifEmpty { getString(R.string.wr_untitled) }, made.first, shareText = detailsText(w))
        }
    }

    /** Its details as words, for an email to the shop or the maker. */
    private fun shareText(w: Warranty) {
        val text = detailsText(w)
        try {
            // not back to Plenty Warranty itself (it takes shared links for Find my product)
            startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_SUBJECT, w.name).putExtra(Intent.EXTRA_TEXT, text), w.name)
                .putExtra(Intent.EXTRA_EXCLUDE_COMPONENTS, arrayOf(android.content.ComponentName(this, MainActivity::class.java))))
        } catch (_: Exception) {
            toast(R.string.wr_no_app)
        }
    }

    private fun detailsText(w: Warranty): String {
        val lines = listOfNotNull(
            w.name,
            listOf(w.brand, w.model).filter { it.isNotEmpty() }.joinToString(" ").ifEmpty { null },
            w.serials.takeIf { it.isNotEmpty() }?.let { getString(R.string.wr_f_serials) + ": " + it.joinToString(", ") },
            w.purchaseDate.takeIf { it.isNotEmpty() }?.let { getString(R.string.wr_f_bought) + ": " + Words.dateOf(it) },
            w.vendor.takeIf { it.isNotEmpty() }?.let { getString(R.string.wr_f_store) + ": " + it },
            w.price?.let { getString(R.string.wr_f_price) + ": " + Money.format(it, w.currency.ifEmpty { prefs.currency }) },
            Words.length(this, w).takeIf { it.isNotEmpty() }?.let { getString(R.string.wr_f_length) + ": " + it },
            w.expires()?.let { getString(R.string.wr_ends_on, Words.date(it)) },
            w.url.takeIf { it.isNotEmpty() },
        )
        return lines.joinToString("\n")
    }

    companion object {
        const val EXTRA_ID = "id"
        const val EXTRA_CLAIM = "claim"
        const val NEW_CLAIM = "new"
    }
}
