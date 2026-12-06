package org.plentysoftware.warranty

import android.content.Intent
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.GridLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyBottomBar
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import java.time.YearMonth

/**
 * Plenty Warranty: Warranties, Claims, Receipts and Stats along the bottom bar; search, and chips to narrow the list,
 * in the top bar; the + button adds a warranty (or a claim, or a receipt, on those pages).
 */
class MainActivity : WarrantyBaseActivity() {
    private lateinit var topBar: PlentyTopBar
    private lateinit var bottomBar: PlentyBottomBar
    private lateinit var content: FrameLayout
    private lateinit var fab: ImageView
    private var tab = WARRANTIES
    private var query = ""
    private var claimFilter = "open"
    private var fileFilter = "receipt"
    private var sortButton: View? = null
    private val redraw: () -> Unit = { runOnUiThread { if (!isFinishing) draw() } }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        tab = savedInstanceState?.getString("tab") ?: intent.getStringExtra(EXTRA_TAB) ?: WARRANTIES
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        topBar = PlentyTopBar(this)
        content = FrameLayout(this)
        bottomBar = PlentyBottomBar(this)
        root.addView(topBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(content, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        root.addView(bottomBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        val frame = FrameLayout(this)
        frame.addView(root)
        fab = ImageView(this).apply {
            setImageResource(org.fossify.commons.R.drawable.ic_plus_vector)
            val accent = PlentyTheme.buttonColor(this@MainActivity)
            imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.onColor(accent))
            background = PlentyUi.rounded(this@MainActivity, accent, 20)
            elevation = Bits.dp(this@MainActivity, 6).toFloat()
            val p = Bits.dp(this@MainActivity, 16)
            setPadding(p, p, p, p)
            Bits.clickable(this) { add() }
        }
        frame.addView(fab, FrameLayout.LayoutParams(Bits.dp(this, 60), Bits.dp(this, 60), Gravity.BOTTOM or Gravity.END))
        PlentyUi.placeFab(fab, bottomBar)
        setContentView(frame)
        androidx.core.view.WindowCompat.setDecorFitsSystemWindows(window, false)
        // the list's order, over the Warranties page (the settings cog stays top right)
        sortButton = topBar.addAction(org.fossify.commons.R.drawable.plenty_ic_sort, getString(R.string.wr_s_sort)) { pickSort() }
        topBar.addAction(org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.wr_settings)) {
            startActivity(Intent(this, WarrantySettingsActivity::class.java))
        }
        topBar.enableSearch(getString(R.string.wr_search)) { q -> query = q; draw() }
        bottomBar.setTabs(
            listOf(
                PlentyBottomBar.Tab(WARRANTIES, R.drawable.wr_ic_shield, getString(R.string.wr_tab_warranties)),
                PlentyBottomBar.Tab(CLAIMS, R.drawable.wr_ic_claim, getString(R.string.wr_tab_claims)),
                PlentyBottomBar.Tab(RECEIPTS, R.drawable.wr_ic_receipt, getString(R.string.wr_tab_receipts)),
                PlentyBottomBar.Tab(STATS, R.drawable.wr_ic_stats, getString(R.string.wr_tab_stats)),
            ),
            tab,
        )
        bottomBar.onSelect = { id -> tab = id; draw() }
        bottomBar.onReselect = { (content.getChildAt(0) as? ScrollView)?.smoothScrollTo(0, 0) }
        handleShared(intent)
        org.plentysoftware.welcome.PlentyWelcome.maybeShow(this)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        intent.getStringExtra(EXTRA_TAB)?.let { tab = it; bottomBar.select(it) }
        handleShared(intent)
    }

    /** A receipt or photo shared from another app (the browser's PDF, the camera, an email): add it to a warranty. */
    private fun handleShared(i: Intent?) {
        if (i?.action != Intent.ACTION_SEND && i?.action != Intent.ACTION_SEND_MULTIPLE) return
        // a product's page from the browser: a new warranty, with Find my product reading it
        if (i.type?.startsWith("text/") == true) {
            val link = ProductReader.findUrl(i.getStringExtra(Intent.EXTRA_TEXT))
            i.action = null
            if (link == null) toast(R.string.wr_find_nothing_shared)
            else startActivity(Intent(this, EditActivity::class.java).putExtra(EditActivity.EXTRA_LINK, link))
            return
        }
        val uris = ArrayList<android.net.Uri>()
        @Suppress("DEPRECATION")
        (i.getParcelableExtra<android.net.Uri>(Intent.EXTRA_STREAM))?.let { uris.add(it) }
        @Suppress("DEPRECATION")
        i.getParcelableArrayListExtra<android.net.Uri>(Intent.EXTRA_STREAM)?.let { uris.addAll(it) }
        i.action = null
        if (uris.isEmpty()) return
        background({ uris.take(20).map { store.addFile(it, Attachment.RECEIPT) } }) { list, problem ->
            if (problem != null) toast(problem)
            if (!list.isNullOrEmpty()) attachTo(list)
        }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("tab", tab)
    }

    override fun onResume() {
        super.onResume()
        topBar.colour()
        bottomBar.colour()
        val page = getProperBackgroundColor()
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(page)
        content.setBackgroundColor(page)
        store.onChange(redraw)
        draw()
        WarrantySync.maybeSync(this)
        work.execute { Reminders.check(this) }
    }

    override fun onPause() {
        super.onPause()
        store.offChange(redraw)
    }

    // ---------------------------------------------------------------------------------------------- drawing

    private fun draw() {
        val all = store.all()
        when (tab) {
            CLAIMS -> {
                topBar.setTitle(getString(R.string.wr_tab_claims))
                val open = all.sumOf { it.openClaims }
                topBar.setSubtitle(resources.getQuantityString(R.plurals.wr_open_claims, open, open))
                topBar.setChips(listOf("open" to getString(R.string.wr_chip_open), "closed" to getString(R.string.wr_chip_closed), "all" to getString(R.string.wr_chip_all)), claimFilter) { claimFilter = it; draw() }
                show(claims(all))
            }
            RECEIPTS -> {
                topBar.setTitle(getString(R.string.wr_tab_receipts))
                val n = all.sumOf { w -> w.files.size + w.claims.sumOf { it.files.size } }
                topBar.setSubtitle(resources.getQuantityString(R.plurals.wr_files, n, n))
                topBar.setChips(listOf(
                    "receipt" to getString(R.string.wr_chip_receipts), "photo" to getString(R.string.wr_chip_photos),
                    "manual" to getString(R.string.wr_chip_manuals), "all" to getString(R.string.wr_chip_all_files),
                ), fileFilter) { fileFilter = it; draw() }
                show(receipts(all))
            }
            STATS -> {
                topBar.setTitle(getString(R.string.wr_tab_stats))
                topBar.setSubtitle(null)
                topBar.slot.removeAllViews()
                topBar.slot.setPadding(0, 0, 0, 0)
                show(Stats.page(this, all, prefs))
            }
            else -> {
                topBar.setTitle(getString(R.string.wr_tab_warranties))
                val live = all.count { !it.archived }
                topBar.setSubtitle(resources.getQuantityString(R.plurals.wr_count, live, live))
                topBar.setChips(FILTERS.map { it to filterName(it) }, prefs.filter) { prefs.filter = it; draw() }
                show(warranties(all))
            }
        }
        fab.contentDescription = getString(when (tab) {
            CLAIMS -> R.string.wr_add_claim
            RECEIPTS -> R.string.wr_add_receipt
            else -> R.string.wr_add_warranty
        })
        fab.visibility = if (tab == STATS) View.GONE else View.VISIBLE
        sortButton?.visibility = if (tab == WARRANTIES) View.VISIBLE else View.GONE
    }

    /** The order of the warranty list (also in Settings > Warranty list). */
    private fun pickSort() {
        val choices = WarrantySettingsActivity.sortChoices(this)
        PlentyDialogs.choose(this, getString(R.string.wr_s_sort), null, choices.map { (k, name) ->
            PlentyChoice(name) { prefs.sort = k; draw() }
        }, picked = choices.indexOfFirst { it.first == prefs.sort })
    }

    private fun show(v: View) {
        val scroll = ScrollView(this).apply {
            isFillViewport = true
            clipToPadding = false
            setPadding(Bits.dp(this@MainActivity, 14), Bits.dp(this@MainActivity, 6), Bits.dp(this@MainActivity, 14), Bits.dp(this@MainActivity, 100))
            addView(v)
        }
        val old = content.getChildAt(0) as? ScrollView
        val y = if (old?.tag == tab) old.scrollY else 0
        scroll.tag = tab
        content.removeAllViews()
        content.addView(scroll)
        if (y > 0) scroll.post { scroll.scrollTo(0, y) }
    }

    private fun column() = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }

    private fun filterName(f: String) = getString(when (f) {
        "active" -> R.string.wr_chip_active
        "soon" -> R.string.wr_chip_soon
        "ended" -> R.string.wr_chip_ended
        "lifetime" -> R.string.wr_chip_lifetime
        "household" -> R.string.wr_chip_household
        "archived" -> R.string.wr_chip_archived
        else -> R.string.wr_chip_all
    })

    /** The list on the Warranties page, after the chip and the search. */
    fun filtered(all: List<Warranty>, filter: String, q: String): List<Warranty> {
        val soon = prefs.soonDays
        return all.filter { w ->
            val s = w.status(soonDays = soon)
            when (filter) {
                "archived" -> w.archived
                "active" -> !w.archived && (s == Status.ACTIVE || s == Status.SOON || s == Status.LIFETIME)
                "soon" -> !w.archived && s == Status.SOON
                "ended" -> !w.archived && s == Status.EXPIRED
                "lifetime" -> !w.archived && s == Status.LIFETIME
                "household" -> !w.archived && (w.isHousehold || !w.isMine)
                else -> !w.archived
            } && w.matches(q)
        }.let { sorted(it) }
    }

    private fun sorted(list: List<Warranty>): List<Warranty> = when (prefs.sort) {
        "name" -> list.sortedBy { it.name.lowercase() }
        "bought" -> list.sortedByDescending { it.purchaseDate }
        "added" -> list.sortedByDescending { it.created }
        "price" -> list.sortedByDescending { it.price ?: -1.0 }
        // the ones ending soonest first, then ones already ended (latest first), then for life, then no date
        else -> list.sortedWith(compareBy<Warranty>({
            val d = it.daysLeft()
            when {
                it.lifetime -> 2
                d == null -> 3
                d < 0 -> 1
                else -> 0
            }
        }, {
            val d = it.daysLeft() ?: 0
            if (d < 0) -d else d
        }, { it.name.lowercase() }))
    }

    private fun warranties(all: List<Warranty>): View {
        val col = column()
        val list = filtered(all, prefs.filter, query)
        if (all.isEmpty()) {
            col.addView(Bits.empty(this, R.drawable.wr_ic_shield, getString(R.string.wr_empty_title), getString(R.string.wr_empty_text), getString(R.string.wr_add_warranty)) { add() })
            col.addView(Bits.button(this, getString(R.string.wr_import_title), false, org.fossify.commons.R.drawable.plenty_ic_import) {
                startActivity(Intent(this, WarrantySettingsActivity::class.java).putExtra(org.plentysoftware.settings.PlentySettingsScreen.EXTRA_PAGE, org.plentysoftware.settings.SharedPages.YOUR_DATA))
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { gravity = Gravity.CENTER_HORIZONTAL })
            return col
        }
        if (list.isEmpty()) {
            col.addView(Bits.empty(this, org.fossify.commons.R.drawable.ic_search_vector, getString(R.string.wr_nothing_here), getString(R.string.wr_nothing_here_text), null, null))
            return col
        }
        // ending soon gets its own heading on the full list, so it can't be missed
        val soon = prefs.soonDays
        if (prefs.filter == "all" && query.isEmpty() && prefs.sort == "ends") {
            val ending = list.filter { it.status(soonDays = soon) == Status.SOON }
            val ended = list.filter { it.status(soonDays = soon) == Status.EXPIRED }
            val rest = list - ending.toSet() - ended.toSet()
            if (ending.isNotEmpty()) {
                col.addView(Bits.label(this, getString(R.string.wr_heading_soon)))
                ending.forEach { col.addView(card(it)) }
            }
            if (rest.isNotEmpty()) {
                col.addView(Bits.label(this, getString(R.string.wr_heading_covered)))
                rest.forEach { col.addView(card(it)) }
            }
            if (ended.isNotEmpty()) {
                col.addView(Bits.label(this, getString(R.string.wr_heading_ended)))
                ended.forEach { col.addView(card(it)) }
            }
        } else list.forEach { col.addView(card(it)) }
        return col
    }

    private fun card(w: Warranty) = Bits.warrantyCard(this, w, prefs.soonDays) { open(w) }

    private fun open(w: Warranty, claim: String? = null) =
        startActivity(Intent(this, WarrantyActivity::class.java).putExtra(WarrantyActivity.EXTRA_ID, w.id).putExtra(WarrantyActivity.EXTRA_CLAIM, claim))

    private fun claims(all: List<Warranty>): View {
        val col = column()
        val rows = all.flatMap { w -> w.claims.map { w to it } }
            .filter { (w, c) ->
                when (claimFilter) {
                    "open" -> c.isOpen
                    "closed" -> !c.isOpen
                    else -> true
                } && (query.isEmpty() || w.matches(query))
            }
            .sortedWith(compareBy<Pair<Warranty, Claim>> { !it.second.isOpen }.thenByDescending { it.second.date })
        if (rows.isEmpty()) {
            col.addView(Bits.empty(this, R.drawable.wr_ic_claim, getString(if (claimFilter == "open") R.string.wr_no_open_claims else R.string.wr_no_claims),
                getString(R.string.wr_no_claims_text), getString(R.string.wr_add_claim)) { add() })
            return col
        }
        for ((w, c) in rows) {
            val sub = listOfNotNull(Words.dateOf(c.date), c.number.ifEmpty { null }, c.description.lineSequence().firstOrNull()?.take(80)?.ifEmpty { null }).joinToString(" · ")
            col.addView(Bits.row(this, R.drawable.wr_ic_claim, w.name, sub, Bits.pill(this, Words.claimStatus(this, c.status), Words.claimColour(c.status))) { open(w, c.id) })
        }
        return col
    }

    private fun receipts(all: List<Warranty>): View {
        val col = column()
        val items = all.flatMap { w -> (w.files + w.claims.flatMap { it.files }).map { w to it } }
            .filter { (w, a) -> (fileFilter == "all" || a.kind == fileFilter) && (query.isEmpty() || w.matches(query) || a.name.contains(query, true)) }
            .sortedByDescending { it.first.purchaseDate }
        if (items.isEmpty()) {
            col.addView(Bits.empty(this, R.drawable.wr_ic_receipt, getString(R.string.wr_no_receipts), getString(R.string.wr_no_receipts_text), getString(R.string.wr_add_receipt)) { add() })
            return col
        }
        // two (or more, on a wide screen) across: a picture of each, with what it's for under it
        val across = (resources.configuration.screenWidthDp / 170).coerceIn(2, 5)
        val grid = GridLayout(this).apply { columnCount = across }
        val gap = Bits.dp(this, 5)
        for ((w, a) in items) {
            val tile = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                PlentyUi.card(this)
                setPadding(gap, gap, gap, Bits.dp(this@MainActivity, 8))
            }
            val pic = FrameLayout(this).apply {
                background = PlentyUi.rounded(this@MainActivity, Bits.tint(w.name), 12)
                clipToOutline = true
            }
            val img = ImageView(this).apply {
                scaleType = ImageView.ScaleType.CENTER_INSIDE
                setImageResource(if (a.isPdf) org.fossify.commons.R.drawable.ic_file_pdf else if (a.isImage) org.fossify.commons.R.drawable.ic_file_jpg else org.fossify.commons.R.drawable.ic_file_generic)
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }
            pic.addView(img, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
            if (a.isImage) work.execute {
                val b = store.thumb(a, 360)
                if (b != null) runOnUiThread { img.scaleType = ImageView.ScaleType.CENTER_CROP; img.setImageBitmap(b) }
            }
            tile.addView(pic, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Bits.dp(this, 120)))
            tile.addView(PlentyUi.text(this, w.name, 0.9f, bold = true).apply { maxLines = 1; ellipsize = android.text.TextUtils.TruncateAt.END; setPadding(Bits.dp(this@MainActivity, 4), Bits.dp(this@MainActivity, 6), 0, 0) })
            tile.addView(PlentyUi.text(this, Words.fileKind(this, a.kind) + " · " + a.name, 0.75f).apply { alpha = 0.7f; maxLines = 1; ellipsize = android.text.TextUtils.TruncateAt.MIDDLE; setPadding(Bits.dp(this@MainActivity, 4), 0, 0, 0) })
            tile.contentDescription = "${Words.fileKind(this, a.kind)}, ${a.name}, ${w.name}"
            Bits.clickable(tile) { openFile(a) }
            tile.setOnLongClickListener {
                PlentyDialogs.choose(this, a.name, w.name, listOf(
                    PlentyChoice(getString(R.string.wr_open)) { openFile(a) },
                    PlentyChoice(getString(R.string.wr_share)) { shareFiles(listOf(a), a.name) },
                    PlentyChoice(getString(R.string.wr_go_to_warranty)) { open(w) },
                ))
                true
            }
            grid.addView(tile, GridLayout.LayoutParams(GridLayout.spec(GridLayout.UNDEFINED), GridLayout.spec(GridLayout.UNDEFINED, 1f)).apply {
                width = 0
                setMargins(gap, gap, gap, gap)
            })
        }
        col.addView(grid)
        return col
    }

    // ---------------------------------------------------------------------------------------------- adding

    private fun add() {
        when (tab) {
            CLAIMS -> pickWarranty(getString(R.string.wr_claim_for)) { w -> open(w, WarrantyActivity.NEW_CLAIM) }
            RECEIPTS -> addFiles(Attachment.RECEIPT) { attachTo(it) }
            else -> startActivity(Intent(this, EditActivity::class.java))
        }
    }

    /** Files in hand: onto one of your warranties, or a new one made from them. */
    private fun attachTo(files: List<Attachment>) {
        val editable = store.all().filter { !it.viewOnly && !it.archived }.sortedByDescending { it.updated }
        val choices = ArrayList<PlentyChoice>()
        choices.add(PlentyChoice(getString(R.string.wr_new_warranty_from_file), getString(R.string.wr_new_warranty_from_file_info)) {
            startActivity(Intent(this, EditActivity::class.java).putExtra(EditActivity.EXTRA_FILES, org.json.JSONArray(files.map { it.toJson() }).toString()))
        })
        editable.take(30).forEach { w ->
            choices.add(PlentyChoice(w.name.ifEmpty { getString(R.string.wr_untitled) }, listOf(w.brand, w.model).filter { it.isNotEmpty() }.joinToString(" ").ifEmpty { null }) {
                val now = store.get(w.id) ?: return@PlentyChoice
                store.save(now.copy(files = now.files + files))
                toast(R.string.wr_added_to_warranty)
                open(now)
            })
        }
        PlentyDialogs.choose(this, getString(R.string.wr_which_warranty), null, choices)
    }

    private fun pickWarranty(title: String, then: (Warranty) -> Unit) {
        val list = store.all().filter { !it.viewOnly }.sortedBy { it.name.lowercase() }
        if (list.isEmpty()) {
            toast(R.string.wr_add_warranty_first)
            return
        }
        PlentyDialogs.choose(this, title, null, list.take(60).map { w ->
            PlentyChoice(w.name.ifEmpty { getString(R.string.wr_untitled) }, Words.left(this, w)) { then(w) }
        })
    }

    companion object {
        const val EXTRA_TAB = "tab"
        const val WARRANTIES = "warranties"
        const val CLAIMS = "claims"
        const val RECEIPTS = "receipts"
        const val STATS = "stats"
        val FILTERS = listOf("all", "soon", "active", "ended", "lifetime", "household", "archived")
    }
}

/** The Stats page: how many, how much, what's ending when, and by what. */
object Stats {
    fun page(a: WarrantyBaseActivity, all: List<Warranty>, prefs: WarrantyPrefs): View {
        val col = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        val live = all.filter { !it.archived }
        if (live.isEmpty()) {
            col.addView(Bits.empty(a, R.drawable.wr_ic_stats, a.getString(R.string.wr_stats_empty), a.getString(R.string.wr_stats_empty_text), null, null))
            return col
        }
        val soon = prefs.soonDays
        val by = live.groupBy { it.status(soonDays = soon) }
        // four numbers across the top
        val tiles = GridLayout(a).apply { columnCount = 2 }
        fun tile(n: Int, what: String, colour: Int) {
            val t = LinearLayout(a).apply {
                orientation = LinearLayout.VERTICAL
                PlentyUi.card(this)
                setPadding(Bits.dp(a, 14), Bits.dp(a, 12), Bits.dp(a, 14), Bits.dp(a, 12))
                addView(PlentyUi.text(a, n.toString(), 1.9f, color = PlentyTheme.readableAccent(colour, PlentyUi.cardColor(a), PlentyTheme.highContrast(a)), bold = true))
                addView(PlentyUi.text(a, what, 0.85f).apply { alpha = 0.8f })
                contentDescription = "$n $what"
            }
            tiles.addView(t, GridLayout.LayoutParams(GridLayout.spec(GridLayout.UNDEFINED), GridLayout.spec(GridLayout.UNDEFINED, 1f)).apply {
                width = 0
                setMargins(Bits.dp(a, 4), Bits.dp(a, 4), Bits.dp(a, 4), Bits.dp(a, 4))
            })
        }
        tile((by[Status.ACTIVE]?.size ?: 0) + (by[Status.LIFETIME]?.size ?: 0), a.getString(R.string.wr_stat_covered), Words.colour(Status.ACTIVE))
        tile(by[Status.SOON]?.size ?: 0, a.getString(R.string.wr_stat_soon), Words.colour(Status.SOON))
        tile(by[Status.EXPIRED]?.size ?: 0, a.getString(R.string.wr_stat_ended), Words.colour(Status.EXPIRED))
        tile(live.sumOf { it.openClaims }, a.getString(R.string.wr_stat_open_claims), Words.claimColour(Claim.SUBMITTED))
        col.addView(tiles)

        // what's still covered is worth...
        val covered = live.filter { val s = it.status(soonDays = soon); s == Status.ACTIVE || s == Status.SOON || s == Status.LIFETIME }
        val worth = covered.filter { it.price != null }.groupBy { it.currency.ifEmpty { prefs.currency } }.mapValues { (_, l) -> l.sumOf { it.price ?: 0.0 } }
        if (worth.isNotEmpty()) {
            col.addView(Bits.label(a, a.getString(R.string.wr_stat_worth)))
            col.addView(Bits.card(a, vertical = true) {
                worth.entries.sortedByDescending { it.value }.forEach { (cur, sum) -> addView(PlentyUi.text(a, Money.format(sum, cur), 1.5f, bold = true)) }
                addView(PlentyUi.text(a, a.getString(R.string.wr_stat_worth_info), 0.85f).apply { alpha = 0.75f })
            })
        }

        // the next 12 months: how many end in each
        val now = YearMonth.from(Dates.today())
        val months = (0 until 12).map { now.plusMonths(it.toLong()) }
        val counts = months.map { m -> live.count { w -> w.expires()?.let { YearMonth.from(it) } == m } }
        col.addView(Bits.label(a, a.getString(R.string.wr_stat_ending_year)))
        col.addView(Bits.card(a, vertical = true) {
            addView(bars(a, months.map { it.month.getDisplayName(java.time.format.TextStyle.SHORT, java.util.Locale.getDefault()) }, counts))
        })

        fun groupCard(title: String, groups: Map<String, Int>) {
            if (groups.isEmpty()) return
            col.addView(Bits.label(a, title))
            col.addView(Bits.card(a, vertical = true) {
                val top = groups.entries.sortedByDescending { it.value }.take(8)
                val max = top.maxOf { it.value }.coerceAtLeast(1)
                top.forEach { (k, n) -> addView(barRow(a, k, n, max)) }
            })
        }
        groupCard(a.getString(R.string.wr_stat_by_category), live.groupingBy { it.category.ifEmpty { a.getString(R.string.wr_no_category) } }.eachCount())
        groupCard(a.getString(R.string.wr_stat_by_store), live.filter { it.vendor.isNotEmpty() }.groupingBy { it.vendor }.eachCount())
        groupCard(a.getString(R.string.wr_stat_by_whose), live.groupingBy { if (it.isMine) (if (it.isHousehold) a.getString(R.string.wr_household) else a.getString(R.string.wr_yours)) else it.owner }.eachCount())
        val claims = all.flatMap { it.claims }
        groupCard(a.getString(R.string.wr_stat_claims), claims.groupingBy { Words.claimStatus(a, it.status) }.eachCount())
        col.addView(PlentyUi.text(a, a.resources.getQuantityString(R.plurals.wr_stat_archived, all.size - live.size, all.size - live.size), 0.85f).apply {
            alpha = 0.7f
            setPadding(Bits.dp(a, 6), Bits.dp(a, 14), 0, 0)
        })
        return col
    }

    private fun barRow(a: WarrantyBaseActivity, label: String, n: Int, max: Int): View = LinearLayout(a).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        setPadding(0, Bits.dp(a, 4), 0, Bits.dp(a, 4))
        addView(PlentyUi.text(a, label, 0.9f).apply { maxLines = 1; ellipsize = android.text.TextUtils.TruncateAt.END }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 0.42f))
        val track = FrameLayout(a)
        val bar = View(a).apply { background = PlentyUi.rounded(a, PlentyTheme.buttonColor(a), 6) }
        track.addView(bar, FrameLayout.LayoutParams(0, Bits.dp(a, 12), Gravity.CENTER_VERTICAL))
        track.post { bar.layoutParams = (bar.layoutParams as FrameLayout.LayoutParams).apply { width = (track.width * n / max.toFloat()).toInt().coerceAtLeast(Bits.dp(a, 6)) } }
        addView(track, LinearLayout.LayoutParams(0, Bits.dp(a, 16), 0.48f))
        addView(PlentyUi.text(a, n.toString(), 0.9f, bold = true).apply { gravity = Gravity.END }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 0.1f))
        contentDescription = "$label: $n"
    }

    /** Columns for the months ahead, the count over each. */
    private fun bars(a: WarrantyBaseActivity, labels: List<String>, counts: List<Int>): View {
        val max = (counts.maxOrNull() ?: 0).coerceAtLeast(1)
        val h = Bits.dp(a, 90)
        return LinearLayout(a).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.BOTTOM
            labels.forEachIndexed { i, l ->
                val n = counts[i]
                val c = LinearLayout(a).apply {
                    orientation = LinearLayout.VERTICAL
                    gravity = Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL
                    addView(TextView(a).apply {
                        text = if (n > 0) n.toString() else ""
                        textSize = 11f
                        setTextColor(a.getProperTextColor())
                        gravity = Gravity.CENTER
                    })
                    addView(View(a).apply { background = PlentyUi.rounded(a, if (n > 0) PlentyTheme.buttonColor(a) else PlentyTheme.mix(a.getProperTextColor(), PlentyUi.cardColor(a), 0.85f), 4) },
                        LinearLayout.LayoutParams(Bits.dp(a, 14), (h * n / max).coerceAtLeast(Bits.dp(a, 3))))
                    addView(TextView(a).apply {
                        text = l
                        textSize = 10f
                        alpha = 0.75f
                        setTextColor(a.getProperTextColor())
                        gravity = Gravity.CENTER
                    })
                    contentDescription = "$l: $n"
                }
                addView(c, LinearLayout.LayoutParams(0, h + Bits.dp(a, 36), 1f))
            }
        }
    }
}
