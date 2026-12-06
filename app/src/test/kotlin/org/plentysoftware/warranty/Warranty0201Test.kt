package org.plentysoftware.warranty

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** 0.20.1: your reminder settings move with a reinstall instead of being left behind (and a second one made). */
class Warranty0201Test {
    private fun prefs() = JSONObject().put("kind", "prefs").put("own", false).put("updated", 1L)

    @Test
    fun reminderSettingsAreKnownByTheirName() {
        assertTrue(WarrantySync.isReminders("dev_IeapgNCy.reminders", prefs()))
        // a deleted one has no data: still the reminders record
        assertTrue(WarrantySync.isReminders("dev_IeapgNCy.reminders", null))
        // a warranty, and the household's settings, aren't
        assertFalse(WarrantySync.isReminders("dev_IeapgNCy.w1", JSONObject().put("kind", "warranty")))
        assertFalse(WarrantySync.isReminders(Household.ID, JSONObject().put("kind", "defaults")))
        // a warranty that happens to end with the word is only reminders when it says so
        assertFalse(WarrantySync.isReminders("dev_IeapgNCy.reminders", JSONObject().put("kind", "warranty")))
    }

    @Test
    fun theyMoveOntoTheNameThisPhoneSendsThemAs() {
        // restore moves a record onto <this phone's prefix> + the local id it returns
        val prefix = "dev_EvO-MaJF."
        assertEquals("dev_EvO-MaJF.reminders", prefix + WarrantySync.REMINDERS_LOCAL_ID)
    }
}
