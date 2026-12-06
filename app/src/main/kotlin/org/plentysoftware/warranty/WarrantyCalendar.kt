package org.plentysoftware.warranty

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.provider.CalendarContract
import org.fossify.commons.extensions.toast
import java.time.LocalDate
import java.time.ZoneId
import java.time.ZoneOffset

/**
 * Add to calendar: the day a warranty ends, as an all-day event. With Plenty Connect it goes straight onto your own
 * calendar on your server (PlentyCalendarBridge), with a reminder before it; without it (or if the server can't take it
 * just now) it goes through Android's usual "add an event" chooser, which lists every calendar app on the phone (Plenty
 * Calendar, Google Calendar, Outlook...). Never its serial numbers or price.
 */
object WarrantyCalendar {
    /**
     * The reminder before the day, in days: the first one Warranty itself gives for it (its own, or your usual ones),
     * or 30 days (the household's usual first reminder) when there are none.
     */
    fun reminderDays(w: Warranty, usual: List<Int>): Int = (w.remind ?: usual).filter { it > 0 }.maxOrNull() ?: DEFAULT_DAYS

    const val DEFAULT_DAYS = 30

    /** All-day events are given as the day's midnight in UTC (Android's calendar rule), whatever the phone's zone. */
    fun utcMidnight(d: LocalDate): Long = d.atStartOfDay(ZoneOffset.UTC).toInstant().toEpochMilli()

    /** Noon on the day in this phone's zone: "any time on the day" for PlentyCalendarBridge. */
    fun localNoon(d: LocalDate, zone: ZoneId = ZoneId.systemDefault()): Long = d.atTime(12, 0).atZone(zone).toInstant().toEpochMilli()

    fun title(context: Context, w: Warranty) = context.getString(R.string.wr_cal_title, w.name.ifEmpty { context.getString(R.string.wr_untitled) })

    fun notes(context: Context, w: Warranty) = listOfNotNull(
        listOf(w.brand, w.model).filter { it.isNotEmpty() }.joinToString(" ").ifEmpty { null },
        w.vendor.takeIf { it.isNotEmpty() }?.let { context.getString(R.string.wr_f_store) + ": " + it },
        context.getString(R.string.wr_cal_note),
    ).joinToString("\n")

    /** Android's "add an event" request, filled in. */
    fun intent(context: Context, w: Warranty, end: LocalDate): Intent {
        val day = utcMidnight(end)
        return Intent(Intent.ACTION_INSERT).setData(CalendarContract.Events.CONTENT_URI)
            .putExtra(CalendarContract.Events.TITLE, title(context, w))
            .putExtra(CalendarContract.EXTRA_EVENT_ALL_DAY, true)
            .putExtra(CalendarContract.EXTRA_EVENT_BEGIN_TIME, day)
            .putExtra(CalendarContract.EXTRA_EVENT_END_TIME, day + 24 * 60 * 60 * 1000L)
            .putExtra(CalendarContract.Events.DESCRIPTION, notes(context, w))
            .putExtra(CalendarContract.Events.AVAILABILITY, CalendarContract.Events.AVAILABILITY_FREE)
    }

    fun add(a: Activity, w: Warranty, end: LocalDate, prefs: WarrantyPrefs) {
        if (!org.plentysoftware.connect.PlentyCalendarBridge.canAdd(a)) return chooser(a, w, end)
        val days = reminderDays(w, prefs.remindDays)
        val at = localNoon(end)
        val title = title(a, w)
        val notes = notes(a, w)
        // the server is asked away from the screen; if it can't take it, the chooser opens instead
        Thread {
            val ok = try {
                org.plentysoftware.connect.PlentyCalendarBridge.add(a, title, at, at, true, null, notes, days * 24 * 60)
            } catch (_: Exception) {
                false
            }
            a.runOnUiThread {
                if (a.isFinishing || a.isDestroyed) return@runOnUiThread
                if (ok) a.toast(a.resources.getQuantityString(R.plurals.wr_cal_added, days, days)) else chooser(a, w, end)
            }
        }.start()
    }

    private fun chooser(a: Activity, w: Warranty, end: LocalDate) {
        try {
            a.startActivity(Intent.createChooser(intent(a, w, end), a.getString(R.string.wr_add_to_calendar)))
        } catch (_: Exception) {
            a.toast(R.string.wr_no_app)
        }
    }
}
