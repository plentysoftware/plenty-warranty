package org.plentysoftware.warranty

import android.content.Context
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle

/** How things are said: dates, time left, how long a warranty is, its status. */
object Words {
    private val medium = DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM)

    /** Dates as Format says (Settings > Format > Date format), once [follow] has been told; until then, the phone's. */
    @Volatile
    private var pattern: DateTimeFormatter? = null

    @Volatile
    var use24Hour = false
        private set

    /** Dates and times written the way Settings > Format says, and spreadsheets read the same way round. */
    fun follow(c: Context) {
        val f = org.plentysoftware.theme.PlentyRegion.dateFormat(c)
        pattern = try {
            DateTimeFormatter.ofPattern(f, java.util.Locale.getDefault())
        } catch (_: Exception) {
            null
        }
        use24Hour = org.plentysoftware.theme.PlentyRegion.use24Hour(c)
        Dates.monthFirst = f.startsWith("M")
    }

    fun date(d: LocalDate): String = d.format(pattern ?: medium)

    /** An hour of the day ("9:00 am", or "09:00"), as Format says. */
    fun hour(h: Int): String = java.time.LocalTime.of(h.coerceIn(0, 23), 0).format(DateTimeFormatter.ofPattern(if (use24Hour) "HH:mm" else "h:mm a", java.util.Locale.getDefault()))

    fun dateOf(s: String): String = Dates.parse(s)?.let(::date).orEmpty()

    /** "name", "name and brand", "name, brand and price". */
    fun list(c: Context, items: List<String>): String = when (items.size) {
        0 -> ""
        1 -> items[0]
        else -> items.dropLast(1).joinToString(", ") + " " + c.getString(R.string.wr_and) + " " + items.last()
    }

    /** "2 years", "1 year 6 months", "90 days", "For life". */
    fun length(c: Context, w: Warranty): String {
        if (w.lifetime) return c.getString(R.string.wr_lifetime)
        if (w.years == 0 && w.months == 0 && w.days == 0) return if (w.expiresOn.isNotEmpty()) c.getString(R.string.wr_until, dateOf(w.expiresOn)) else ""
        val r = c.resources
        return listOfNotNull(
            w.years.takeIf { it > 0 }?.let { r.getQuantityString(R.plurals.wr_years, it, it) },
            w.months.takeIf { it > 0 }?.let { r.getQuantityString(R.plurals.wr_months, it, it) },
            w.days.takeIf { it > 0 }?.let { r.getQuantityString(R.plurals.wr_days, it, it) },
        ).joinToString(" ")
    }

    /** "Ends in 12 days", "Ends today", "Ended 3 months ago", "For life", "No end date". */
    fun left(c: Context, w: Warranty, today: LocalDate = Dates.today()): String {
        if (w.lifetime) return c.getString(R.string.wr_lifetime)
        val d = w.daysLeft(today) ?: return c.getString(R.string.wr_no_end)
        val r = c.resources
        return when {
            d == 0L -> c.getString(R.string.wr_ends_today)
            d in 1L..59L -> r.getQuantityString(R.plurals.wr_ends_in_days, d.toInt(), d.toInt())
            d in 60L..729L -> (d / 30).toInt().let { r.getQuantityString(R.plurals.wr_ends_in_months, it, it) }
            d >= 730 -> (d / 365).toInt().let { r.getQuantityString(R.plurals.wr_ends_in_years, it, it) }
            d in -59L..-1L -> (-d).toInt().let { r.getQuantityString(R.plurals.wr_ended_days, it, it) }
            d in -729L..-60L -> (-d / 30).toInt().let { r.getQuantityString(R.plurals.wr_ended_months, it, it) }
            else -> (-d / 365).toInt().let { r.getQuantityString(R.plurals.wr_ended_years, it, it) }
        }
    }

    fun status(c: Context, s: Status): String = c.getString(when (s) {
        Status.ACTIVE -> R.string.wr_status_active
        Status.SOON -> R.string.wr_status_soon
        Status.EXPIRED -> R.string.wr_status_expired
        Status.LIFETIME -> R.string.wr_lifetime
        Status.NO_DATE -> R.string.wr_status_no_date
    })

    /** Green while covered, amber when it's ending soon, red once it's ended, blue for life, grey without a date. */
    fun colour(s: Status): Int = when (s) {
        Status.ACTIVE -> 0xFF2E7D4F.toInt()
        Status.SOON -> 0xFFB7791F.toInt()
        Status.EXPIRED -> 0xFFC0392B.toInt()
        Status.LIFETIME -> 0xFF2F6FB3.toInt()
        Status.NO_DATE -> 0xFF7A7A7A.toInt()
    }

    fun claimStatus(c: Context, s: String): String = c.getString(when (s) {
        Claim.SUBMITTED -> R.string.wr_claim_submitted
        Claim.IN_PROGRESS -> R.string.wr_claim_in_progress
        Claim.APPROVED -> R.string.wr_claim_approved
        Claim.DENIED -> R.string.wr_claim_denied
        Claim.RESOLVED -> R.string.wr_claim_resolved
        else -> R.string.wr_claim_cancelled
    })

    fun claimColour(s: String): Int = when (s) {
        Claim.SUBMITTED, Claim.IN_PROGRESS -> 0xFFB7791F.toInt()
        Claim.APPROVED, Claim.RESOLVED -> 0xFF2E7D4F.toInt()
        Claim.DENIED -> 0xFFC0392B.toInt()
        else -> 0xFF7A7A7A.toInt()
    }

    fun fileKind(c: Context, k: String): String = c.getString(when (k) {
        Attachment.RECEIPT -> R.string.wr_kind_receipt
        Attachment.PHOTO -> R.string.wr_kind_photo
        Attachment.MANUAL -> R.string.wr_kind_manual
        else -> R.string.wr_kind_other
    })

    fun size(bytes: Long): String = when {
        bytes < 1024 -> "$bytes B"
        bytes < 1024 * 1024 -> "${bytes / 1024} KB"
        else -> "%.1f MB".format(bytes / 1024.0 / 1024.0)
    }

    /** "30 and 7 days before", "1 day before and on the day", "On the day": short enough for a settings row. */
    fun reminders(c: Context, days: List<Int>): String {
        if (days.isEmpty()) return c.getString(R.string.wr_remind_none)
        val before = days.filter { it > 0 }.sortedDescending()
        val onDay = 0 in days
        val first = when {
            before.isEmpty() -> null
            before.size == 1 -> c.resources.getQuantityString(R.plurals.wr_remind_days_before, before[0], before[0])
            else -> c.getString(R.string.wr_remind_days_list, list(c, before.map { it.toString() }))
        }
        return when {
            first == null -> c.getString(R.string.wr_remind_on_day).replaceFirstChar { it.titlecase() }
            onDay -> first + " " + c.getString(R.string.wr_and) + " " + c.getString(R.string.wr_remind_on_day)
            else -> first
        }
    }
}
