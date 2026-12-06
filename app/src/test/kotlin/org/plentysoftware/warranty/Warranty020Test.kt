package org.plentysoftware.warranty

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.net.InetAddress
import java.time.LocalDate

/** 0.20.0: the household's usual length, safe fetching for Find my product, cleared fields sent as null, calendar. */
class Warranty020Test {
    private fun ip(vararg b: Int) = InetAddress.getByAddress(b.map { it.toByte() }.toByteArray())

    /** A pretend name lookup: shop.example is on the internet, nas.example and sneaky.example are at home. */
    private val lookup: (String) -> List<InetAddress> = { host ->
        when (host) {
            "shop.example", "cdn.example" -> listOf(ip(203, 0, 113, 7))
            "nas.example" -> listOf(ip(192, 168, 1, 10))
            "sneaky.example" -> listOf(ip(203, 0, 113, 8), ip(10, 0, 0, 1))
            else -> throw java.net.UnknownHostException(host)
        }
    }

    @Test
    fun householdUsualLength() {
        val d = Household.Defaults(defaultMonths = 24)
        assertEquals(24, d.toJson().getInt("defaultMonths"))
        assertEquals(d, Household.Defaults.fromJson(d.toJson()))
        // an older server (or never set): not said, and not sent, so the server keeps its own
        assertNull(Household.Defaults.fromJson(JSONObject().put("hour", 9)).defaultMonths)
        assertFalse(Household.Defaults().toJson().has("defaultMonths"))
        // out of range or not a whole number: not said
        assertNull(Household.Defaults.fromJson(JSONObject().put("defaultMonths", 5000)).defaultMonths)
        assertNull(Household.Defaults.fromJson(JSONObject().put("defaultMonths", 0)).defaultMonths)
        assertNull(Household.Defaults.fromJson(JSONObject().put("defaultMonths", 1.5)).defaultMonths)
        assertEquals(36, Household.Defaults.fromJson(JSONObject().put("defaultMonths", "36")).defaultMonths)
    }

    @Test
    fun newWarrantyLength() {
        val follow = WarrantyPrefs.HOUSEHOLD_MONTHS
        // joined: the household's, unless you picked your own
        assertEquals(24, Household.pickMonths(follow, 24, joined = true))
        assertEquals(6, Household.pickMonths(6, 24, joined = true))
        assertEquals(0, Household.pickMonths(0, 24, joined = true))
        // not joined, or the server doesn't say: 1 year
        assertEquals(12, Household.pickMonths(follow, 24, joined = false))
        assertEquals(12, Household.pickMonths(follow, null, joined = true))
        assertEquals(36, Household.pickMonths(36, null, joined = false))
    }

    @Test
    fun onlyWebAddressesAreRead() {
        assertNull(ProductReader.cleanUrl("file:///sdcard/Download/page.html"))
        assertNull(ProductReader.cleanUrl("content://com.android.providers/1"))
        assertNull(ProductReader.cleanUrl("javascript:alert(1)"))
        assertNull(ProductReader.cleanUrl("intent://x#Intent;end"))
        assertEquals("https://nas:8080/item", ProductReader.cleanUrl("nas:8080/item"))
        assertEquals("nas", ProductReader.hostOf("https://nas:8080/item"))
    }

    @Test
    fun internetPagesGoOverHttps() {
        assertEquals("https://shop.example/p", ProductReader.nextHop("http://shop.example/p", null, lookup))
        assertEquals("https://shop.example/p", ProductReader.nextHop("https://shop.example/p", null, lookup))
        assertNull(ProductReader.nextHop("ftp://shop.example/p", null, lookup))
        assertNull(ProductReader.nextHop("file:///etc/hosts", null, lookup))
    }

    @Test
    fun homeAddressesOnlyWhenTyped() {
        // an internet page (or its redirect, or its picture) can't send the app into your home network
        assertNull(ProductReader.nextHop("http://192.168.1.10/admin", null, lookup))
        assertNull(ProductReader.nextHop("http://127.0.0.1:8080/", null, lookup))
        assertNull(ProductReader.nextHop("https://nas.example/x", null, lookup))
        // a name with one address at home counts as home
        assertNull(ProductReader.nextHop("https://sneaky.example/x", null, lookup))
        // typed by the person: that place only
        assertEquals("http://192.168.1.10/item", ProductReader.nextHop("http://192.168.1.10/item", "192.168.1.10", lookup))
        assertNull(ProductReader.nextHop("http://192.168.1.11/item", "192.168.1.10", lookup))
        assertEquals("https://nas.example/item", ProductReader.nextHop("https://nas.example/item", "nas.example", lookup))
        assertFalse(ProductReader.isPublic("http://192.168.1.10/", lookup))
        assertTrue(ProductReader.isPublic("https://shop.example/", lookup))
        assertFalse(ProductReader.isPublic("https://nowhere.example/", lookup))
    }

    @Test
    fun clearedFieldsAreSentAsNull() {
        val w = Warranty(name = "Kettle", price = null, remind = null)
        val d = w.data()
        assertTrue(d.has("price") && d.isNull("price"))
        assertTrue(d.has("remind") && d.isNull("remind"))
        val back = Warranty.fromJson(JSONObject(d.toString()))
        assertNull(back.price)
        assertNull(back.remind)
        val priced = Warranty.fromJson(JSONObject(Warranty(name = "TV", price = 999.0, remind = listOf(30, 7)).data().toString()))
        assertEquals(999.0, priced.price!!, 0.001)
        assertEquals(listOf(30, 7), priced.remind)
    }

    @Test
    fun calendarReminder() {
        assertEquals(90, WarrantyCalendar.reminderDays(Warranty(remind = listOf(90, 30)), listOf(30, 7)))
        assertEquals(30, WarrantyCalendar.reminderDays(Warranty(), listOf(30, 7)))
        // no reminders (or only on the day): 30 days, the household's usual first one
        assertEquals(30, WarrantyCalendar.reminderDays(Warranty(remind = emptyList()), listOf(30, 7)))
        assertEquals(30, WarrantyCalendar.reminderDays(Warranty(), listOf(0)))
        assertEquals(1767225600000L, WarrantyCalendar.utcMidnight(LocalDate.of(2026, 1, 1)))
    }
}
