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
    fun field(a: WarrantyBaseActivity, label: String, value: String, type: Int = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES, lines: Int = 1, hint: String? = null, suggest: List<String> = emptyList()): Pair<View, EditText> {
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
        e.setHintTextColor(PlentyTheme.mix(a.getProperTextColor(), PlentyUi.cardColor(a), 0.45f))
        e.background = PlentyUi.rounded(a, PlentyUi.cardColor(a), 14, stroke = PlentyTheme.mix(a.getProperTextColor(), PlentyUi.cardColor(a), 0.8f))
        e.setPadding(Bits.dp(a, 14), Bits.dp(a, 12), Bits.dp(a, 14), Bits.dp(a, 12))
        e.minHeight = Bits.dp(a, 52)
        box.addView(e, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        return box to e
    }

    /** A date, picked from a calendar; tapping again clears it when [clearable]. */
    fun date(a: WarrantyBaseActivity, label: String, initial: String, clearable: Boolean, onSet: (String) -> Unit): View {
        var value = initial
        val box = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL; setPadding(0, Bits.dp(a, 6), 0, Bits.dp(a, 6)) }
        box.addView(PlentyUi.text(a, label, 0.85f, bold = true).apply { setPadding(Bits.dp(a, 4), 0, 0, Bits.dp(a, 4)) })
        val shown = TextView(a).apply {
            textSize = 16f
            setTextColor(a.getProperTextColor())
            minHeight = Bits.dp(a, 52)
            gravity = Gravity.CENTER_VERTICAL
            setPadding(Bits.dp(a, 14), 0, Bits.dp(a, 14), 0)
            background = PlentyUi.rounded(a, PlentyUi.cardColor(a), 14, stroke = PlentyTheme.mix(a.getProperTextColor(), PlentyUi.cardColor(a), 0.8f))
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

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val id = intent.getStringExtra(EXTRA_ID)
        val existing = id?.let { store.get(it) }
        isNew = existing == null
        w = existing ?: Warranty(
            purchaseDate = Dates.today().toString(),
            currency = prefs.currency,
            years = prefs.defaultMonths / 12, months = prefs.defaultMonths % 12,
            share = if (prefs.newPlace == "household") "household" else "private",
            phoneOnly = prefs.newPlace == "phone",
            files = intent.getStringExtra(EXTRA_FILES)?.let { s -> try { JSONArray(s).objects().map(Attachment::fromJson) } catch (_: Exception) { null } }.orEmpty(),
        )
        savedInstanceState?.getString("w")?.let { s -> try { w = Warranty.fromJson(org.json.JSONObject(s)) } catch (_: Exception) {} }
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
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("w", read().toJson().toString())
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

    private fun draw() {
        val col = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val others = all()
        fun add(key: String, f: Pair<View, EditText>) {
            fields[key] = f.second
            col.addView(f.first)
        }
        val text = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        val plain = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS

        col.addView(Bits.label(this, getString(R.string.wr_what)))
        add("name", Form.field(this, getString(R.string.wr_f_name), w.name, text or InputType.TYPE_TEXT_FLAG_CAP_WORDS, hint = getString(R.string.wr_f_name_hint)))
        val brand = Form.field(this, getString(R.string.wr_f_brand), w.brand, text or InputType.TYPE_TEXT_FLAG_CAP_WORDS, suggest = others.map { it.brand }.filter { it.isNotEmpty() })
        val model = Form.field(this, getString(R.string.wr_f_model), w.model, plain)
        fields["brand"] = brand.second
        fields["model"] = model.second
        col.addView(Form.row(this, brand.first, model.first))
        add("serials", Form.field(this, getString(R.string.wr_f_serials), w.serials.joinToString(", "), plain or InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS, hint = getString(R.string.wr_f_serials_hint)))
        val cat = Form.field(this, getString(R.string.wr_f_category), w.category, text, suggest = others.map { it.category }.filter { it.isNotEmpty() } + resources.getStringArray(R.array.wr_categories).toList())
        fields["category"] = cat.second
        col.addView(cat.first)

        col.addView(Bits.label(this, getString(R.string.wr_when_where)))
        col.addView(Form.date(this, getString(R.string.wr_f_bought), w.purchaseDate, clearable = true) { w = read().copy(purchaseDate = it); drawEnds() })
        val store = Form.field(this, getString(R.string.wr_f_store), w.vendor, text or InputType.TYPE_TEXT_FLAG_CAP_WORDS, suggest = others.map { it.vendor }.filter { it.isNotEmpty() })
        fields["vendor"] = store.second
        col.addView(store.first)
        val price = Form.field(this, getString(R.string.wr_f_price), w.price?.let { "%.2f".format(it) }.orEmpty(), InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL)
        val cur = Form.field(this, getString(R.string.wr_f_currency), w.currency.ifEmpty { prefs.currency }, InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS)
        fields["price"] = price.second
        fields["currency"] = cur.second
        cur.second.filters = arrayOf(android.text.InputFilter.LengthFilter(3), android.text.InputFilter.AllCaps())
        col.addView(LinearLayout(this).apply {
            addView(price.first, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 2f))
            addView(cur.first, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = Bits.dp(this@EditActivity, 10) })
        })

        col.addView(Bits.label(this, getString(R.string.wr_cover)))
        val lengths = listOf("3m", "6m", "12m", "24m", "36m", "60m", "life", "custom", "date", "none")
        col.addView(Bits.flow(this, lengths.map { k ->
            Bits.chip(this, lengthName(k), k == lengthChoice) {
                w = read()
                lengthChoice = k
                w = when (k) {
                    "life" -> w.copy(lifetime = true, expiresOn = "")
                    "none" -> w.copy(lifetime = false, years = 0, months = 0, days = 0, expiresOn = "")
                    "custom" -> w.copy(lifetime = false, expiresOn = "")
                    "date" -> w.copy(lifetime = false, years = 0, months = 0, days = 0, expiresOn = w.expires()?.toString() ?: Dates.today().plusYears(1).toString())
                    else -> k.removeSuffix("m").toInt().let { m -> w.copy(lifetime = false, years = m / 12, months = m % 12, days = 0, expiresOn = "") }
                }
                draw()
            }
        }))
        if (lengthChoice == "custom") {
            val y = Form.field(this, getString(R.string.wr_f_years), w.years.takeIf { it > 0 }?.toString().orEmpty(), InputType.TYPE_CLASS_NUMBER)
            val m = Form.field(this, getString(R.string.wr_f_months), w.months.takeIf { it > 0 }?.toString().orEmpty(), InputType.TYPE_CLASS_NUMBER)
            val d = Form.field(this, getString(R.string.wr_f_days), w.days.takeIf { it > 0 }?.toString().orEmpty(), InputType.TYPE_CLASS_NUMBER)
            fields["years"] = y.second
            fields["months"] = m.second
            fields["days"] = d.second
            col.addView(Form.row(this, y.first, m.first, d.first))
        } else listOf("years", "months", "days").forEach { fields.remove(it) }
        if (lengthChoice == "date") col.addView(Form.date(this, getString(R.string.wr_f_ends), w.expiresOn, clearable = false) { w = read().copy(expiresOn = it); drawEnds() })
        endsLine = PlentyUi.text(this, "", 0.9f, bold = true).apply { setPadding(Bits.dp(this@EditActivity, 6), Bits.dp(this@EditActivity, 8), 0, 0) }
        col.addView(endsLine)
        add("type", Form.field(this, getString(R.string.wr_f_type), w.type, text, hint = getString(R.string.wr_f_type_hint), suggest = resources.getStringArray(R.array.wr_types).toList() + others.map { it.type }.filter { it.isNotEmpty() }))
        col.addView(PlentyUi.text(this, getString(R.string.wr_acl_note), 0.8f).apply { alpha = 0.7f; setPadding(Bits.dp(this@EditActivity, 6), Bits.dp(this@EditActivity, 4), 0, 0) })

        col.addView(Bits.label(this, getString(R.string.wr_files)))
        w.files.forEach { a ->
            col.addView(Bits.row(this, if (a.isImage) org.fossify.commons.R.drawable.ic_file_jpg else if (a.isPdf) org.fossify.commons.R.drawable.ic_file_pdf else org.fossify.commons.R.drawable.ic_file_generic,
                a.name, Words.fileKind(this, a.kind),
                PlentyUi.iconButton(this, org.fossify.commons.R.drawable.ic_cross_vector, getString(R.string.wr_remove_file), getProperTextColor()) {
                    w = read().let { x -> x.copy(files = x.files.filter { it.id != a.id }) }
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

        col.addView(Bits.label(this, getString(R.string.wr_more_details)))
        add("tags", Form.field(this, getString(R.string.wr_f_tags), w.tags.joinToString(", "), text, hint = getString(R.string.wr_f_tags_hint)))
        add("url", Form.field(this, getString(R.string.wr_f_url), w.url, InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI, hint = "https://"))
        add("notes", Form.field(this, getString(R.string.wr_f_notes), w.notes, text, lines = 3))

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
        if (isNew && w.name.isEmpty() && y == 0) fields["name"]?.requestFocus()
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
