package org.plentysoftware.warranty

import android.app.DatePickerDialog
import android.os.Bundle
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.ArrayAdapter
import android.widget.AutoCompleteTextView
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.json.JSONArray
import org.plentysoftware.connect.Connect
import org.plentysoftware.share.ShareSheet
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import java.time.LocalDate

/** Form fields in the Plenty look: a label over a rounded box. */
object Form {
    /** [fill]: the box's colour (inside a card: the page's colour, so the box stands out). */
    fun field(a: WarrantyBaseActivity, label: String, value: String, type: Int = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES, lines: Int = 1, hint: String? = null, suggest: List<String> = emptyList(), fill: Int = PlentyUi.cardColor(a)): Pair<View, EditText> {
        val box = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL; setPadding(0, Bits.dp(a, 6), 0, Bits.dp(a, 6)) }
        box.addView(PlentyUi.text(a, label, 0.85f, bold = true).apply { setPadding(Bits.dp(a, 4), 0, 0, Bits.dp(a, 4)) })
        val e: EditText = if (suggest.isNotEmpty()) AutoCompleteTextView(a).apply {
            setAdapter(ArrayAdapter(a, android.R.layout.simple_dropdown_item_1line, suggest.distinct().sorted()))
            threshold = 1
        } else EditText(a)
        e.setText(value)
        e.inputType = type or if (lines > 1) InputType.TYPE_TEXT_FLAG_MULTI_LINE else 0
        if (lines > 1) {
            e.minLines = lines
            e.gravity = Gravity.TOP or Gravity.START
        } else e.isSingleLine = true
        e.hint = hint
        e.contentDescription = label
        e.setTextColor(a.getProperTextColor())
        // hints that read at 4.5:1 on the box's own colour (WCAG 2.2 AA)
        PlentyUi.readableHint(e, fill)
        if (lines == 1) e.imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_NEXT
        e.background = PlentyUi.rounded(a, fill, 14, stroke = PlentyTheme.mix(a.getProperTextColor(), fill, 0.8f))
        e.setPadding(Bits.dp(a, 14), Bits.dp(a, 12), Bits.dp(a, 14), Bits.dp(a, 12))
        e.minHeight = Bits.dp(a, 52)
        box.addView(e, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        return box to e
    }

    /** A date, picked from a calendar; tapping again clears it when [clearable]. */
    fun date(a: WarrantyBaseActivity, label: String, initial: String, clearable: Boolean, fill: Int = PlentyUi.cardColor(a), onSet: (String) -> Unit): View {
        var value = initial
        val box = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL; setPadding(0, Bits.dp(a, 6), 0, Bits.dp(a, 6)) }
        box.addView(PlentyUi.text(a, label, 0.85f, bold = true).apply { setPadding(Bits.dp(a, 4), 0, 0, Bits.dp(a, 4)) })
        val shown = TextView(a).apply {
            textSize = 16f
            setTextColor(a.getProperTextColor())
            minHeight = Bits.dp(a, 52)
            gravity = Gravity.CENTER_VERTICAL
            setPadding(Bits.dp(a, 14), 0, Bits.dp(a, 14), 0)
            background = PlentyUi.rounded(a, fill, 14, stroke = PlentyTheme.mix(a.getProperTextColor(), fill, 0.8f))
        }
        fun show() {
            shown.text = Words.dateOf(value).ifEmpty { a.getString(R.string.wr_pick_date) }
            shown.alpha = if (value.isEmpty()) 0.6f else 1f
            shown.contentDescription = "$label: ${shown.text}"
        }
        show()
        Bits.clickable(shown) {
            val d = Dates.parse(value) ?: Dates.today()
            val dlg = DatePickerDialog(a, { _, y, m, day ->
                value = LocalDate.of(y, m + 1, day).toString()
                onSet(value)
                show()
            }, d.year, d.monthValue - 1, d.dayOfMonth)
            // weeks start on the day Settings > Format says
            dlg.datePicker.firstDayOfWeek = org.plentysoftware.theme.PlentyRegion.firstDayOfWeek(a)
            if (clearable && value.isNotEmpty()) dlg.setButton(DatePickerDialog.BUTTON_NEUTRAL, a.getString(R.string.wr_clear)) { _, _ ->
                value = ""
                onSet(value)
                show()
            }
            dlg.show()
        }
        box.addView(shown, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        return box
    }

    fun row(a: WarrantyBaseActivity, vararg views: View): View = LinearLayout(a).apply {
        orientation = LinearLayout.HORIZONTAL
        views.forEachIndexed { i, v ->
            addView(v, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { if (i > 0) marginStart = Bits.dp(a, 10) })
        }
    }

    fun list(s: String): List<String> = s.split(',', '\n', ';').map { it.trim() }.filter { it.isNotEmpty() }.distinct()
}

/** Adding a warranty, or changing one: what it is, when and where it was bought, how long it's covered, its files. */
class EditActivity : WarrantyBaseActivity() {
    private lateinit var topBar: PlentyTopBar
    private lateinit var scroll: ScrollView
    private var w = Warranty()
    private var isNew = true
    private var place = ShareSheet.Place.ACCOUNT
    private val fields = HashMap<String, EditText>()
    private var lengthChoice = "12m"
    /** Find my product: open (a new warranty) or folded away (changing one), the link, and how it went. */
    private var findOpen = true
    private var findLink = ""
    private var findStatus = ""
    private var finding = false
    /** The length was picked by hand: Find my product leaves it alone. */
    private var lengthTouched = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val id = intent.getStringExtra(EXTRA_ID)
        val existing = id?.let { store.get(it) }
        isNew = existing == null
        val newMonths = prefs.newMonths(Connect.client(this).isJoined)
        w = existing ?: Warranty(
            purchaseDate = Dates.today().toString(),
            currency = prefs.currency,
            // the usual length: yours, or the household's (Settings > New warranties), or 1 year
            years = newMonths / 12, months = newMonths % 12,
            share = if (prefs.newPlace == "household") "household" else "private",
            phoneOnly = prefs.newPlace == "phone",
            files = intent.getStringExtra(EXTRA_FILES)?.let { s -> try { JSONArray(s).objects().map(Attachment::fromJson) } catch (_: Exception) { null } }.orEmpty(),
        )
        savedInstanceState?.getString("w")?.let { s -> try { w = Warranty.fromJson(org.json.JSONObject(s)) } catch (_: Exception) {} }
        findOpen = savedInstanceState?.getBoolean("findOpen") ?: isNew
        findLink = savedInstanceState?.getString("findLink") ?: intent.getStringExtra(EXTRA_LINK).orEmpty()
        lengthTouched = savedInstanceState?.getBoolean("lengthTouched") ?: !isNew
        if (w.viewOnly) {
            finish()
            return
        }
        place = when {
            w.phoneOnly -> ShareSheet.Place.DEVICE
            org.plentysoftware.share.Sharing.isShared(w.share) -> ShareSheet.Place.FAMILY
            else -> ShareSheet.Place.ACCOUNT
        }
        lengthChoice = lengthKey(w)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        topBar = PlentyTopBar(this)
        topBar.showBack { leave() }
        topBar.setTitle(getString(if (isNew) R.string.wr_add_warranty else R.string.wr_edit_warranty))
        topBar.addAction(org.fossify.commons.R.drawable.ic_check_vector, getString(R.string.wr_save)) { save() }
        scroll = ScrollView(this)
        root.addView(topBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        androidx.core.view.WindowCompat.setDecorFitsSystemWindows(window, false)
        androidx.core.view.ViewCompat.setOnApplyWindowInsetsListener(scroll) { v, insets ->
            val b = insets.getInsets(androidx.core.view.WindowInsetsCompat.Type.navigationBars() or androidx.core.view.WindowInsetsCompat.Type.ime()).bottom
            v.setPadding(Bits.dp(this, 16), Bits.dp(this, 8), Bits.dp(this, 16), b + Bits.dp(this, 24))
            insets
        }
        draw()
        // a product link shared from the browser: read it straight away
        // (only out on the internet: a link from another app never sends the app into your home network)
        if (savedInstanceState == null && intent.getStringExtra(EXTRA_LINK) != null) scroll.post { findProduct(shared = true) }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("w", read().toJson().toString())
        outState.putBoolean("findOpen", findOpen)
        outState.putString("findLink", currentLink())
        outState.putBoolean("lengthTouched", lengthTouched)
    }

    override fun onResume() {
        super.onResume()
        topBar.colour()
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(getProperBackgroundColor())
        scroll.setBackgroundColor(getProperBackgroundColor())
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() = leave()

    private fun lengthKey(x: Warranty) = when {
        x.lifetime -> "life"
        x.expiresOn.isNotEmpty() -> "date"
        x.days == 0 && x.years == 0 && x.months in listOf(3, 6) -> "${x.months}m"
        x.days == 0 && x.months == 0 && x.years in listOf(1, 2, 3, 5) -> "${x.years * 12}m"
        x.days == 0 && x.years * 12 + x.months == 12 -> "12m"
        x.years == 0 && x.months == 0 && x.days == 0 -> "none"
        else -> "custom"
    }

    private fun all(): List<Warranty> = store.all()

    /** A section of the form: its name, then its fields together on one card. */
    private fun section(col: LinearLayout, title: String, build: LinearLayout.() -> Unit) {
        col.addView(Bits.label(this, title))
        col.addView(Bits.card(this, vertical = true) {
            setPadding(Bits.dp(this@EditActivity, 14), Bits.dp(this@EditActivity, 8), Bits.dp(this@EditActivity, 14), Bits.dp(this@EditActivity, 12))
            build()
        })
    }

    private fun draw() {
        val col = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val others = all()
        val inCard = getProperBackgroundColor()
        val text = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        val plain = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        fun LinearLayout.add(key: String, f: Pair<View, EditText>) {
            fields[key] = f.second
            addView(f.first)
        }

        col.addView(findCard())
        if (isNew) col.addView(PlentyUi.text(this, getString(R.string.wr_only_name), 0.85f).apply {
            alpha = 0.75f
            setPadding(Bits.dp(this@EditActivity, 6), Bits.dp(this@EditActivity, 10), Bits.dp(this@EditActivity, 6), 0)
        })

        section(col, getString(R.string.wr_what)) {
            add("name", Form.field(this@EditActivity, getString(R.string.wr_f_name), w.name, text or InputType.TYPE_TEXT_FLAG_CAP_WORDS, hint = getString(R.string.wr_f_name_hint), fill = inCard))
            val brand = Form.field(this@EditActivity, getString(R.string.wr_f_brand), w.brand, text or InputType.TYPE_TEXT_FLAG_CAP_WORDS, suggest = others.map { it.brand }.filter { it.isNotEmpty() }, fill = inCard)
            val model = Form.field(this@EditActivity, getString(R.string.wr_f_model), w.model, plain, fill = inCard)
            fields["brand"] = brand.second
            fields["model"] = model.second
            addView(Form.row(this@EditActivity, brand.first, model.first))
            add("serials", Form.field(this@EditActivity, getString(R.string.wr_f_serials), w.serials.joinToString(", "), plain or InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS, hint = getString(R.string.wr_f_serials_hint), fill = inCard))
            add("category", Form.field(this@EditActivity, getString(R.string.wr_f_category), w.category, text, suggest = others.map { it.category }.filter { it.isNotEmpty() } + resources.getStringArray(R.array.wr_categories).toList(), fill = inCard))
        }

        section(col, getString(R.string.wr_when_where)) {
            addView(Form.date(this@EditActivity, getString(R.string.wr_f_bought), w.purchaseDate, clearable = true, fill = inCard) { w = read().copy(purchaseDate = it); drawEnds() })
            add("vendor", Form.field(this@EditActivity, getString(R.string.wr_f_store), w.vendor, text or InputType.TYPE_TEXT_FLAG_CAP_WORDS, suggest = others.map { it.vendor }.filter { it.isNotEmpty() }, fill = inCard))
            val price = Form.field(this@EditActivity, getString(R.string.wr_f_price), w.price?.let { "%.2f".format(it) }.orEmpty(), InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL, fill = inCard)
            val cur = Form.field(this@EditActivity, getString(R.string.wr_f_currency), w.currency.ifEmpty { prefs.currency }, InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS, fill = inCard)
            fields["price"] = price.second
            fields["currency"] = cur.second
            cur.second.filters = arrayOf(android.text.InputFilter.LengthFilter(3), android.text.InputFilter.AllCaps())
            addView(LinearLayout(this@EditActivity).apply {
                addView(price.first, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 2f))
                addView(cur.first, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = Bits.dp(this@EditActivity, 10) })
            })
        }

        section(col, getString(R.string.wr_cover)) {
            val lengths = listOf("3m", "6m", "12m", "24m", "36m", "60m", "life", "custom", "date", "none")
            addView(Bits.flow(this@EditActivity, lengths.map { k ->
                Bits.chip(this@EditActivity, lengthName(k), k == lengthChoice) {
                    w = read()
                    lengthChoice = k
                    lengthTouched = true
                    w = when (k) {
                        "life" -> w.copy(lifetime = true, expiresOn = "")
                        "none" -> w.copy(lifetime = false, years = 0, months = 0, days = 0, expiresOn = "")
                        "custom" -> w.copy(lifetime = false, expiresOn = "")
                        "date" -> w.copy(lifetime = false, years = 0, months = 0, days = 0, expiresOn = w.expires()?.toString() ?: Dates.today().plusYears(1).toString())
                        else -> k.removeSuffix("m").toInt().let { m -> w.copy(lifetime = false, years = m / 12, months = m % 12, days = 0, expiresOn = "") }
                    }
                    draw()
                }
            }).apply { setPadding(0, Bits.dp(this@EditActivity, 6), 0, Bits.dp(this@EditActivity, 2)) })
            if (lengthChoice == "custom") {
                val y = Form.field(this@EditActivity, getString(R.string.wr_f_years), w.years.takeIf { it > 0 }?.toString().orEmpty(), InputType.TYPE_CLASS_NUMBER, fill = inCard)
                val m = Form.field(this@EditActivity, getString(R.string.wr_f_months), w.months.takeIf { it > 0 }?.toString().orEmpty(), InputType.TYPE_CLASS_NUMBER, fill = inCard)
                val d = Form.field(this@EditActivity, getString(R.string.wr_f_days), w.days.takeIf { it > 0 }?.toString().orEmpty(), InputType.TYPE_CLASS_NUMBER, fill = inCard)
                fields["years"] = y.second
                fields["months"] = m.second
                fields["days"] = d.second
                addView(Form.row(this@EditActivity, y.first, m.first, d.first))
            } else listOf("years", "months", "days").forEach { fields.remove(it) }
            if (lengthChoice == "date") addView(Form.date(this@EditActivity, getString(R.string.wr_f_ends), w.expiresOn, clearable = false, fill = inCard) { w = read().copy(expiresOn = it); drawEnds() })
            endsLine = PlentyUi.text(this@EditActivity, "", 0.9f, bold = true).apply { setPadding(Bits.dp(this@EditActivity, 4), Bits.dp(this@EditActivity, 8), 0, Bits.dp(this@EditActivity, 4)) }
            addView(endsLine)
            add("type", Form.field(this@EditActivity, getString(R.string.wr_f_type), w.type, text, hint = getString(R.string.wr_f_type_hint), suggest = resources.getStringArray(R.array.wr_types).toList() + others.map { it.type }.filter { it.isNotEmpty() }, fill = inCard))
            addView(PlentyUi.text(this@EditActivity, getString(R.string.wr_acl_note), 0.8f).apply { alpha = 0.7f; setPadding(Bits.dp(this@EditActivity, 4), Bits.dp(this@EditActivity, 6), 0, 0) })
        }

        // files are cards of their own, so they sit straight under their heading
        col.addView(Bits.label(this, getString(R.string.wr_files)))
        w.files.forEach { a ->
            col.addView(Bits.row(this, if (a.isImage) org.fossify.commons.R.drawable.ic_file_jpg else if (a.isPdf) org.fossify.commons.R.drawable.ic_file_pdf else org.fossify.commons.R.drawable.ic_file_generic,
                a.name, Words.fileKind(this, a.kind),
                PlentyUi.iconButton(this, org.fossify.commons.R.drawable.ic_cross_vector, getString(R.string.wr_remove_file), getProperTextColor()) {
                    w = read().let { x -> x.copy(files = x.files.filter { it.id != a.id }, cover = if (x.cover == a.id) "" else x.cover) }
                    draw()
                }) { openFile(a) })
        }
        col.addView(Bits.flow(this, Attachment.KINDS.map { k ->
            Bits.chip(this, getString(R.string.wr_add_x, Words.fileKind(this, k).lowercase()), false) {
                w = read()
                addFiles(k) { list ->
                    w = read().let { x -> x.copy(files = x.files + list, cover = x.cover.ifEmpty { list.firstOrNull { it.kind == Attachment.PHOTO && it.isImage }?.id.orEmpty() }) }
                    draw()
                }
            }
        }).apply { setPadding(0, Bits.dp(this@EditActivity, 6), 0, 0) })

        section(col, getString(R.string.wr_more_details)) {
            add("tags", Form.field(this@EditActivity, getString(R.string.wr_f_tags), w.tags.joinToString(", "), text, hint = getString(R.string.wr_f_tags_hint), fill = inCard))
            add("url", Form.field(this@EditActivity, getString(R.string.wr_f_url), w.url, InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI, hint = "https://", fill = inCard))
            add("notes", Form.field(this@EditActivity, getString(R.string.wr_f_notes), w.notes, text, lines = 3, fill = inCard))
        }

        // where it's kept (only the owner picks)
        if (w.isMine) {
            col.addView(Bits.label(this, getString(R.string.wr_kept)))
            col.addView(Bits.row(this, org.fossify.commons.R.drawable.ic_people_vector, placeName(), getString(R.string.wr_kept_info)) {
                w = read()
                ShareSheet.show(this, w.name.ifEmpty { getString(R.string.wr_untitled) }, w.share, place, allowDevice = true) { share, p ->
                    place = p
                    w = w.copy(share = if (p == ShareSheet.Place.DEVICE) "private" else share, phoneOnly = p == ShareSheet.Place.DEVICE)
                    draw()
                }
            })
        }

        col.addView(Bits.button(this, getString(R.string.wr_save), true, org.fossify.commons.R.drawable.ic_check_vector) { save() },
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@EditActivity, 24) })

        val y = scroll.scrollY
        scroll.removeAllViews()
        scroll.addView(col)
        drawEnds()
        scroll.post { scroll.scrollTo(0, y) }
        // no box is picked for you: Find my product is at the top, the name just under it
    }

    // ---------------------------------------------------------------------------------------------- find my product

    private var linkField: EditText? = null

    private fun currentLink() = linkField?.text?.toString()?.trim() ?: findLink

    /** Find my product: a shop's page for it, and the details read from it. Folded away when changing a warranty. */
    private fun findCard(): View = Bits.card(this, vertical = true) {
        val a = this@EditActivity
        setPadding(Bits.dp(a, 14), Bits.dp(a, 12), Bits.dp(a, 14), Bits.dp(a, 14))
        val head = LinearLayout(a).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(android.widget.ImageView(a).apply {
                setImageResource(org.fossify.commons.R.drawable.ic_search_vector)
                imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.readableAccent(PlentyTheme.buttonColor(a), PlentyUi.cardColor(a), PlentyTheme.highContrast(a)))
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }, LinearLayout.LayoutParams(Bits.dp(a, 24), Bits.dp(a, 24)).apply { marginEnd = Bits.dp(a, 12) })
            val words = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
            words.addView(PlentyUi.text(a, getString(R.string.wr_find_title), 1.05f, bold = true))
            words.addView(PlentyUi.text(a, getString(if (findOpen) R.string.wr_find_info else R.string.wr_find_folded), 0.85f).apply { alpha = 0.75f })
            addView(words, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            if (!findOpen) addView(android.widget.ImageView(a).apply {
                setImageResource(org.fossify.commons.R.drawable.ic_chevron_down_vector)
                imageTintList = android.content.res.ColorStateList.valueOf(getProperTextColor())
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }, LinearLayout.LayoutParams(Bits.dp(a, 24), Bits.dp(a, 24)))
            ViewCompatHeading.set(this, getString(R.string.wr_find_title))
        }
        addView(head)
        if (!findOpen) {
            Bits.clickable(this) { w = read(); findOpen = true; draw() }
            contentDescription = getString(R.string.wr_find_title) + ". " + getString(R.string.wr_find_folded)
            return@card
        }
        val link = Form.field(a, getString(R.string.wr_find_link), findLink, InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI, hint = getString(R.string.wr_find_link_hint), fill = getProperBackgroundColor())
        linkField = link.second
        link.second.imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_SEARCH
        link.second.setOnEditorActionListener { _, action, _ ->
            if (action == android.view.inputmethod.EditorInfo.IME_ACTION_SEARCH) { findProduct(); true } else false
        }
        addView(link.first, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(a, 6) })
        val fill = Bits.button(a, getString(if (finding) R.string.wr_find_reading else R.string.wr_find_go), true, org.fossify.commons.R.drawable.ic_search_vector) { findProduct() }
        fill.isEnabled = !finding
        fill.alpha = if (finding) 0.6f else 1f
        val paste = Bits.button(a, getString(R.string.wr_find_paste), false, org.fossify.commons.R.drawable.ic_copy_vector) { pasteLink() }
        addView(Form.row(a, fill, paste), LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(a, 8) })
        if (findStatus.isNotEmpty()) addView(PlentyUi.text(a, findStatus, 0.9f).apply {
            setPadding(Bits.dp(a, 4), Bits.dp(a, 10), Bits.dp(a, 4), 0)
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        })
        addView(TextView(a).apply {
            text = getString(R.string.wr_find_search)
            textSize = 14f
            setTextColor(PlentyTheme.readableAccent(PlentyTheme.buttonColor(a), PlentyUi.cardColor(a), PlentyTheme.highContrast(a)))
            setTypeface(typeface, android.graphics.Typeface.BOLD)
            minHeight = Bits.dp(a, 48)
            gravity = Gravity.CENTER_VERTICAL
            setPadding(Bits.dp(a, 4), Bits.dp(a, 4), Bits.dp(a, 4), 0)
            Bits.clickable(this) { searchWeb() }
        })
    }

    private fun pasteLink() {
        val clip = (getSystemService(CLIPBOARD_SERVICE) as? android.content.ClipboardManager)?.primaryClip
        val text = clip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(this)?.toString()
        val url = ProductReader.findUrl(text)
        if (url == null) {
            toast(R.string.wr_find_nothing_copied)
            return
        }
        w = read()
        findLink = url
        linkField?.setText(url)
        findProduct()
    }

    /** No link yet: a web search for what's typed (the browser or search app you use), to share the page back here. */
    private fun searchWeb() {
        val x = read()
        val typed = currentLink().takeIf { ProductReader.cleanUrl(it) == null }.orEmpty()
        val q = listOf(x.brand, x.model, x.name).filter { it.isNotBlank() }.joinToString(" ").ifEmpty { typed }.trim()
        if (q.isEmpty()) {
            toast(R.string.wr_find_search_first)
            fields["name"]?.requestFocus()
            return
        }
        try {
            startActivity(android.content.Intent(android.content.Intent.ACTION_WEB_SEARCH).putExtra(android.app.SearchManager.QUERY, q))
        } catch (_: Exception) {
            try {
                startActivity(android.content.Intent(android.content.Intent.ACTION_VIEW, android.net.Uri.parse("https://duckduckgo.com/?q=" + android.net.Uri.encode(q))))
            } catch (_: Exception) {
                toast(R.string.wr_no_app)
            }
        }
        toast(R.string.wr_find_share_back)
    }

    /** [shared]: the link came from another app, not typed or pasted here. */
    private fun findProduct(shared: Boolean = false) {
        if (finding) return
        w = read()
        val typed = currentLink()
        val url = ProductReader.cleanUrl(typed)
        if (url == null) {
            findStatus = getString(if (typed.isEmpty()) R.string.wr_find_need_link else R.string.wr_find_not_link)
            draw()
            return
        }
        findLink = url
        finding = true
        findStatus = getString(R.string.wr_find_reading_info)
        draw()
        val wantPhoto = w.files.none { it.kind == Attachment.PHOTO }
        background({
            val f = ProductReader.read(this, url, allowLocal = !shared)
            f to if (wantPhoto) ProductReader.photo(this, store, f, url, allowLocal = !shared) else null
        }) { found, problem ->
            finding = false
            w = read()
            if (w.url.isEmpty()) w = w.copy(url = url)
            if (found == null) {
                findStatus = (problem ?: getString(R.string.wr_went_wrong)) + " " + getString(R.string.wr_find_link_kept)
                draw()
                return@background
            }
            useFound(found.first, found.second)
        }
    }

    /** What the page said goes into the empty boxes; nothing typed is written over. */
    private fun useFound(f: ProductReader.Found, photo: Attachment?) {
        val filled = ArrayList<String>()
        var x = w
        fun empty(v: String) = v.isBlank()
        if (empty(x.name) && f.name.isNotEmpty()) { x = x.copy(name = f.name); filled += getString(R.string.wr_find_w_name) }
        if (empty(x.brand) && f.brand.isNotEmpty()) { x = x.copy(brand = f.brand); filled += getString(R.string.wr_find_w_brand) }
        if (empty(x.model) && f.model.isNotEmpty()) { x = x.copy(model = f.model); filled += getString(R.string.wr_find_w_model) }
        if (empty(x.category) && f.category.isNotEmpty()) { x = x.copy(category = f.category); filled += getString(R.string.wr_find_w_category) }
        if (empty(x.vendor) && f.vendor.isNotEmpty()) { x = x.copy(vendor = f.vendor); filled += getString(R.string.wr_find_w_shop) }
        if (x.price == null && f.price != null) {
            x = x.copy(price = f.price, currency = f.currency.ifEmpty { x.currency })
            filled += getString(R.string.wr_find_w_price)
        }
        if (!lengthTouched && (f.lifetime || f.months != null)) {
            x = if (f.lifetime) x.copy(lifetime = true, expiresOn = "") else x.copy(lifetime = false, years = f.months!! / 12, months = f.months % 12, days = 0, expiresOn = "")
            lengthChoice = lengthKey(x)
            filled += getString(R.string.wr_find_length_word)
        }
        if (empty(x.type) && f.type.isNotEmpty()) x = x.copy(type = f.type)
        if (f.url.isNotEmpty() && (x.url.isEmpty() || x.url == findLink)) x = x.copy(url = f.url)
        if (photo != null) {
            x = x.copy(files = x.files + photo, cover = x.cover.ifEmpty { photo.id })
            filled += getString(R.string.wr_find_photo_word)
        }
        w = x
        findStatus = when {
            filled.isEmpty() && f.isEmpty -> getString(R.string.wr_find_none) + " " + getString(R.string.wr_find_link_kept)
            filled.isEmpty() -> getString(R.string.wr_find_already)
            else -> getString(R.string.wr_find_filled, Words.list(this, filled.map { it.lowercase() })) +
                if (f.months != null || f.lifetime) " " + getString(R.string.wr_find_check_length) else " " + getString(R.string.wr_find_no_length)
        }
        draw()
    }

    private var endsLine: TextView? = null

    private fun drawEnds() {
        val x = read()
        endsLine?.text = when {
            x.lifetime -> getString(R.string.wr_covered_for_life)
            x.expires() != null -> getString(R.string.wr_ends_on, Words.date(x.expires()!!)) + " · " + Words.left(this, x)
            x.purchaseDate.isEmpty() && (x.years + x.months + x.days) > 0 -> getString(R.string.wr_add_bought_date)
            else -> getString(R.string.wr_no_end)
        }
        endsLine?.setTextColor(PlentyTheme.readableAccent(Words.colour(x.status(soonDays = prefs.soonDays)), getProperBackgroundColor(), PlentyTheme.highContrast(this)))
    }

    private fun placeName(): String = when {
        place == ShareSheet.Place.DEVICE -> getString(R.string.wr_phone_only)
        !Connect.client(this).isJoined -> getString(R.string.wr_on_this_phone)
        else -> org.plentysoftware.share.Sharing.label(this, w.share)
    }

    private fun lengthName(k: String) = when (k) {
        "life" -> getString(R.string.wr_lifetime)
        "custom" -> getString(R.string.wr_length_custom)
        "date" -> getString(R.string.wr_length_date)
        "none" -> getString(R.string.wr_length_none)
        else -> k.removeSuffix("m").toInt().let { m -> if (m % 12 == 0) resources.getQuantityString(R.plurals.wr_years, m / 12, m / 12) else resources.getQuantityString(R.plurals.wr_months, m, m) }
    }

    /** The form as a warranty. */
    private fun read(): Warranty {
        fun f(k: String) = fields[k]?.text?.toString()?.trim()
        return w.copy(
            name = f("name") ?: w.name,
            brand = f("brand") ?: w.brand,
            model = f("model") ?: w.model,
            serials = f("serials")?.let(Form::list) ?: w.serials,
            category = f("category") ?: w.category,
            vendor = f("vendor") ?: w.vendor,
            price = f("price")?.let { if (it.isEmpty()) null else Money.parse(it) } ?: if (fields.containsKey("price")) null else w.price,
            currency = f("currency")?.let(Money::code)?.ifEmpty { null } ?: w.currency,
            years = f("years")?.toIntOrNull()?.coerceIn(0, 100) ?: if (fields.containsKey("years")) 0 else w.years,
            months = f("months")?.toIntOrNull()?.coerceIn(0, 1200) ?: if (fields.containsKey("months")) 0 else w.months,
            days = f("days")?.toIntOrNull()?.coerceIn(0, 36500) ?: if (fields.containsKey("days")) 0 else w.days,
            type = f("type") ?: w.type,
            tags = f("tags")?.let(Form::list) ?: w.tags,
            url = f("url")?.let { u -> if (u.isEmpty()) "" else if (u.startsWith("http://") || u.startsWith("https://")) u else "https://$u" } ?: w.url,
            notes = f("notes") ?: w.notes,
        )
    }

    private fun save() {
        val x = read()
        if (x.name.isBlank()) {
            fields["name"]?.error = getString(R.string.wr_name_needed)
            fields["name"]?.requestFocus()
            return
        }
        val before = store.get(x.id)
        // moved to this phone only: off the server
        if (before != null && x.phoneOnly && !before.phoneOnly && before.remote.isNotEmpty()) WarrantySync.deleteRemote(this, before.remote)
        val out = if (x.phoneOnly && before?.phoneOnly != true) x.copy(remote = "", rev = 0, dirty = false) else x
        store.save(out)
        if (isNew) {
            Reminders.schedule(this)
            startActivity(android.content.Intent(this, WarrantyActivity::class.java).putExtra(WarrantyActivity.EXTRA_ID, out.id))
        }
        finish()
    }

    private fun leave() {
        val x = read()
        val before = store.get(x.id)
        val changed = if (before == null) x.name.isNotBlank() || x.files.isNotEmpty() else before.toJson().toString() != x.toJson().toString()
        if (!changed) {
            finish()
            return
        }
        PlentyDialogs.choose(this, getString(R.string.wr_unsaved), null, listOf(
            PlentyChoice(getString(R.string.wr_save)) { save() },
            PlentyChoice(getString(R.string.wr_discard), danger = true) {
                // files added here and not kept go at the next tidy
                finish()
            },
        ))
    }

    companion object {
        const val EXTRA_ID = "id"
        const val EXTRA_FILES = "files"
        /** A shop's page for the product (shared from the browser): Find my product reads it straight away. */
        const val EXTRA_LINK = "link"
    }
}

/** Marks a view as a heading for screen readers. */
object ViewCompatHeading {
    fun set(v: View, label: String) {
        androidx.core.view.ViewCompat.setAccessibilityHeading(v, true)
        v.contentDescription = label
    }
}

/** A claim: when, how it's going, the reference, what happened, and its documents. */
class ClaimActivity : WarrantyBaseActivity() {
    private lateinit var topBar: PlentyTopBar
    private lateinit var scroll: ScrollView
    private var warrantyId = ""
    private var c = Claim()
    private var isNew = true
    private var viewOnly = false
    private val fields = HashMap<String, EditText>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        warrantyId = intent.getStringExtra(EXTRA_WARRANTY).orEmpty()
        val w = store.get(warrantyId) ?: run { finish(); return }
        viewOnly = w.viewOnly
        val existing = intent.getStringExtra(EXTRA_CLAIM)?.let { id -> w.claims.firstOrNull { it.id == id } }
        isNew = existing == null
        if (isNew && viewOnly) {
            finish()
            return
        }
        c = existing ?: Claim()
        savedInstanceState?.getString("c")?.let { s -> try { c = Claim.fromJson(org.json.JSONObject(s)) } catch (_: Exception) {} }
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        topBar = PlentyTopBar(this)
        topBar.showBack { finish() }
        topBar.setTitle(getString(if (isNew) R.string.wr_add_claim else R.string.wr_claim))
        topBar.setSubtitle(w.name)
        if (!viewOnly) topBar.addAction(org.fossify.commons.R.drawable.ic_check_vector, getString(R.string.wr_save)) { save() }
        scroll = ScrollView(this)
        root.addView(topBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        androidx.core.view.WindowCompat.setDecorFitsSystemWindows(window, false)
        androidx.core.view.ViewCompat.setOnApplyWindowInsetsListener(scroll) { v, insets ->
            val b = insets.getInsets(androidx.core.view.WindowInsetsCompat.Type.navigationBars() or androidx.core.view.WindowInsetsCompat.Type.ime()).bottom
            v.setPadding(Bits.dp(this, 16), Bits.dp(this, 8), Bits.dp(this, 16), b + Bits.dp(this, 24))
            insets
        }
        draw()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("c", read().toJson().toString())
    }

    override fun onResume() {
        super.onResume()
        topBar.colour()
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(getProperBackgroundColor())
        scroll.setBackgroundColor(getProperBackgroundColor())
    }

    private fun draw() {
        val col = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val text = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        col.addView(Bits.label(this, getString(R.string.wr_claim_status)))
        col.addView(Bits.flow(this, Claim.STATUSES.map { s ->
            Bits.chip(this, Words.claimStatus(this, s), s == c.status) {
                if (viewOnly) return@chip
                c = read().copy(status = s, resolvedDate = if (!Claim(status = s).isOpen && c.resolvedDate.isEmpty() && s != Claim.CANCELLED) Dates.today().toString() else c.resolvedDate)
                draw()
            }
        }))
        col.addView(Form.date(this, getString(R.string.wr_f_claim_date), c.date, clearable = false) { c = read().copy(date = it) })
        val num = Form.field(this, getString(R.string.wr_f_claim_number), c.number, InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS, hint = getString(R.string.wr_f_claim_number_hint))
        fields["number"] = num.second
        col.addView(num.first)
        val desc = Form.field(this, getString(R.string.wr_f_claim_what), c.description, text, lines = 3, hint = getString(R.string.wr_f_claim_what_hint))
        fields["description"] = desc.second
        col.addView(desc.first)
        if (!c.isOpen || c.resolution.isNotEmpty()) {
            val res = Form.field(this, getString(R.string.wr_f_claim_result), c.resolution, text, lines = 3, hint = getString(R.string.wr_f_claim_result_hint))
            fields["resolution"] = res.second
            col.addView(res.first)
            col.addView(Form.date(this, getString(R.string.wr_f_claim_resolved), c.resolvedDate, clearable = true) { c = read().copy(resolvedDate = it) })
        }
        col.addView(Bits.label(this, getString(R.string.wr_files)))
        c.files.forEach { a ->
            col.addView(Bits.row(this, if (a.isPdf) org.fossify.commons.R.drawable.ic_file_pdf else org.fossify.commons.R.drawable.ic_file_generic, a.name, Words.fileKind(this, a.kind),
                if (viewOnly) null else PlentyUi.iconButton(this, org.fossify.commons.R.drawable.ic_cross_vector, getString(R.string.wr_remove_file), getProperTextColor()) {
                    c = read().let { x -> x.copy(files = x.files.filter { it.id != a.id }) }
                    draw()
                }) { openFile(a) })
        }
        if (!viewOnly) {
            col.addView(Bits.button(this, getString(R.string.wr_add_claim_file), false, org.fossify.commons.R.drawable.ic_attach_file_vector) {
                c = read()
                addFiles(Attachment.OTHER) { list -> c = read().let { x -> x.copy(files = x.files + list) }; draw() }
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@ClaimActivity, 4) })
            col.addView(Bits.button(this, getString(R.string.wr_save), true, org.fossify.commons.R.drawable.ic_check_vector) { save() },
                LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@ClaimActivity, 24) })
            if (!isNew) col.addView(Bits.button(this, getString(R.string.wr_delete_claim), false, org.fossify.commons.R.drawable.ic_delete_vector) {
                PlentyDialogs.show(this, getString(R.string.wr_delete_claim_q), getString(R.string.wr_delete_claim_q_info), getString(R.string.wr_delete), {
                    store.get(warrantyId)?.let { w -> store.save(w.copy(claims = w.claims.filter { it.id != c.id })) }
                    finish()
                }, getString(org.fossify.commons.R.string.cancel))
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@ClaimActivity, 10) })
        }
        if (viewOnly) fields.values.forEach { it.isEnabled = false }
        val y = scroll.scrollY
        scroll.removeAllViews()
        scroll.addView(col)
        scroll.post { scroll.scrollTo(0, y) }
    }

    private fun read(): Claim {
        fun f(k: String) = fields[k]?.text?.toString()?.trim()
        return c.copy(
            number = f("number") ?: c.number,
            description = f("description") ?: c.description,
            resolution = f("resolution") ?: c.resolution,
        )
    }

    private fun save() {
        val x = read().copy(updated = System.currentTimeMillis())
        val w = store.get(warrantyId) ?: run { finish(); return }
        val claims = if (w.claims.any { it.id == x.id }) w.claims.map { if (it.id == x.id) x else it } else w.claims + x
        store.save(w.copy(claims = claims))
        finish()
    }

    companion object {
        const val EXTRA_WARRANTY = "warranty"
        const val EXTRA_CLAIM = "claim"
    }
}
