package org.plentysoftware.warranty

import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import java.io.ByteArrayOutputStream
import java.time.LocalDate

class DatesTest {
    @Before
    fun dayFirst() {
        Dates.monthFirst = false
    }

    @Test
    fun readsTheUsualWays() {
        assertEquals(LocalDate.of(2026, 3, 1), Dates.parse("2026-03-01"))
        assertEquals(LocalDate.of(2026, 3, 1), Dates.parse("2026-03-01T10:15:00Z"))
        assertEquals(LocalDate.of(2026, 3, 1), Dates.parse("2026/3/1"))
        assertEquals(LocalDate.of(2026, 3, 1), Dates.parse("01/03/2026"))
        assertEquals(LocalDate.of(2026, 3, 1), Dates.parse("1.3.26"))
        assertEquals(LocalDate.of(2026, 3, 1), Dates.parse("1 March 2026"))
        assertEquals(LocalDate.of(2026, 3, 1), Dates.parse("March 1, 2026"))
        assertEquals(LocalDate.of(2026, 3, 1), Dates.parse("1 Mar 26"))
    }

    @Test
    fun aNumberOver12CanOnlyBeTheDay() {
        assertEquals(LocalDate.of(2026, 3, 25), Dates.parse("03/25/2026"))
        assertEquals(LocalDate.of(2026, 3, 25), Dates.parse("25/03/2026"))
    }

    @Test
    fun monthFirstWhenThePhoneSays() {
        Dates.monthFirst = true
        assertEquals(LocalDate.of(2026, 1, 3), Dates.parse("01/03/2026"))
        Dates.monthFirst = false
    }

    @Test
    fun nonsenseIsNull() {
        assertNull(Dates.parse(""))
        assertNull(Dates.parse("null"))
        assertNull(Dates.parse("someday"))
        assertNull(Dates.parse("2026-02-30"))
        assertNull(Dates.parse("31/31/2026"))
        assertNull(Dates.parse("1/1/1800"))
    }
}

class MoneyTest {
    @Test
    fun amountsAsTyped() {
        assertEquals(1299.0, Money.parse("$1,299.00")!!, 0.001)
        assertEquals(1299.5, Money.parse("1.299,50 €")!!, 0.001)
        assertEquals(15.0, Money.parse("15")!!, 0.001)
        assertEquals(15.5, Money.parse("15,5")!!, 0.001)
        assertNull(Money.parse(""))
        assertNull(Money.parse("free"))
        assertNull(Money.parse("-5"))
    }

    @Test
    fun codes() {
        assertEquals("AUD", Money.code(" aud "))
        assertEquals("", Money.code("dollars"))
        assertEquals("", Money.code(null))
    }
}

class WarrantyModelTest {
    private val today = LocalDate.of(2026, 12, 5)

    @Test
    fun endsFromTheLength() {
        val w = Warranty(name = "Washer", purchaseDate = "2025-12-20", years = 1)
        assertEquals(LocalDate.of(2026, 12, 20), w.expires())
        assertEquals(15L, w.daysLeft(today))
        assertEquals(Status.SOON, w.status(today, 30))
        assertEquals(Status.ACTIVE, w.status(today, 14))
    }

    @Test
    fun aTypedEndDateWins() {
        val w = Warranty(purchaseDate = "2025-01-01", years = 5, expiresOn = "2026-01-01")
        assertEquals(LocalDate.of(2026, 1, 1), w.expires())
        assertEquals(Status.EXPIRED, w.status(today))
    }

    @Test
    fun lifetimeAndNoDate() {
        assertEquals(Status.LIFETIME, Warranty(lifetime = true, purchaseDate = "2020-01-01", years = 1).status(today))
        assertNull(Warranty(lifetime = true).expires())
        assertEquals(Status.NO_DATE, Warranty(years = 2).status(today))
        assertEquals(Status.NO_DATE, Warranty(purchaseDate = "2026-01-01").status(today))
    }

    @Test
    fun monthsAndDaysAddUp() {
        val w = Warranty(purchaseDate = "2026-01-31", months = 1, days = 3)
        // 31 Jan + 1 month = 28 Feb (2026 isn't a leap year), + 3 days = 3 March
        assertEquals(LocalDate.of(2026, 3, 3), w.expires())
    }

    @Test
    fun jsonRoundTrip() {
        val w = Warranty(
            name = "Laptop", brand = "Framework", model = "13", serials = listOf("FW1", "FW2"), category = "Computers",
            tags = listOf("work"), vendor = "JB Hi-Fi", type = "Manufacturer", purchaseDate = "2026-02-01", price = 1999.0,
            currency = "AUD", years = 3, url = "https://frame.work", notes = "Keep the box", remind = listOf(30, 7),
            files = listOf(Attachment(name = "receipt.pdf", mime = "application/pdf", size = 1234, file = "abc.pdf", hash = "a".repeat(43))),
            claims = listOf(Claim(date = "2026-06-01", status = Claim.IN_PROGRESS, number = "C-1", description = "Hinge")),
            remote = "dev.x", rev = 4, owner = "", share = "household",
        )
        val back = Warranty.fromJson(w.toJson())
        assertEquals(w.copy(updated = back.updated, created = back.created), back.copy(updated = back.updated, created = back.created))
        // what the server gets has no phone details
        val d = w.data()
        assertFalse(d.has("remote"))
        assertFalse(d.has("dirty"))
        assertFalse(d.getJSONArray("files").getJSONObject(0).has("file"))
        assertEquals("a".repeat(43), d.getJSONArray("files").getJSONObject(0).getString("hash"))
        assertEquals("2029-02-01", d.getString("expires"))
    }

    @Test
    fun fromJsonKeepsThingsToSize() {
        val o = JSONObject().put("name", "x".repeat(1000)).put("years", 5000).put("url", "javascript:alert(1)")
            .put("price", -3).put("currency", "dollars").put("purchaseDate", "garbage")
            .put("files", JSONArray().put(JSONObject().put("name", "a").put("file", "../../etc/passwd").put("kind", "weird")))
        val w = Warranty.fromJson(o)
        assertEquals(300, w.name.length)
        assertEquals(100, w.years)
        assertEquals("", w.url)
        assertNull(w.price)
        assertEquals("", w.currency)
        assertEquals("", w.purchaseDate)
        assertEquals("passwd", w.files[0].file)
        assertEquals(Attachment.OTHER, w.files[0].kind)
    }

    @Test
    fun searchLooksEverywhere() {
        val w = Warranty(name = "Fridge", brand = "Fisher & Paykel", serials = listOf("SN-99"), claims = listOf(Claim(number = "CASE77")))
        assertTrue(w.matches("fisher fridge"))
        assertTrue(w.matches("sn-99"))
        assertTrue(w.matches("case77"))
        assertFalse(w.matches("toaster"))
        assertTrue(w.matches(""))
    }

    @Test
    fun claimStatusesFromAnywhere() {
        assertEquals(Claim.IN_PROGRESS, Claim.status("in progress"))
        assertEquals(Claim.RESOLVED, Claim.status("refunded"))
        assertEquals(Claim.CANCELLED, Claim.status("canceled"))
        assertEquals(Claim.SUBMITTED, Claim.status("???"))
        assertTrue(Claim(status = Claim.SUBMITTED).isOpen)
        assertFalse(Claim(status = Claim.DENIED).isOpen)
    }
}

class CsvTest {
    @Test
    fun quotesCommasAndLines() {
        val rows = Csv.read("a,b,c\r\n\"x, y\",\"say \"\"hi\"\"\",\"two\nlines\"\n\n")
        assertEquals(listOf("a", "b", "c"), rows[0])
        assertEquals(listOf("x, y", "say \"hi\"", "two\nlines"), rows[1])
        assertEquals(2, rows.size)
    }

    @Test
    fun semicolonsAndTabs() {
        assertEquals(listOf("a", "b"), Csv.read("a;b\n1;2")[0])
        assertEquals(listOf("1", "2"), Csv.read("a\tb\n1\t2")[1])
    }

    @Test
    fun formulasAreKeptAsWords() {
        assertEquals("'=HYPERLINK(1)", Csv.cell("=HYPERLINK(1)"))
        assertEquals("-5", Csv.cell("-5"))
        assertEquals("\"a,b\"", Csv.cell("a,b"))
    }
}

class SheetTest {
    @Before
    fun dayFirst() {
        Dates.monthFirst = false
    }

    @Test
    fun warrackerRoundTrip() {
        val list = listOf(
            Warranty(name = "Drill", purchaseDate = "2026-01-10", years = 2, price = 199.0, currency = "AUD", serials = listOf("A1", "B,2"),
                vendor = "Bunnings", tags = listOf("tools"), notes = "Line one\nline two", model = "DHP", type = "Manufacturer", brand = "Makita", category = "Tools",
                claims = listOf(Claim(date = "2026-05-01", status = Claim.APPROVED, number = "77"))),
            Warranty(name = "Cast iron pan", lifetime = true, purchaseDate = "2024-06-01", archived = true),
        )
        val csv = WarrackerCsv.write(list)
        assertTrue(csv.startsWith("ProductName,PurchaseDate,WarrantyDurationYears,"))
        val back = SheetImport.read(csv, "USD", "no").warranties
        assertEquals(2, back.size)
        val d = back[0]
        assertEquals("Drill", d.name)
        assertEquals("2026-01-10", d.purchaseDate)
        assertEquals(2, d.years)
        assertEquals(199.0, d.price!!, 0.001)
        assertEquals(listOf("A1", "B,2"), d.serials)
        assertEquals("Line one\nline two", d.notes)
        assertEquals("Makita", d.brand)
        assertEquals("Tools", d.category)
        assertEquals(1, d.claims.size)
        assertEquals(Claim.APPROVED, d.claims[0].status)
        assertTrue(back[1].lifetime)
        assertTrue(back[1].archived)
    }

    @Test
    fun aHandMadeSheet() {
        val csv = "Item,Bought,Store,Warranty,Cost,Serial No\nTV,25/12/2025,JB Hi-Fi,2 years,\"\$1,499.00\",ABC\nKettle,1/2/2026,Kmart,12 months,29,\n,2026-01-01,Kmart,,,\n"
        val r = SheetImport.read(csv, "AUD", "no")
        assertEquals(2, r.warranties.size)
        assertEquals(1, r.skipped)
        val tv = r.warranties[0]
        assertEquals("2025-12-25", tv.purchaseDate)
        assertEquals(2, tv.years)
        assertEquals("JB Hi-Fi", tv.vendor)
        assertEquals("AUD", tv.currency)
        assertEquals(1499.0, tv.price!!, 0.001)
        assertEquals(listOf("ABC"), tv.serials)
        assertEquals(12, r.warranties[1].months)
        assertEquals(LocalDate.of(2027, 2, 1), r.warranties[1].expires())
    }

    @Test
    fun anEndDateOnly() {
        val r = SheetImport.read("Name,Expiry Date\nBlender,2027-05-01\n", "AUD", "no")
        assertEquals(LocalDate.of(2027, 5, 1), r.warranties[0].expires())
    }

    @Test(expected = IllegalArgumentException::class)
    fun notAListOfWarranties() {
        SheetImport.read("colour,size\nred,big\n", "AUD", "no")
    }
}

class BackupTest {
    @Test
    fun zipRoundTripWithFiles() {
        val a = Attachment(id = "11111111-2222-3333-4444-555555555555", name = "receipt.jpg", kind = Attachment.RECEIPT, mime = "image/jpeg", size = 3, file = "x.jpg")
        val w = Warranty(name = "Camera", purchaseDate = "2026-01-01", years = 1, files = listOf(a),
            claims = listOf(Claim(description = "Lens", files = listOf(a.copy(id = "99999999-2222-3333-4444-555555555555", kind = Attachment.OTHER)))))
        val out = ByteArrayOutputStream()
        Backup.write(out, listOf(w)) { "abc".byteInputStream() }
        val got = HashMap<String, String>()
        val back = Backup.read(out.toByteArray().inputStream(), "no") { path, input -> got[path] = input.readBytes().toString(Charsets.UTF_8) }
        assertEquals(1, back.size)
        assertEquals("Camera", back[0].name)
        assertEquals(Backup.path(a), back[0].files[0].file)
        assertEquals("abc", got[Backup.path(a)])
        assertEquals(2, got.size)
        assertEquals("Lens", back[0].claims[0].description)
    }

    @Test
    fun justTheJson() {
        val json = """{"app":"warranty","version":1,"warranties":[{"name":"Fan"}]}"""
        val back = Backup.read(json.byteInputStream(), "no") { _, _ -> }
        assertEquals("Fan", back[0].name)
    }

    @Test(expected = IllegalArgumentException::class)
    fun someoneElsesJson() {
        Backup.read("""{"app":"recipes"}""".byteInputStream(), "no") { _, _ -> }
    }

    @Test
    fun theSameOneIsntAddedTwice() {
        val a = Warranty(name = "TV ", purchaseDate = "2026-01-01", serials = listOf("1"))
        assertTrue(Backup.same(a, Warranty(name = "tv", purchaseDate = "2026-01-01", serials = listOf("1"))))
        assertFalse(Backup.same(a, Warranty(name = "tv", purchaseDate = "2026-01-02", serials = listOf("1"))))
    }

    @Test
    fun aBigFileIsStopped() {
        val s = LimitedStream(ByteArray(100).inputStream(), 50)
        try {
            s.readBytes()
            throw AssertionError("should have stopped")
        } catch (_: java.io.IOException) {
        }
        assertNull(ByteArray(100).inputStream().readUpTo(99))
        assertNotNull(ByteArray(100).inputStream().readUpTo(100))
    }
}

class RemindersTest {
    private val today = LocalDate.of(2026, 12, 5)

    private fun w(id: String, ends: String, remind: List<Int>? = null) = Warranty(id = id, name = id, expiresOn = ends, remind = remind)

    @Test
    fun theNearestMarkOnly() {
        // 5 days left with marks at 30 and 7: one reminder (the 7), not two
        val due = Reminders.due(listOf(w("a", "2026-12-10")), today, listOf(30, 7), expired = true, claimDays = 14, told = emptySet())
        assertEquals(1, due.size)
        assertEquals(Reminders.Kind.ENDING, due[0].kind)
        assertEquals(5L, due[0].days)
        assertTrue(due[0].key.endsWith(":7"))
    }

    @Test
    fun saidOnce() {
        val first = Reminders.due(listOf(w("a", "2026-12-25")), today, listOf(30, 7), true, 0, emptySet())
        assertEquals(1, first.size)
        val again = Reminders.due(listOf(w("a", "2026-12-25")), today, listOf(30, 7), true, 0, first.map { it.key }.toSet())
        assertTrue(again.isEmpty())
    }

    @Test
    fun notYet() {
        assertTrue(Reminders.due(listOf(w("a", "2027-06-01")), today, listOf(30, 7), true, 0, emptySet()).isEmpty())
    }

    @Test
    fun endedOnTheDayAndUpToAWeekAfter() {
        val d0 = Reminders.due(listOf(w("a", "2026-12-05")), today, listOf(30, 7), true, 0, emptySet())
        assertEquals(listOf(Reminders.Kind.ENDED), d0.map { it.kind })
        assertEquals(1, Reminders.due(listOf(w("a", "2026-11-30")), today, listOf(30), true, 0, emptySet()).size)
        assertTrue(Reminders.due(listOf(w("a", "2026-11-01")), today, listOf(30), true, 0, emptySet()).isEmpty())
        assertTrue(Reminders.due(listOf(w("a", "2026-12-05")), today, listOf(30), false, 0, emptySet()).isEmpty())
    }

    @Test
    fun itsOwnMarksAndNone() {
        assertEquals(1, Reminders.due(listOf(w("a", "2027-02-01", listOf(90))), today, listOf(7), true, 0, emptySet()).size)
        assertTrue(Reminders.due(listOf(w("a", "2026-12-06", emptyList())), today, listOf(7), false, 0, emptySet()).isEmpty())
    }

    @Test
    fun archivedAndLifetimeAreQuiet() {
        val list = listOf(w("a", "2026-12-06").copy(archived = true), Warranty(id = "b", lifetime = true))
        assertTrue(Reminders.due(list, today, listOf(7), true, 14, emptySet()).isEmpty())
    }

    @Test
    fun claimsWaiting() {
        val x = Warranty(id = "c", claims = listOf(Claim(id = "k", date = "2026-11-01", status = Claim.SUBMITTED), Claim(id = "z", date = "2026-01-01", status = Claim.RESOLVED)))
        val due = Reminders.due(listOf(x), today, listOf(7), true, 14, emptySet())
        assertEquals(1, due.size)
        assertEquals(Reminders.Kind.CLAIM, due[0].kind)
        assertEquals(34L, due[0].days)
        // the next nudge comes 14 days on
        assertTrue(Reminders.due(listOf(x), today.plusDays(1), listOf(7), true, 14, due.map { it.key }.toSet()).isEmpty())
        assertEquals(1, Reminders.due(listOf(x), today.plusDays(8), listOf(7), true, 14, due.map { it.key }.toSet()).size)
    }

    @Test
    fun cleanMarks() {
        assertEquals(listOf(30, 7, 0), Reminders.clean(listOf(7, 30, 7, -1, 0, 999)))
        assertEquals(listOf(30, 7), Reminders.parse("30, 7"))
        assertNull(Reminders.parse(null))
    }

    @Test
    fun whose() {
        val mine = Warranty(id = "m")
        val theirs = Warranty(id = "t", owner = "Sarah", viewOnly = false)
        val viewOnly = Warranty(id = "v", owner = "Dad", viewOnly = true)
        assertEquals(listOf("m"), Reminders.whose(listOf(mine, theirs, viewOnly), "mine").map { it.id })
        assertEquals(listOf("m", "t"), Reminders.whose(listOf(mine, theirs, viewOnly), "all").map { it.id })
    }
}

class WarrackerTest {
    @Test
    fun mapsAWarranty() {
        val o = JSONObject("""
            {"id":7,"product_name":"Dishwasher","purchase_date":"2025-03-01","expiration_date":"2027-03-01","is_lifetime":false,
             "warranty_duration_years":2,"warranty_duration_months":0,"warranty_duration_days":0,"purchase_price":899.5,"currency":"AUD",
             "vendor":"Harvey Norman","warranty_type":"Extended","model_number":"DW60","product_url":"https://example.com/dw",
             "notes":"Install date 3 March","serial_numbers":["S1","S2"],"tags":[{"id":1,"name":"Kitchen","color":"#fff"}],
             "invoice_path":"uploads/inv_1.pdf","product_photo_path":"uploads/photo.jpg","manual_path":null,"other_document_path":"",
             "invoice_url":"https://shop.example/inv","paperless_manual_id":12,"is_archived":true,
             "claims":[{"id":3,"claim_date":"2026-01-02","status":"In Progress","claim_number":"HN-1","description":"Leaks","resolution":null,"resolution_date":null,
               "documents":[{"id":1,"original_filename":"photo of leak.jpg","file_path":"uploads/claims/leak.jpg"}]}]}
        """.trimIndent())
        val w = Warracker.map(o, "USD")
        assertEquals("Dishwasher", w.name)
        assertEquals("2025-03-01", w.purchaseDate)
        assertEquals(2, w.years)
        assertEquals("", w.expiresOn)
        assertEquals(LocalDate.of(2027, 3, 1), w.expires())
        assertEquals(899.5, w.price!!, 0.001)
        assertEquals("AUD", w.currency)
        assertEquals(listOf("S1", "S2"), w.serials)
        assertEquals(listOf("Kitchen"), w.tags)
        assertEquals("Harvey Norman", w.vendor)
        assertEquals("DW60", w.model)
        assertTrue(w.archived)
        assertEquals(2, w.files.size)
        assertEquals(Warracker.REMOTE + "uploads/inv_1.pdf", w.files[0].file)
        assertEquals(Attachment.RECEIPT, w.files[0].kind)
        assertEquals("application/pdf", w.files[0].mime)
        assertEquals(Attachment.PHOTO, w.files[1].kind)
        assertEquals(w.files[1].id, w.cover)
        assertTrue(w.notes.contains("Install date"))
        assertTrue(w.notes.contains("Invoice: https://shop.example/inv"))
        assertTrue(w.notes.contains("Paperless-ngx"))
        assertEquals(1, w.claims.size)
        assertEquals(Claim.IN_PROGRESS, w.claims[0].status)
        assertEquals("", w.claims[0].resolution)
        assertEquals("photo of leak.jpg", w.claims[0].files[0].name)
    }

    @Test
    fun onlyAnEndDate() {
        val w = Warracker.map(JSONObject("""{"product_name":"Mower","purchase_date":"2026-01-01","expiration_date":"2028-06-30","purchase_price":null}"""), "AUD")
        assertEquals("2028-06-30", w.expiresOn)
        assertNull(w.price)
        assertEquals("AUD", w.currency)
    }
}

class HouseholdTest {
    @Test
    fun defaultsRoundTrip() {
        val d = Household.Defaults(remind = listOf(60, 14), hour = 18, soonDays = 45, expired = false, claimDays = 7, newPlace = "household")
        assertEquals(d, Household.Defaults.fromJson(d.toJson()))
    }

    @Test
    fun badDefaultsAreTamed() {
        val d = Household.Defaults.fromJson(JSONObject().put("hour", 99).put("soonDays", 0).put("newPlace", "everyone").put("remind", JSONArray().put(-4).put(400).put(7)))
        assertEquals(23, d.hour)
        assertEquals(1, d.soonDays)
        assertEquals("private", d.newPlace)
        assertEquals(listOf(7), d.remind)
    }
}
