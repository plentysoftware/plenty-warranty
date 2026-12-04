package org.plentysoftware.warranty

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.temporal.ChronoUnit
import java.util.concurrent.TimeUnit

/**
 * When reminders come: a set number of days before a warranty ends (30 and 7 unless you or the household's admins
 * pick others), on the day it ends, and a nudge about a claim that's been open a while. Each one comes once.
 */
object Reminders {
    /** The days on offer in settings. */
    val CHOICES = listOf(90, 60, 30, 14, 7, 3, 1, 0)

    /** Whole days from 0 to 365, biggest first, no repeats; at most 6. */
    fun clean(days: List<Int>): List<Int> = days.filter { it in 0..365 }.distinct().sortedDescending().take(6)

    fun parse(s: String?): List<Int>? = s?.split(',')?.mapNotNull { it.trim().toIntOrNull() }?.let(::clean)

    /** Something to tell you about. [key] makes sure it's only said once. */
    data class Due(val key: String, val warrantyId: String, val kind: Kind, val days: Long, val claimId: String = "")

    enum class Kind { ENDING, ENDED, CLAIM }

    /**
     * What's due today for these warranties. [told]: the keys already said. Only the nearest reminder is said when
     * more than one is due (a warranty added 5 days before its end gets one "ends in 5 days", not three).
     */
    fun due(
        list: List<Warranty>, today: LocalDate, days: List<Int>, expired: Boolean, claimDays: Int, told: Set<String>,
    ): List<Due> {
        val out = ArrayList<Due>()
        for (w in list) {
            if (w.archived || w.lifetime) continue
            val end = w.expires()
            if (end != null) {
                val left = ChronoUnit.DAYS.between(today, end)
                val marks = w.remind ?: days
                // the smallest mark it has reached
                val hit = marks.filter { left in 0..it.toLong() }.minOrNull()
                if (hit != null && hit > 0 && left > 0) {
                    val key = "${w.id}:$end:$hit"
                    if (key !in told) out.add(Due(key, w.id, Kind.ENDING, left))
                }
                // on the day, or the first day you open the phone after it (up to a week)
                if ((expired && left in -7L..0L) || (hit == 0 && left == 0L)) {
                    val key = "${w.id}:$end:ended"
                    if (key !in told) out.add(Due(key, w.id, Kind.ENDED, left))
                }
            }
            if (claimDays > 0) for (c in w.claims) {
                if (!c.isOpen) continue
                val since = Dates.parse(c.date) ?: continue
                val waited = ChronoUnit.DAYS.between(since, today)
                if (waited < claimDays) continue
                // again every [claimDays] while it's open
                val round = waited / claimDays
                val key = "${w.id}:claim:${c.id}:$round"
                if (key !in told) out.add(Due(key, w.id, Kind.CLAIM, waited, c.id))
            }
        }
        return out
    }

    /** Which warranties remind you: yours, or everything you can change. */
    fun whose(list: List<Warranty>, whose: String): List<Warranty> = list.filter { it.isMine || (whose == "all" && !it.viewOnly) }

    private const val WORK = "warranty-reminders"

    /** Checks once a day, a little after the hour you picked (and whenever the app opens). */
    fun schedule(context: Context) {
        val prefs = WarrantyPrefs(context)
        val now = LocalDateTime.now()
        var next = now.toLocalDate().atTime(prefs.remindHour, 5)
        if (!next.isAfter(now)) next = next.plusDays(1)
        val delay = ChronoUnit.MINUTES.between(now, next).coerceAtLeast(1)
        val req = PeriodicWorkRequestBuilder<ReminderWorker>(24, TimeUnit.HOURS).setInitialDelay(delay, TimeUnit.MINUTES).build()
        try {
            WorkManager.getInstance(context).enqueueUniquePeriodicWork(WORK, ExistingPeriodicWorkPolicy.UPDATE, req)
        } catch (_: Exception) {
        }
    }

    /** Says what's due (from the worker, or when the app opens after the hour). */
    fun check(context: Context) {
        val prefs = WarrantyPrefs(context)
        if (java.time.LocalTime.now().hour < prefs.remindHour) return
        val told = context.getSharedPreferences("warranty_told", Context.MODE_PRIVATE)
        val said = told.getStringSet("keys", emptySet()).orEmpty()
        val store = WarrantyStore.get(context)
        val list = whose(store.all(), prefs.remindWhose)
        val due = due(list, Dates.today(), prefs.remindDays, prefs.remindExpired, prefs.claimDays, said)
        if (due.isEmpty()) return
        for (d in due) Notify.show(context, d, store.get(d.warrantyId) ?: continue)
        // keep what was said about warranties still here (old keys go, so the list stays small)
        val ids = store.all().map { it.id }.toSet()
        told.edit().putStringSet("keys", (said + due.map { it.key }).filter { it.substringBefore(':') in ids }.toSet()).apply()
    }
}

class ReminderWorker(context: Context, params: WorkerParameters) : Worker(context, params) {
    override fun doWork(): Result {
        try {
            Reminders.check(applicationContext)
        } catch (_: Exception) {
        }
        return Result.success()
    }
}

object Notify {
    const val ENDING = "warranty_ending"
    const val CLAIMS = "warranty_claims"

    fun channels(context: Context) {
        if (Build.VERSION.SDK_INT < 26) return
        val nm = context.getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(NotificationChannel(ENDING, context.getString(R.string.wr_channel_ending), NotificationManager.IMPORTANCE_DEFAULT).apply {
            description = context.getString(R.string.wr_channel_ending_desc)
        })
        nm.createNotificationChannel(NotificationChannel(CLAIMS, context.getString(R.string.wr_channel_claims), NotificationManager.IMPORTANCE_LOW).apply {
            description = context.getString(R.string.wr_channel_claims_desc)
        })
    }

    fun show(context: Context, d: Reminders.Due, w: Warranty) {
        val nm = context.getSystemService(NotificationManager::class.java) ?: return
        if (Build.VERSION.SDK_INT >= 33 && !nm.areNotificationsEnabled()) return
        val name = w.name.ifEmpty { context.getString(R.string.wr_untitled) }
        val end = w.expires()?.let { Words.date(it) }.orEmpty()
        val (title, text) = when (d.kind) {
            Reminders.Kind.ENDING -> context.resources.getQuantityString(R.plurals.wr_ends_in, d.days.toInt(), name, d.days.toInt()) to
                context.getString(R.string.wr_ends_on_check, end)
            Reminders.Kind.ENDED -> context.getString(R.string.wr_ended_title, name) to context.getString(R.string.wr_ended_text, end)
            Reminders.Kind.CLAIM -> context.getString(R.string.wr_claim_waiting_title, name) to
                context.resources.getQuantityString(R.plurals.wr_claim_waiting_text, d.days.toInt(), d.days.toInt())
        }
        val open = Intent(context, WarrantyActivity::class.java).putExtra(WarrantyActivity.EXTRA_ID, w.id).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        val pi = PendingIntent.getActivity(context, d.key.hashCode(), open, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val n = NotificationCompat.Builder(context, if (d.kind == Reminders.Kind.CLAIM) CLAIMS else ENDING)
            .setSmallIcon(R.drawable.wr_ic_shield)
            .setContentTitle(title)
            .setContentText(text)
            .setStyle(NotificationCompat.BigTextStyle().bigText(text))
            .setContentIntent(pi)
            .setAutoCancel(true)
            .setCategory(NotificationCompat.CATEGORY_REMINDER)
            .build()
        try {
            nm.notify(d.key.hashCode(), n)
        } catch (_: SecurityException) {
        }
    }
}
