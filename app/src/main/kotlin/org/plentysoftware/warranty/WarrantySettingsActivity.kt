package org.plentysoftware.warranty

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.text.InputType
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.LinearLayout
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.plentysoftware.connect.Connect
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.ui.PlentyAlertBuilder
import org.plentysoftware.ui.PlentyUi
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Plenty Warranty's settings: the same pages, names and order as every Plenty app (SharedPages.main), with
 * Warranty's own section third: New warranties and the Warranty list. Reminders are on Notifications; imports and
 * exports on Your data; dates and the currency on Format.
 */
class WarrantySettingsActivity : WarrantyBaseActivity() {
    private lateinit var screen: PlentySettingsScreen
    private var saving: ((Uri) -> Unit)? = null
    private var opening: ((Uri) -> Unit)? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row -> if (SharedPages.changesLook(row, this)) recreate() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
    }

    private fun s(id: Int) = getString(id)
    private val joined get() = Connect.client(this).isJoined

    private fun page(id: String): SettingsPage? = when (id) {
        PlentySettingsScreen.MAIN -> main()
        // WARRANTIES: the page's name before 0.20.0 (a link from an older screen still lands here)
        NEW, WARRANTIES -> newWarranties()
        LIST -> listPage()
        NOTIFY -> notify()
        // Your data: the family's rows, then bringing warranties in and saving them out (every import and export together)
        SharedPages.YOUR_DATA, IMPORT -> SharedPages.yourData(this, dataSections())
        SharedPages.PRIVACY -> SharedPages.privacy(this, { screen.draw() }, listOf(
            SettingsSection(s(R.string.wr_section_leaves), listOf(SettingsRow.Note(s(R.string.wr_privacy)))),
        ))
        // ABOUT: Warranty's own About page before 0.20.0, now the shared one
        ABOUT -> SharedPages.shared(this, SharedPages.ABOUT) { screen.draw() }
        ConnectPage.ID -> ConnectPage.page(
            activity = this,
            kinds = listOf(WarrantySync.KIND to s(R.string.wr_sync_kind)),
            syncNow = {
                toast(org.fossify.commons.R.string.plenty_connect_syncing)
                WarrantySync.maybeSync(this, force = true) { problem ->
                    runOnUiThread {
                        toast(problem ?: s(org.fossify.commons.R.string.plenty_connect_sync_done))
                        if (!isDestroyed) screen.draw()
                    }
                }
            },
            redraw = { screen.draw() },
        )
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        return SharedPages.main(
            context = this,
            icon = R.drawable.wr_ic_shield,
            description = s(R.string.wr_settings_desc),
            backupRows = org.plentysoftware.share.PlentyBackups.rows(this) { screen.draw() },
            // Warranty's own settings, third on the page like every Plenty app's (no words under the rows)
            appSections = listOf(
                SettingsSection(
                    s(R.string.wr_tab_warranties), listOf(
                        SettingsRow.Page(s(R.string.wr_s_new), R.drawable.wr_ic_shield, NEW),
                        SettingsRow.Page(s(R.string.wr_s_list), org.fossify.commons.R.drawable.plenty_ic_sort, LIST),
                    )
                ),
            ),
            // one Notifications page: Warranty's reminders, then Android's notification settings last
            notificationsPage = NOTIFY,
            helpUrl = "$REPO#help",
            about = SharedPages.AboutInfo(
                sourceUrl = REPO,
                whatsNewUrl = "$REPO/releases",
                credits = listOf(
                    s(R.string.wr_credit_warracker) to "https://github.com/sassanix/Warracker",
                    s(R.string.wr_credit_schema) to "https://schema.org/Product",
                    s(R.string.wr_every_library) to "https://apps.plentysoftware.org/credits/",
                ),
            ),
        )
    }

    private fun lengthName(m: Int): String = when {
        m <= 0 -> s(R.string.wr_length_none)
        m % 12 == 0 -> resources.getQuantityString(R.plurals.wr_years, m / 12, m / 12)
        else -> resources.getQuantityString(R.plurals.wr_months, m, m)
    }

    private val lengths = listOf(3, 6, 12, 24, 36, 60)

    /** New warranties: how long one lasts to start with, and where it goes; the household's starting point for admins. */
    private fun newWarranties(): SettingsPage {
        val house = Household.defaults(prefs)
        val houseMonths = house.defaultMonths ?: WarrantyPrefs.USUAL_MONTHS
        return SettingsPage(
            NEW, s(R.string.wr_s_new), R.drawable.wr_ic_shield, s(R.string.wr_s_new_desc), listOf(
                SettingsSection(
                    null, listOf(
                        SettingsRow.Choice(s(R.string.wr_s_length), s(R.string.wr_s_length_info), {
                            // joined: the household's usual length first (where everyone starts), then your own
                            (if (joined) listOf(WarrantyPrefs.HOUSEHOLD_MONTHS to getString(R.string.wr_s_length_household, lengthName(houseMonths))) else emptyList()) +
                                (listOf(0) + lengths).map { it to lengthName(it) } +
                                listOfNotNull(prefs.ownMonths.takeIf { it > 0 && it !in lengths }?.let { it to lengthName(it) })
                        }, { prefs.ownMonths.let { if (it == WarrantyPrefs.HOUSEHOLD_MONTHS && !joined) WarrantyPrefs.USUAL_MONTHS else it } }, { prefs.ownMonths = it }),
                        SettingsRow.Choice(s(R.string.wr_s_place), s(R.string.wr_s_place_info), {
                            listOf("private" to s(R.string.wr_s_place_mine), "household" to s(R.string.wr_household), "phone" to s(R.string.wr_phone_only))
                        }, { prefs.newPlace }, { prefs.newPlace = it }, visible = { joined }),
                    )
                ),
                // admins: the starting point for everyone in the household (also on the server's web page)
                SettingsSection(
                    s(R.string.wr_section_household), listOf(
                        SettingsRow.Note(s(R.string.wr_household_new_note)),
                        SettingsRow.Choice(s(R.string.wr_s_length), s(R.string.wr_household_length_info), {
                            (lengths + listOfNotNull(houseMonths.takeIf { it !in lengths })).map { it to lengthName(it) }
                        }, { houseMonths }, { v -> household(house.copy(defaultMonths = v)) }),
                        SettingsRow.Choice(s(R.string.wr_s_place), s(R.string.wr_household_place_info), {
                            listOf("private" to s(R.string.wr_s_place_mine), "household" to s(R.string.wr_household))
                        }, { house.newPlace }, { v -> household(house.copy(newPlace = v)) }),
                    ).takeIf { joined && prefs.isAdmin }.orEmpty(),
                ),
            ).filter { it.rows.isNotEmpty() }
        )
    }

    /** The warranty list: its order, and how close to its end a warranty counts as ending soon. */
    private fun listPage() = SettingsPage(
        LIST, s(R.string.wr_s_list), org.fossify.commons.R.drawable.plenty_ic_sort, s(R.string.wr_s_list_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Choice(s(R.string.wr_s_sort), null, { sortChoices(this) }, { prefs.sort }, { prefs.sort = it }),
                    SettingsRow.Choice(s(R.string.wr_s_soon), s(R.string.wr_s_soon_info), { soonChoices() },
                        { prefs.soonDays }, { prefs.soonDays = it; prefs.ownReminders = true; prefs.touchReminders(); WarrantySync.soon(this) }),
                )
            ),
        )
    )

    private fun soonChoices() = listOf(7, 14, 30, 60, 90).let { l -> l + listOfNotNull(prefs.soonDays.takeIf { it !in l }) }
        .map { it to resources.getQuantityString(R.plurals.wr_days, it, it) }

    // ---------------------------------------------------------------------------------------------- notifications

    private val dayChoices get() = listOf(listOf(90, 30, 7), listOf(60, 30, 7), listOf(30, 7), listOf(30, 7, 0), listOf(30), listOf(14, 3), listOf(7, 1), listOf(0), emptyList())

    /** Reminder days on offer, and the ones set now when they're none of those (from the web page, or an older phone). */
    private fun dayOptions(now: List<Int>) = (dayChoices + listOfNotNull(now.takeIf { it !in dayChoices })).map { it.joinToString(",") to Words.reminders(this, it) }

    private val hours get() = (6..21).map { it to Words.hour(it) }

    private fun hourOptions(now: Int) = hours + listOfNotNull(now.takeIf { it !in 6..21 }?.let { it to Words.hour(it) })

    private fun claimOptions(now: Int) = (listOf(0, 7, 14, 30) + listOfNotNull(now.takeIf { it !in listOf(0, 7, 14, 30) }))
        .map { it to if (it == 0) s(R.string.wr_never) else resources.getQuantityString(R.plurals.wr_every_days, it, it) }

    /** Notifications: when Warranty reminds you, and about what; the household's starting point for admins; Android's last. */
    private fun notify(): SettingsPage {
        val house = Household.defaults(prefs)
        fun mine(change: () -> Unit) {
            change()
            prefs.ownReminders = true
            prefs.touchReminders()
            Reminders.schedule(this)
            WarrantySync.soon(this)
        }
        return SharedPages.notifications(this, NOTIFY, s(R.string.wr_notify_desc), listOf(
            SettingsSection(
                s(R.string.wr_section_reminders), listOf(
                    SettingsRow.Note(s(R.string.wr_using_household), visible = { joined && !prefs.ownReminders }),
                    SettingsRow.Choice(s(R.string.wr_n_days), s(R.string.wr_n_days_info), { dayOptions(prefs.remindDays) },
                        { prefs.remindDays.joinToString(",") }, { v -> mine { prefs.remindDays = Reminders.parse(v).orEmpty() } }),
                    SettingsRow.Choice(s(R.string.wr_n_hour), s(R.string.wr_n_hour_info), { hourOptions(prefs.remindHour) }, { prefs.remindHour }, { v -> mine { prefs.remindHour = v } }),
                    SettingsRow.Toggle(s(R.string.wr_n_expired), s(R.string.wr_n_expired_info), { prefs.remindExpired }, { v -> mine { prefs.remindExpired = v } }),
                    SettingsRow.Choice(s(R.string.wr_n_claims), s(R.string.wr_n_claims_info), { claimOptions(prefs.claimDays) },
                        { prefs.claimDays }, { v -> mine { prefs.claimDays = v } }),
                    SettingsRow.Choice(s(R.string.wr_n_whose), s(R.string.wr_n_whose_info), { listOf("mine" to s(R.string.wr_n_whose_mine), "all" to s(R.string.wr_n_whose_all)) },
                        { prefs.remindWhose }, { v -> mine { prefs.remindWhose = v } }, visible = { joined }),
                    SettingsRow.Action(s(R.string.wr_n_use_household), s(R.string.wr_n_use_household_info), visible = { joined && prefs.ownReminders }) {
                        prefs.useHousehold()
                        prefs.touchReminders()
                        Reminders.schedule(this)
                        WarrantySync.soon(this)
                        screen.draw()
                    },
                )
            ),
            // admins: the starting point for everyone in the household
            SettingsSection(
                s(R.string.wr_section_household), listOf(
                    SettingsRow.Note(s(R.string.wr_household_note)),
                    SettingsRow.Choice(s(R.string.wr_n_days), null, { dayOptions(house.remind) },
                        { house.remind.joinToString(",") }, { v -> household(house.copy(remind = Reminders.parse(v).orEmpty())) }),
                    SettingsRow.Choice(s(R.string.wr_n_hour), null, { hourOptions(house.hour) }, { house.hour }, { v -> household(house.copy(hour = v)) }),
                    SettingsRow.Choice(s(R.string.wr_s_soon), null, { (listOf(7, 14, 30, 60, 90) + listOfNotNull(house.soonDays.takeIf { it !in listOf(7, 14, 30, 60, 90) })).map { it to resources.getQuantityString(R.plurals.wr_days, it, it) } },
                        { house.soonDays }, { v -> household(house.copy(soonDays = v)) }),
                    SettingsRow.Toggle(s(R.string.wr_n_expired), null, { house.expired }, { v -> household(house.copy(expired = v)) }),
                    SettingsRow.Choice(s(R.string.wr_n_claims), null, { claimOptions(house.claimDays) },
                        { house.claimDays }, { v -> household(house.copy(claimDays = v)) }),
                ).takeIf { joined && prefs.isAdmin }.orEmpty(),
            ),
        ).filter { it.rows.isNotEmpty() })
    }

    private fun household(d: Household.Defaults) {
        toast(R.string.wr_household_saving)
        WarrantySync.saveHousehold(this, d) { problem ->
            runOnUiThread {
                toast(problem ?: s(R.string.wr_household_saved))
                if (!isDestroyed) screen.draw()
            }
        }
    }

    // ---------------------------------------------------------------------------------------------- import and export

    private fun dataSections() = listOf(
        SettingsSection(
            s(R.string.wr_section_bring_in), listOf(
                SettingsRow.Action(s(R.string.wr_from_warracker), s(R.string.wr_from_warracker_info), icon = R.drawable.wr_ic_shield) { warracker() },
                SettingsRow.Action(s(R.string.wr_from_sheet), s(R.string.wr_from_sheet_info), icon = org.fossify.commons.R.drawable.plenty_ic_import) {
                    open(arrayOf("text/csv", "text/comma-separated-values", "text/plain", "application/vnd.ms-excel", "*/*")) { uri -> bringIn(uri) { input -> Importer.sheet(this, input) } }
                },
                SettingsRow.Action(s(R.string.wr_from_backup), s(R.string.wr_from_backup_info), icon = org.fossify.commons.R.drawable.plenty_ic_backup) {
                    open(arrayOf("application/zip", "application/json", "*/*")) { uri -> bringIn(uri) { input -> Importer.backup(this, input) } }
                },
            )
        ),
        SettingsSection(
            s(R.string.wr_section_save_out), listOf(
                SettingsRow.Action(s(R.string.wr_to_sheet), s(R.string.wr_to_sheet_info), icon = org.fossify.commons.R.drawable.plenty_ic_data) {
                    save("plenty-warranty-${stamp()}.csv", "text/csv") { out -> out.write(WarrackerCsv.write(store.all()).toByteArray()) }
                },
                SettingsRow.Action(s(R.string.wr_to_backup), s(R.string.wr_to_backup_info), icon = org.fossify.commons.R.drawable.plenty_ic_backup) {
                    save("plenty-warranty-${stamp()}.zip", "application/zip") { out -> Backup.write(out, store.all()) { a -> store.fileOf(a)?.inputStream() } }
                },
                SettingsRow.Action(s(R.string.wr_to_pdf), s(R.string.wr_to_pdf_info), icon = org.fossify.commons.R.drawable.plenty_ic_data) {
                    save("warranties-${stamp()}.pdf", "application/pdf") { out ->
                        Pdf.write(this, store.all().filter { !it.archived }.sortedBy { it.name.lowercase() }, out)
                    }
                },
                SettingsRow.Note(s(R.string.wr_everything_note)),
            )
        ),
        SettingsSection(
            s(R.string.wr_section_coming), listOf(
                SettingsRow.Note(s(R.string.wr_paperless_soon)),
            )
        ),
    )

    private fun stamp() = SimpleDateFormat("yyyy-MM-dd", Locale.US).format(Date())

    private fun bringIn(uri: Uri, how: (java.io.InputStream) -> String) {
        toast(R.string.wr_importing)
        background({ contentResolver.openInputStream(uri)?.use(how) ?: throw IllegalArgumentException(s(R.string.wr_file_unreadable)) }) { message, problem ->
            toast(problem ?: message ?: "")
        }
    }

    /** Bring everything across from a Warracker server: its address, your name and password (used once, never kept). */
    private fun warracker() {
        val pad = PlentyUi.dp(this, 24)
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, PlentyUi.dp(this@WarrantySettingsActivity, 8), pad, 0)
        }
        fun field(hint: String, value: String, type: Int, action: Int) = EditText(this).apply {
            this.hint = hint
            contentDescription = hint
            setText(value)
            inputType = type
            isSingleLine = true
            imeOptions = action
            minHeight = PlentyUi.dp(this@WarrantySettingsActivity, 48)
            setTextColor(getProperTextColor())
            PlentyUi.readableHint(this)
            box.addView(this, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT))
        }
        box.addView(PlentyUi.text(this, s(R.string.wr_warracker_intro), 0.9f).apply { setPadding(0, 0, 0, PlentyUi.dp(this@WarrantySettingsActivity, 8)) })
        val url = field(s(R.string.wr_warracker_url), prefs.warrackerUrl, InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI, EditorInfo.IME_ACTION_NEXT)
        val user = field(s(R.string.wr_warracker_user), prefs.warrackerUser, InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS, EditorInfo.IME_ACTION_NEXT)
        val pass = field(s(R.string.wr_warracker_password), "", InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD, EditorInfo.IME_ACTION_DONE)
        val scroll = android.widget.ScrollView(this).apply { addView(box) }
        PlentyAlertBuilder(this).setTitle(s(R.string.wr_from_warracker)).setView(scroll)
            .setPositiveButton(R.string.wr_warracker_go) { _, _ ->
                val u = url.text.toString().trim()
                val n = user.text.toString().trim()
                val p = pass.text.toString()
                if (u.isEmpty() || n.isEmpty() || p.isEmpty()) {
                    toast(R.string.wr_warracker_fill)
                    return@setPositiveButton
                }
                prefs.warrackerUrl = u
                prefs.warrackerUser = n
                val progress = PlentyAlertBuilder(this).setTitle(s(R.string.wr_from_warracker)).setMessage(s(R.string.wr_warracker_signing_in)).setCancelable(false).show()
                background({
                    Warracker.bringAcross(this, u, n, p) { done, total ->
                        runOnUiThread { if (!isDestroyed) progress.setMessage(getString(R.string.wr_warracker_progress, done, total)) }
                    }
                }) { added, problem ->
                    progress.dismiss()
                    if (problem != null) toast(problem)
                    else toast(resources.getQuantityString(R.plurals.wr_imported, added ?: 0, added ?: 0))
                }
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .show()
    }

    // files out and in, through Android's file picker
    private fun save(name: String, mime: String, write: (java.io.OutputStream) -> Unit) {
        // with a backup password set, a file saved out here isn't locked with it: said first, so nothing leaves
        // unlocked without you knowing (Choose what to export makes a locked one)
        if (org.plentysoftware.share.PlentyBackupLock.isSet(this)) {
            org.plentysoftware.ui.PlentyDialogs.show(this, s(R.string.wr_export_unlocked_title), s(R.string.wr_export_unlocked_text),
                s(R.string.wr_export_anyway), { pickAndSave(name, mime, write) }, s(org.fossify.commons.R.string.cancel))
            return
        }
        pickAndSave(name, mime, write)
    }

    private fun pickAndSave(name: String, mime: String, write: (java.io.OutputStream) -> Unit) {
        saving = { uri ->
            background({ contentResolver.openOutputStream(uri, "wt")?.use(write) ?: throw IllegalArgumentException(s(R.string.wr_went_wrong)) }) { _, problem ->
                toast(problem ?: s(R.string.wr_saved_file))
            }
        }
        try {
            startActivityForResult(Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType(mime).putExtra(Intent.EXTRA_TITLE, name), REQ_SAVE)
        } catch (_: Exception) {
            toast(R.string.wr_no_app)
        }
    }

    private fun open(types: Array<String>, then: (Uri) -> Unit) {
        opening = then
        try {
            startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*").putExtra(Intent.EXTRA_MIME_TYPES, types), REQ_OPEN)
        } catch (_: Exception) {
            toast(R.string.wr_no_app)
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onActivityResult(requestCode: Int, resultCode: Int, resultData: Intent?) {
        super.onActivityResult(requestCode, resultCode, resultData)
        val uri = resultData?.data
        when (requestCode) {
            REQ_SAVE -> {
                val then = saving
                saving = null
                if (resultCode == RESULT_OK && uri != null) then?.invoke(uri)
            }
            REQ_OPEN -> {
                val then = opening
                opening = null
                if (resultCode == RESULT_OK && uri != null) then?.invoke(uri)
            }
        }
    }

    companion object {
        const val NEW = "new_warranties"
        const val LIST = "warranty_list"
        const val WARRANTIES = "warranties"
        const val NOTIFY = "notify"
        const val IMPORT = "import"
        const val ABOUT = "about"
        const val REPO = "https://github.com/plentysoftware/plenty-warranty"
        private const val REQ_SAVE = 4201
        private const val REQ_OPEN = 4202

        /** The orders the warranty list can be in (Settings > Warranty list, and the sort button over the list). */
        fun sortChoices(c: android.content.Context) = listOf(
            "ends" to c.getString(R.string.wr_sort_ends), "name" to c.getString(R.string.wr_sort_name), "bought" to c.getString(R.string.wr_sort_bought),
            "added" to c.getString(R.string.wr_sort_added), "price" to c.getString(R.string.wr_sort_price),
        )
    }
}
