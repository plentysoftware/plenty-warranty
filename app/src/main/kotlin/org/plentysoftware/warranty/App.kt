package org.plentysoftware.warranty

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.graphics.Typeface
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.plentysoftware.bin.PlentyBin
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import java.util.concurrent.Executors

/** Plenty Warranty's application (Fossify's, which sets up the shared code). */
class WarrantyApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        Words.follow(this)
        org.plentysoftware.share.PlentyData.app = WarrantyData
        // scheduled backups (Settings › Backups): the same export as Your data's
        org.plentysoftware.share.PlentyBackups.schedule(this)
        // Warranty's own settings go in settings files, Move to a new phone and Choose what to export, and Reset puts
        // them back (what came from the server is kept apart, see WarrantyPrefs)
        // (with each setting's default, so they reach a fresh phone too)
        org.plentysoftware.settings.PlentySettingsFile.addFile(WarrantyPrefs.FILE, WarrantyPrefs.DEFAULTS)
        org.plentysoftware.settings.PlentySettingsRules.appTextRules = mapOf(
            "sort" to { v: String -> v in setOf("ends", "name", "bought", "added", "price") },
            "filter" to { v: String -> v in MainActivity.FILTERS },
            "new_place" to { v: String -> v in setOf("private", "household", "phone") },
            "remind_whose" to { v: String -> v in setOf("mine", "all") },
            "remind_days" to { v: String -> v.isEmpty() || Reminders.parse(v) != null },
        )
        // what Warranty asks Android for, in its own words (Settings > Permissions)
        org.plentysoftware.settings.PlentyPermissions.why = mapOf(
            org.plentysoftware.settings.PlentyPermissions.CAMERA to getString(R.string.wr_perm_camera_why),
            org.plentysoftware.settings.PlentyPermissions.NOTIFICATIONS to getString(R.string.wr_perm_notifications_why),
        )
        PlentyBin.restorers[WarrantyStore.BIN_KIND] = { c, e -> WarrantyStore.get(c).restore(e.data) }
        // Plenty Connect: background sync at the phone's interval (the same for every Plenty app), soon after changes
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done -> WarrantySync.maybeSync(c, force, done) }
        org.plentysoftware.connect.Connect.onLeft = { c -> WarrantySync.forget(c) }
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(WarrantySync.KIND to getString(R.string.wr_sync_kind))
        org.plentysoftware.welcome.PlentyWelcome.privacyNote = getString(R.string.wr_privacy_title) to getString(R.string.wr_privacy)
        // Other ways to sync: your other phone (QR-paired, over Wi-Fi) and a folder, warranties with their files
        org.plentysoftware.sync.PlentySync.register(this, WarrantySyncSource)
        Notify.channels(this)
        Reminders.schedule(this)
        // reminder settings that arrive from a settings file, Move to a new phone or your other phone move the
        // reminders straight away (the Settings page schedules them itself)
        getSharedPreferences(WarrantyPrefs.FILE, MODE_PRIVATE).registerOnSharedPreferenceChangeListener(remindersFollow)
    }

    /** Kept here: Android only holds on to a settings listener loosely. */
    private val remindersFollow = android.content.SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
        if (key == null || key in REMINDER_KEYS) Reminders.schedule(this)
    }

    private companion object {
        val REMINDER_KEYS = setOf("own_reminders", "remind_days", "remind_hour", "soon_days", "remind_expired", "claim_days", "remind_whose")
    }
}

/** Every Plenty Warranty screen: Fossify's base screen with Plenty Warranty's name and icon. */
abstract class WarrantyBaseActivity : BaseSimpleActivity() {
    protected val work = Executors.newSingleThreadExecutor()
    protected val store by lazy { WarrantyStore.get(this) }
    protected val prefs by lazy { WarrantyPrefs(this) }

    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null

    override fun onResume() {
        super.onResume()
        // Format (Language and region) may have changed on the settings screen
        Words.follow(this)
    }

    override fun onDestroy() {
        super.onDestroy()
        work.shutdown()
    }

    // ------------------------------------------------------------------------------------------------ adding files

    private var onFiles: ((List<android.net.Uri>) -> Unit)? = null
    private var cameraFile: java.io.File? = null

    /** Take a photo or choose files, then each one comes back as an attachment of [kind] (copied into the app). */
    fun addFiles(kind: String, then: (List<Attachment>) -> Unit) {
        org.plentysoftware.ui.PlentyDialogs.choose(this, getString(R.string.wr_add_file_x, Words.fileKind(this, kind).lowercase()), null, listOf(
            org.plentysoftware.ui.PlentyChoice(getString(R.string.wr_take_photo), getString(R.string.wr_take_photo_info)) { takePhoto { copyIn(it, kind, then) } },
            org.plentysoftware.ui.PlentyChoice(getString(R.string.wr_choose_file), getString(R.string.wr_choose_file_info)) { chooseFiles { copyIn(it, kind, then) } },
        ))
    }

    private fun copyIn(uris: List<android.net.Uri>, kind: String, then: (List<Attachment>) -> Unit) {
        background({ uris.map { store.addFile(it, kind) } }) { list, problem ->
            if (problem != null) toast(problem)
            if (!list.isNullOrEmpty()) then(list)
            cameraFile?.delete()
        }
    }

    fun chooseFiles(then: (List<android.net.Uri>) -> Unit) {
        onFiles = then
        val i = Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*")
            .putExtra(Intent.EXTRA_MIME_TYPES, arrayOf("image/*", "application/pdf", "text/plain", "application/*"))
            .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true)
        try {
            startActivityForResult(i, REQ_FILES)
        } catch (_: ActivityNotFoundException) {
            toast(R.string.wr_no_app)
        }
    }

    fun takePhoto(then: (List<android.net.Uri>) -> Unit) {
        handlePermission(org.fossify.commons.helpers.PERMISSION_CAMERA) { ok ->
            if (!ok) {
                toast(R.string.wr_camera_needed)
                return@handlePermission
            }
            onFiles = then
            val dir = java.io.File(cacheDir, "camera").apply { mkdirs() }
            val f = java.io.File(dir, "photo-${System.currentTimeMillis()}.jpg")
            cameraFile = f
            val uri = FileProvider.getUriForFile(this, "$packageName.provider", f)
            val i = Intent(android.provider.MediaStore.ACTION_IMAGE_CAPTURE).putExtra(android.provider.MediaStore.EXTRA_OUTPUT, uri)
                .addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_READ_URI_PERMISSION)
            try {
                startActivityForResult(i, REQ_CAMERA)
            } catch (_: ActivityNotFoundException) {
                toast(R.string.wr_no_camera)
            }
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onActivityResult(requestCode: Int, resultCode: Int, resultData: Intent?) {
        super.onActivityResult(requestCode, resultCode, resultData)
        val then = onFiles
        when (requestCode) {
            REQ_FILES -> {
                onFiles = null
                if (resultCode != RESULT_OK || resultData == null) return
                val uris = ArrayList<android.net.Uri>()
                resultData.data?.let { uris.add(it) }
                resultData.clipData?.let { c -> for (i in 0 until c.itemCount) c.getItemAt(i).uri?.let { if (it !in uris) uris.add(it) } }
                if (uris.isNotEmpty()) then?.invoke(uris.take(20))
            }
            REQ_CAMERA -> {
                onFiles = null
                val f = cameraFile
                if (resultCode != RESULT_OK || f == null || !f.exists() || f.length() == 0L) return
                then?.invoke(listOf(android.net.Uri.fromFile(f)))
            }
        }
    }

    companion object {
        private const val REQ_FILES = 4101
        private const val REQ_CAMERA = 4102
    }

    /** Runs [job] away from the screen, then [then] with its answer (or the error's words) back on it. */
    protected fun <T> background(job: () -> T, then: (T?, String?) -> Unit) {
        work.execute {
            val r = try {
                Result.success(job())
            } catch (e: Exception) {
                Result.failure(e)
            }
            runOnUiThread {
                if (isFinishing || isDestroyed) return@runOnUiThread
                then(r.getOrNull(), r.exceptionOrNull()?.let { it.message ?: getString(R.string.wr_went_wrong) })
            }
        }
    }

    /** Opens a file in whichever app reads it (a PDF viewer, the gallery). */
    fun openFile(a: Attachment) {
        val f = store.fileOf(a)
        if (f == null) {
            toast(if (a.hash.isNotEmpty()) R.string.wr_file_not_here_yet else R.string.wr_file_missing)
            return
        }
        // a copy in the cache: only the cache is shared with other apps, never the attachments folder
        val out = java.io.File(cacheDir, "open").apply { mkdirs() }
        out.listFiles()?.forEach { it.delete() }
        val copy = java.io.File(out, Files.safeName(a.name).ifEmpty { "file." + Files.ext(a.mime, a.name) })
        f.copyTo(copy, overwrite = true)
        val uri = FileProvider.getUriForFile(this, "$packageName.provider", copy)
        try {
            startActivity(Intent(Intent.ACTION_VIEW).setDataAndType(uri, a.mime).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION))
        } catch (_: ActivityNotFoundException) {
            shareFiles(listOf(a), a.name)
        }
    }

    /** Hands files to another app (email, messages, a cloud). */
    fun shareFiles(list: List<Attachment>, title: String) {
        val out = java.io.File(cacheDir, "share").apply { mkdirs() }
        out.listFiles()?.forEach { it.delete() }
        val uris = ArrayList<android.net.Uri>()
        list.forEachIndexed { i, a ->
            val f = store.fileOf(a) ?: return@forEachIndexed
            val copy = java.io.File(out, "${i + 1}-" + Files.safeName(a.name).ifEmpty { "file." + Files.ext(a.mime, a.name) })
            f.copyTo(copy, overwrite = true)
            uris.add(FileProvider.getUriForFile(this, "$packageName.provider", copy))
        }
        if (uris.isEmpty()) {
            toast(R.string.wr_file_missing)
            return
        }
        val i = if (uris.size == 1) Intent(Intent.ACTION_SEND).setType(list.first().mime).putExtra(Intent.EXTRA_STREAM, uris[0])
        else Intent(Intent.ACTION_SEND_MULTIPLE).setType("*/*").putParcelableArrayListExtra(Intent.EXTRA_STREAM, uris)
        i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        try {
            // sharing out: not back into Plenty Warranty itself
            startActivity(Intent.createChooser(i, title).putExtra(Intent.EXTRA_EXCLUDE_COMPONENTS, arrayOf(android.content.ComponentName(this, MainActivity::class.java))))
        } catch (_: Exception) {
            toast(R.string.wr_no_app)
        }
    }
}

/** Small pieces of screen every Plenty Warranty screen uses (the same look as the other Plenty apps). */
object Bits {
    fun dp(c: Context, v: Int) = PlentyUi.dp(c, v)

    fun label(c: Context, text: String) = PlentyUi.text(c, text.uppercase(), 0.72f, bold = true).apply {
        alpha = 0.75f
        letterSpacing = 0.06f
        setPadding(dp(c, 6), dp(c, 18), 0, dp(c, 6))
        contentDescription = text
        ViewCompat.setAccessibilityHeading(this, true)
    }

    fun card(c: Context, vertical: Boolean = false, build: LinearLayout.() -> Unit) = LinearLayout(c).apply {
        orientation = if (vertical) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
        gravity = if (vertical) Gravity.START else Gravity.CENTER_VERTICAL
        minimumHeight = dp(c, if (PlentyTheme.bigTouch(c)) 64 else 56)
        setPadding(dp(c, 14), dp(c, 10), dp(c, 14), dp(c, 10))
        PlentyUi.card(this)
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { setMargins(0, dp(c, 4), 0, dp(c, 4)) }
        build()
    }

    fun clickable(v: View, onClick: (View) -> Unit) {
        v.isClickable = true
        v.isFocusable = true
        val tv = android.util.TypedValue()
        v.context.theme.resolveAttribute(android.R.attr.selectableItemBackground, tv, true)
        v.foreground = v.context.getDrawable(tv.resourceId)
        v.setOnClickListener { onClick(it) }
    }

    /** A pill-shaped button: filled with the accent (main actions) or outlined. */
    fun button(c: Context, text: String, filled: Boolean, icon: Int? = null, onClick: (View) -> Unit): TextView {
        val accent = PlentyTheme.buttonColor(c)
        val ink = if (filled) PlentyTheme.onColor(accent) else c.getProperTextColor()
        return TextView(c).apply {
            this.text = text
            gravity = Gravity.CENTER
            textSize = 15f
            setTypeface(typeface, Typeface.BOLD)
            setTextColor(ink)
            minHeight = dp(c, if (PlentyTheme.bigTouch(c)) 56 else 48)
            setPadding(dp(c, 16), dp(c, 8), dp(c, 16), dp(c, 8))
            background = if (filled) PlentyUi.rounded(c, accent, 16) else PlentyUi.rounded(c, PlentyUi.cardColor(c), 16, stroke = PlentyTheme.mix(ink, PlentyUi.cardColor(c), 0.75f))
            if (icon != null) {
                val d = c.getDrawable(icon)?.mutate()
                d?.setTint(ink)
                d?.setBounds(0, 0, dp(c, 20), dp(c, 20))
                setCompoundDrawablesRelative(d, null, null, null)
                compoundDrawablePadding = dp(c, 8)
            }
            clickable(this, onClick)
        }
    }

    /** A chip: picked ones are filled with the accent. */
    fun chip(c: Context, text: String, on: Boolean, onClick: (View) -> Unit): TextView {
        val accent = PlentyTheme.buttonColor(c)
        val card = PlentyUi.cardColor(c)
        return TextView(c).apply {
            this.text = text
            gravity = Gravity.CENTER
            textSize = 14f
            setTextColor(if (on) PlentyTheme.onColor(accent) else c.getProperTextColor())
            if (on) setTypeface(typeface, Typeface.BOLD)
            // 48dp: big enough to tap (WCAG 2.2 AA)
            minHeight = dp(c, 48)
            minWidth = dp(c, 48)
            setPadding(dp(c, 14), dp(c, 6), dp(c, 14), dp(c, 6))
            background = if (on) PlentyUi.rounded(c, accent, 14) else PlentyUi.rounded(c, card, 14, stroke = PlentyTheme.mix(c.getProperTextColor(), card, 0.8f))
            // screen readers say "selected" for the picked one
            isSelected = on
            clickable(this, onClick)
        }
    }

    /** A small coloured pill with words in it (a status). */
    fun pill(c: Context, text: String, colour: Int): TextView = TextView(c).apply {
        this.text = text
        textSize = 12f
        setTypeface(typeface, Typeface.BOLD)
        val dark = PlentyTheme.isDark(c)
        val bg = PlentyTheme.mix(colour, PlentyUi.cardColor(c), if (dark) 0.55f else 0.82f)
        setTextColor(PlentyTheme.readableAccent(colour, bg, PlentyTheme.highContrast(c)))
        setPadding(dp(c, 10), dp(c, 3), dp(c, 10), dp(c, 3))
        background = PlentyUi.rounded(c, bg, 10)
    }

    fun flow(c: Context, views: List<View>, gap: Int = 8): View = FlowLayout(c, dp(c, gap)).apply { views.forEach { addView(it) } }

    /** A warranty's picture (or a tile with the shield when it has none). */
    fun photo(a: Activity, w: Warranty?, sizeDp: Int, radiusDp: Int = 14): View {
        val size = dp(a, sizeDp)
        val box = FrameLayout(a)
        box.layoutParams = LinearLayout.LayoutParams(size, size)
        val tint = tint(w?.name.orEmpty())
        box.background = PlentyUi.rounded(a, tint, radiusDp)
        box.clipToOutline = true
        val img = ImageView(a).apply {
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            setImageResource(R.drawable.wr_ic_shield)
            scaleType = ImageView.ScaleType.CENTER_INSIDE
            setPadding(size / 4, size / 4, size / 4, size / 4)
            imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.mix(tint, 0xFF000000.toInt(), 0.45f))
        }
        box.addView(img, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        val pic = w?.photo()
        if (pic != null) Thread {
            val b = WarrantyStore.get(a).thumb(pic, sizeDp * 3)
            if (b != null) a.runOnUiThread {
                img.setPadding(0, 0, 0, 0)
                img.imageTintList = null
                img.scaleType = ImageView.ScaleType.CENTER_CROP
                img.setImageBitmap(b)
            }
        }.start()
        return box
    }

    private val TINTS = intArrayOf(0xFFC9D4E3.toInt(), 0xFFB9D3A4.toInt(), 0xFFE9CF9B.toInt(), 0xFFE8A08A.toInt(), 0xFFD9B8C4.toInt(), 0xFFBFD8D2.toInt())
    fun tint(name: String): Int = TINTS[Math.floorMod(name.hashCode(), TINTS.size)]

    /** Whose it is and how it's shared, in words ("Sarah's", "Household", "This phone only"), or null when it's just yours. */
    fun whose(c: Context, w: Warranty): String? = when {
        !w.isMine -> c.getString(R.string.wr_whose, w.owner) + if (w.viewOnly) " · " + c.getString(R.string.wr_view_only) else ""
        w.phoneOnly -> c.getString(R.string.wr_phone_only)
        w.isHousehold -> c.getString(R.string.wr_household)
        org.plentysoftware.share.Sharing.isShared(w.share) -> c.getString(R.string.wr_shared)
        else -> null
    }

    /** A warranty as a card in the list: picture, name, brand and model, time left, and its status. */
    fun warrantyCard(a: Activity, w: Warranty, soonDays: Int, onClick: () -> Unit): View = card(a) {
        addView(photo(a, w, 56))
        val words = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(a, 14), 0, dp(a, 8), 0)
        }
        words.addView(PlentyUi.text(a, w.name.ifEmpty { a.getString(R.string.wr_untitled) }, 1.05f, bold = true).apply { maxLines = 2; ellipsize = android.text.TextUtils.TruncateAt.END })
        val sub = listOf(w.brand, w.model).filter { it.isNotEmpty() }.joinToString(" ").ifEmpty { w.vendor }
        if (sub.isNotEmpty()) words.addView(PlentyUi.text(a, sub, 0.85f).apply { alpha = 0.75f; maxLines = 1; ellipsize = android.text.TextUtils.TruncateAt.END })
        val status = w.status(soonDays = soonDays)
        val line = listOfNotNull(Words.left(a, w), whose(a, w), if (w.openClaims > 0) a.resources.getQuantityString(R.plurals.wr_open_claims, w.openClaims, w.openClaims) else null).joinToString(" · ")
        words.addView(PlentyUi.text(a, line, 0.8f, color = PlentyTheme.readableAccent(Words.colour(status), PlentyUi.cardColor(a), PlentyTheme.highContrast(a)), bold = true))
        addView(words, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        if (w.archived) addView(pill(a, a.getString(R.string.wr_archived), 0xFF7A7A7A.toInt()))
        contentDescription = listOfNotNull(w.name, sub, Words.status(a, status), line, if (w.archived) a.getString(R.string.wr_archived) else null).joinToString(". ")
        clickable(this) { onClick() }
    }

    /** A row with an icon, words and a line under them (a file, a claim, a detail). */
    fun row(a: Activity, icon: Int?, title: String, sub: String?, trailing: View? = null, onClick: (() -> Unit)? = null): View = card(a) {
        if (icon != null) addView(ImageView(a).apply {
            setImageResource(icon)
            imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.readableAccent(a.getProperPrimaryColor(), PlentyUi.cardColor(a), PlentyTheme.highContrast(a)))
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(dp(a, 24), dp(a, 24)).apply { marginEnd = dp(a, 14) })
        val words = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        words.addView(PlentyUi.text(a, title, 1f, bold = true).apply { maxLines = 3; ellipsize = android.text.TextUtils.TruncateAt.END })
        if (!sub.isNullOrEmpty()) words.addView(PlentyUi.text(a, sub, 0.85f).apply { alpha = 0.75f })
        addView(words, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        trailing?.let { addView(it) }
        contentDescription = listOfNotNull(title, sub).joinToString(". ")
        if (onClick != null) clickable(this) { onClick() }
    }

    /** A detail: what it is (small) over its value. */
    fun fact(c: Context, what: String, value: String): View = LinearLayout(c).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(0, dp(c, 6), 0, dp(c, 6))
        addView(PlentyUi.text(c, what, 0.8f).apply { alpha = 0.7f })
        addView(PlentyUi.text(c, value, 1f).apply { setTextIsSelectable(true) })
        contentDescription = "$what: $value"
    }

    /** Words in the middle of an empty page, with a button under them. */
    fun empty(a: Activity, icon: Int, title: String, text: String, button: String?, onClick: (() -> Unit)?): View = LinearLayout(a).apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.CENTER_HORIZONTAL
        setPadding(dp(a, 32), dp(a, 56), dp(a, 32), dp(a, 32))
        addView(ImageView(a).apply {
            setImageResource(icon)
            imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(a))
            alpha = 0.8f
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(dp(a, 64), dp(a, 64)))
        addView(PlentyUi.text(a, title, 1.2f, bold = true).apply { gravity = Gravity.CENTER; setPadding(0, dp(a, 16), 0, dp(a, 6)) })
        addView(PlentyUi.text(a, text, 0.95f).apply { gravity = Gravity.CENTER; alpha = 0.8f })
        if (button != null && onClick != null) addView(button(a, button, true) { onClick() }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(a, 20) })
    }
}

/** Lays children out in rows, wrapping to the next line when a row is full (chips). */
class FlowLayout(context: Context, private val gap: Int) : ViewGroup(context) {
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val maxW = MeasureSpec.getSize(widthMeasureSpec) - paddingLeft - paddingRight
        var x = 0
        var y = 0
        var rowH = 0
        for (i in 0 until childCount) {
            val ch = getChildAt(i)
            if (ch.visibility == GONE) continue
            measureChild(ch, MeasureSpec.makeMeasureSpec(maxW, MeasureSpec.AT_MOST), heightMeasureSpec)
            if (x > 0 && x + ch.measuredWidth > maxW) {
                x = 0
                y += rowH + gap
                rowH = 0
            }
            x += ch.measuredWidth + gap
            rowH = maxOf(rowH, ch.measuredHeight)
        }
        setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), y + rowH + paddingTop + paddingBottom)
    }

    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        val maxW = r - l - paddingLeft - paddingRight
        var x = 0
        var y = 0
        var rowH = 0
        val rtl = layoutDirection == LAYOUT_DIRECTION_RTL
        for (i in 0 until childCount) {
            val ch = getChildAt(i)
            if (ch.visibility == GONE) continue
            if (x > 0 && x + ch.measuredWidth > maxW) {
                x = 0
                y += rowH + gap
                rowH = 0
            }
            val left = if (rtl) r - l - paddingRight - x - ch.measuredWidth else paddingLeft + x
            ch.layout(left, paddingTop + y, left + ch.measuredWidth, paddingTop + y + ch.measuredHeight)
            x += ch.measuredWidth + gap
            rowH = maxOf(rowH, ch.measuredHeight)
        }
    }
}
