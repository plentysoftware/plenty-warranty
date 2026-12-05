package org.plentysoftware.warranty

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.text.InputType
import android.widget.EditText
import android.widget.LinearLayout
import androidx.appcompat.app.AlertDialog
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.plentysoftware.connect.Connect
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/** Plenty Warranty's settings: the same pages, names and order as every Plenty app, with Warranty's own first. */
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
        WARRANTIES -> warranties()
        NOTIFY -> notify()
        // Your data: Move your data, then bringing warranties in and saving them out (every import and export together)
        SharedPages.YOUR_DATA, IMPORT -> SharedPages.yourData(this, dataSections())
        ABOUT -> about()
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
            appSections = listOf(
                SettingsSection(
                    s(R.string.wr_tab_warranties), listOf(
                        SettingsRow.Page(s(R.string.wr_s_warranties), R.drawable.wr_ic_shield, WARRANTIES, summary = { prefs.currency + " · " + lengthName(prefs.defaultMonths) }),
                    )
                ),
            ),
            notificationRows = listOf(
                SettingsRow.Page(s(R.string.wr_notification_settings), org.fossify.commons.R.drawable.plenty_ic_bell, NOTIFY, summary = { Words.reminders(this, prefs.remindDays) }),
            ),
            // Android's own notification settings are inside Notification settings, not here
            notifications = false,
            helpUrl = "$REPO#help",
            aboutPage = ABOUT,
        )
    }

    private fun lengthName(m: Int): String = when {
        m == 0 -> s(R.string.wr_length_none)
        m % 12 == 0 -> resources.getQuantityString(R.plurals.wr_years, m / 12, m / 12)
        else -> resources.getQuantityString(R.plurals.wr_months, m, m)
    }

    private fun warranties() = SettingsPage(
        WARRANTIES, s(R.string.wr_s_warranties), R.drawable.wr_ic_shield, s(R.string.wr_s_warranties_desc), listOf(
            SettingsSection(
                s(R.string.wr_s_new), listOf(
                    SettingsRow.Choice(s(R.string.wr_s_length), s(R.string.wr_s_length_info), { listOf(0, 3, 6, 12, 24, 36, 60).map { it to lengthName(it) } },
                        { prefs.defaultMonths }, { prefs.defaultMonths = it }),
                    SettingsRow.Action(s(R.string.wr_s_currency), s(R.string.wr_s_currency_info), value = { prefs.currency }) { a ->
                        ask(a, s(R.string.wr_s_currency), prefs.currency, InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS) { v ->
                            Money.code(v).takeIf { it.isNotEmpty() }?.let { prefs.currency = it } ?: toast(R.string.wr_s_currency_bad)
                        }
                    },
                    SettingsRow.Choice(s(R.string.wr_s_place), s(R.string.wr_s_place_info), {
                        listOf("private" to s(R.string.wr_s_place_mine), "household" to s(R.string.wr_household), "phone" to s(R.string.wr_phone_only))
                    }, { prefs.newPlace }, { prefs.newPlace = it }, visible = { joined }),
                )
            ),
            SettingsSection(
                s(R.string.wr_s_list), listOf(
                    SettingsRow.Choice(s(R.string.wr_s_sort), null, {
                        listOf("ends" to s(R.string.wr_sort_ends), "name" to s(R.string.wr_sort_name), "bought" to s(R.string.wr_sort_bought), "added" to s(R.string.wr_sort_added), "price" to s(R.string.wr_sort_price))
                    }, { prefs.sort }, { prefs.sort = it }),
                    SettingsRow.Choice(s(R.string.wr_s_soon), s(R.string.wr_s_soon_info), { listOf(7, 14, 30, 60, 90).map { it to resources.getQuantityString(R.plurals.wr_days, it, it) } },
                        { prefs.soonDays }, { prefs.soonDays = it; prefs.ownReminders = true; prefs.touchReminders() }),
                    SettingsRow.Toggle(s(R.string.wr_s_day_first), s(R.string.wr_s_day_first_info), { prefs.dayFirst }, { prefs.dayFirst = it; Dates.monthFirst = !it }),
                )
            ),
        )
    )

    // ---------------------------------------------------------------------------------------------- notifications

    private val dayChoices get() = listOf(listOf(90, 30, 7), listOf(60, 30, 7), listOf(30, 7), listOf(30, 7, 0), listOf(30), listOf(14, 3), listOf(7, 1), listOf(0), emptyList())
    private val hours get() = (6..21).map { it to java.time.LocalTime.of(it, 0).format(java.time.format.DateTimeFormatter.ofLocalizedTime(java.time.format.FormatStyle.SHORT)) }

    private fun notify(): SettingsPage {
        val house = Household.defaults(prefs)
        fun mine(change: () -> Unit) {
            change()
            prefs.ownReminders = true
            prefs.touchReminders()
            Reminders.schedule(this)
            WarrantySync.soon(this)
        }
        return SettingsPage(
            NOTIFY, s(R.string.wr_notification_settings), org.fossify.commons.R.drawable.plenty_ic_bell, s(R.string.wr_notify_desc), listOf(
                SettingsSection(
                    s(R.string.wr_section_reminders), listOf(
                        SettingsRow.Note(s(R.string.wr_using_household), visible = { joined && !prefs.ownReminders }),
                        SettingsRow.Choice(s(R.string.wr_n_days), s(R.string.wr_n_days_info), { dayChoices.map { it.joinToString(",") to Words.reminders(this, it) } },
                            { prefs.remindDays.joinToString(",") }, { v -> mine { prefs.remindDays = Reminders.parse(v).orEmpty() } }),
                        SettingsRow.Choice(s(R.string.wr_n_hour), s(R.string.wr_n_hour_info), { hours }, { prefs.remindHour }, { v -> mine { prefs.remindHour = v } }),
                        SettingsRow.Toggle(s(R.string.wr_n_expired), s(R.string.wr_n_expired_info), { prefs.remindExpired }, { v -> mine { prefs.remindExpired = v } }),
                        SettingsRow.Choice(s(R.string.wr_n_claims), s(R.string.wr_n_claims_info), { listOf(0, 7, 14, 30).map { it to if (it == 0) s(R.string.wr_never) else resources.getQuantityString(R.plurals.wr_every_days, it, it) } },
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
                        SettingsRow.Choice(s(R.string.wr_n_days), null, { dayChoices.map { it.joinToString(",") to Words.reminders(this, it) } },
                            { house.remind.joinToString(",") }, { v -> household(house.copy(remind = Reminders.parse(v).orEmpty())) }),
                        SettingsRow.Choice(s(R.string.wr_n_hour), null, { hours }, { house.hour }, { v -> household(house.copy(hour = v)) }),
                        SettingsRow.Choice(s(R.string.wr_s_soon), null, { listOf(7, 14, 30, 60, 90).map { it to resources.getQuantityString(R.plurals.wr_days, it, it) } },
                            { house.soonDays }, { v -> household(house.copy(soonDays = v)) }),
                        SettingsRow.Toggle(s(R.string.wr_n_expired), null, { house.expired }, { v -> household(house.copy(expired = v)) }),
                        SettingsRow.Choice(s(R.string.wr_n_claims), null, { listOf(0, 7, 14, 30).map { it to if (it == 0) s(R.string.wr_never) else resources.getQuantityString(R.plurals.wr_every_days, it, it) } },
                            { house.claimDays }, { v -> household(house.copy(claimDays = v)) }),
                        SettingsRow.Choice(s(R.string.wr_s_place), s(R.string.wr_household_place_info), { listOf("private" to s(R.string.wr_s_place_mine), "household" to s(R.string.wr_household)) },
                            { house.newPlace }, { v -> household(house.copy(newPlace = v)) }),
                    ).takeIf { joined && prefs.isAdmin }.orEmpty(),
                ),
                SettingsSection(
                    null, listOf(
                        SettingsRow.Action(s(R.string.wr_android_notifications), s(R.string.wr_android_notifications_info), icon = org.fossify.commons.R.drawable.plenty_ic_bell) { a ->
                            SharedPages.openNotificationSettings(a)
                        },
                    )
                ),
            ).filter { it.rows.isNotEmpty() }
        )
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

    private fun warracker() {
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(PlentyUi.dp(this@WarrantySettingsActivity, 24), PlentyUi.dp(this@WarrantySettingsActivity, 8), PlentyUi.dp(this@WarrantySettingsActivity, 24), 0)
        }
        fun field(hint: String, value: String, type: Int) = EditText(this).apply {
            this.hint = hint
            contentDescription = hint
            setText(value)
            inputType = type
            isSingleLine = true
            setTextColor(getProperTextColor())
            box.addView(this)
        }
        box.addView(PlentyUi.text(this, s(R.string.wr_warracker_intro), 0.9f).apply { setPadding(0, 0, 0, PlentyUi.dp(this@WarrantySettingsActivity, 8)) })
        val url = field(s(R.string.wr_warracker_url), prefs.warrackerUrl, InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI)
        val user = field(s(R.string.wr_warracker_user), prefs.warrackerUser, InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS)
        val pass = field(s(R.string.wr_warracker_password), "", InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD)
        AlertDialog.Builder(this).setTitle(s(R.string.wr_from_warracker)).setView(box)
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
                val progress = AlertDialog.Builder(this).setTitle(s(R.string.wr_from_warracker)).setMessage(s(R.string.wr_warracker_signing_in)).setCancelable(false).showPlenty(this)
                background({
                    Warracker.bringAcross(this, u, n, p) { done, total ->
                        runOnUiThread { progress.setMessage(getString(R.string.wr_warracker_progress, done, total)) }
                    }
                }) { added, problem ->
                    progress.dismiss()
                    if (problem != null) toast(problem)
                    else toast(resources.getQuantityString(R.plurals.wr_imported, added ?: 0, added ?: 0))
                }
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
    }

    private fun ask(a: Activity, title: String, value: String, type: Int, done: (String) -> Unit) {
        val field = EditText(a).apply {
            setText(value)
            inputType = type
            isSingleLine = true
            setSelection(text.length)
            setTextColor(getProperTextColor())
        }
        val holder = LinearLayout(a).apply { setPadding(PlentyUi.dp(a, 24), PlentyUi.dp(a, 8), PlentyUi.dp(a, 24), 0); addView(field, LinearLayout.LayoutParams(-1, -2)) }
        AlertDialog.Builder(a).setTitle(title).setView(holder)
            .setPositiveButton(android.R.string.ok) { _, _ -> done(field.text.toString().trim()); screen.draw() }
            .setNegativeButton(android.R.string.cancel, null).showPlenty(this)
    }

    // files out and in, through Android's file picker
    private fun save(name: String, mime: String, write: (java.io.OutputStream) -> Unit) {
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

    // ---------------------------------------------------------------------------------------------- about

    private fun about() = SettingsPage(
        ABOUT, s(R.string.wr_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.wr_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.wr_version), value = { BuildConfig.VERSION_NAME }) {},
                    SettingsRow.Action(s(R.string.wr_licence), value = { "GPL-3.0" }) { link(it, "$REPO/blob/main/LICENSE") },
                    SettingsRow.Action(s(R.string.wr_source_code), value = { REPO.removePrefix("https://") }) { link(it, REPO) },
                    SettingsRow.Action(s(R.string.wr_privacy_policy)) { link(it, org.plentysoftware.welcome.PlentyWelcome.PRIVACY_URL) },
                )
            ),
            SettingsSection(
                s(R.string.wr_section_thanks), listOf(
                    SettingsRow.Note(s(R.string.wr_credits)),
                    SettingsRow.Action("Warracker", value = { s(R.string.wr_ideas) }) { link(it, "https://github.com/sassanix/Warracker") },
                    SettingsRow.Action("Fossify Commons", value = { "GPL-3.0" }) { link(it, "https://github.com/FossifyOrg/Commons") },
                    SettingsRow.Action("schema.org Product", value = { "CC BY-SA 3.0" }) { link(it, "https://schema.org/Product") },
                    SettingsRow.Action(s(R.string.wr_every_library), value = { "apps.plentysoftware.org" }) { link(it, "https://apps.plentysoftware.org/credits/") },
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.wr_privacy)))),
        )
    )

    private fun link(activity: Activity, url: String) {
        try {
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: Exception) {
        }
    }

    companion object {
        const val WARRANTIES = "warranties"
        const val NOTIFY = "notify"
        const val IMPORT = "import"
        const val ABOUT = "about"
        const val REPO = "https://github.com/plentysoftware/plenty-warranty"
        private const val REQ_SAVE = 4201
        private const val REQ_OPEN = 4202
    }
}
