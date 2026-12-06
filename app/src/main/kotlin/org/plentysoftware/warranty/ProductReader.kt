package org.plentysoftware.warranty

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import org.json.JSONTokener
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

/**
 * Find my product: reads a shop's product page and picks out what it says about the product. Most shops describe
 * their products for search engines in the schema.org Product format (in a <script type="application/ld+json">), or
 * with Open Graph and microdata tags; this reads all three. Only the page you give is fetched, by the phone itself, the
 * way a browser would (and its picture, when it's out on the internet). Nothing goes anywhere else.
 */
object ProductReader {
    class Unreadable(message: String) : IOException(message)

    /** What a product page says. Anything it doesn't say is empty (or null). */
    data class Found(
        val name: String = "",
        val brand: String = "",
        val model: String = "",
        val category: String = "",
        val price: Double? = null,
        val currency: String = "",
        val vendor: String = "",
        /** How long the page says it's covered, in months (null: it doesn't say). */
        val months: Int? = null,
        val lifetime: Boolean = false,
        /** Manufacturer, Store, Extended... when the page says. */
        val type: String = "",
        val imageUrl: String = "",
        val url: String = "",
        /** The page describes a product (its product data, or a price): not just a page with a title. */
        val isProduct: Boolean = false,
    ) {
        val isEmpty get() = name.isEmpty() && brand.isEmpty() && model.isEmpty() && price == null
    }

    private const val MAX_PAGE = 8 * 1024 * 1024
    private const val MAX_IMAGE = 12 * 1024 * 1024

    /** The first web address in some text ("Look at this https://..."), or null. */
    fun findUrl(text: String?): String? = text?.let { Regex("https?://[^\\s<>\"']+").find(it)?.value?.trimEnd('.', ',', ')', ']') }

    /**
     * A web address as typed: "jbhifi.com.au/..." gets https:// in front. Null when it isn't one, or when it's any other
     * kind of address (file:, content:, javascript:...): only web pages are read.
     */
    fun cleanUrl(typed: String): String? {
        val t = typed.trim()
        if (t.isEmpty()) return null
        val found = findUrl(t)
        val url = when {
            found != null -> found
            // another kind of address ("file:///...", "content://..."); a port after a name ("nas:8080") is fine
            Regex("^[A-Za-z][A-Za-z0-9+.-]*:(?![0-9])").containsMatchIn(t) -> return null
            t.contains(' ') || !t.contains('.') && !t.contains(':') -> return null
            else -> "https://$t"
        }
        return url.takeIf { u -> hostOf(u).isNotEmpty() }
    }

    // ---------------------------------------------------------------------------------------------- fetching

    /** A web address's host ("www.jbhifi.com.au", "192.168.1.10"), lower case, or "" when it has none. */
    fun hostOf(url: String): String = try {
        URL(url).host.trim('[', ']').lowercase().trimEnd('.')
    } catch (_: Exception) {
        ""
    }

    /** Whether a web address is out on the internet (not this phone, or a device on your home network). */
    fun isPublic(url: String, lookup: (String) -> List<java.net.InetAddress> = { java.net.InetAddress.getAllByName(it).toList() }): Boolean = try {
        val host = hostOf(url)
        host.isNotEmpty() && !org.plentysoftware.PlentyNet.isLocal(host) && lookup(host).let { all ->
            all.isNotEmpty() && all.none { a -> org.plentysoftware.PlentyNet.isLocal(a) || a.isAnyLocalAddress || a.isMulticastAddress }
        }
    } catch (_: Exception) {
        false
    }

    /**
     * Where a fetch may go next. Out on the internet: always (plain http:// is made https://, so nothing on the way can
     * read or change it). This phone or your home network: only the very place the person typed ([typedLocal]: its
     * host, or null when they typed an internet address), never anywhere a page or a redirect points. Anything that
     * isn't a web address: never. Returns the address to fetch, or null when it mustn't be fetched.
     */
    fun nextHop(address: String, typedLocal: String?, lookup: (String) -> List<java.net.InetAddress> = { java.net.InetAddress.getAllByName(it).toList() }): String? {
        val lower = address.lowercase()
        if (!lower.startsWith("https://") && !lower.startsWith("http://")) return null
        val host = hostOf(address)
        if (host.isEmpty()) return null
        if (isPublic(address, lookup)) return if (lower.startsWith("http://")) "https://" + address.substring(7) else address
        if (typedLocal == null || host != typedLocal) return null
        // at home, plain http only where every address the name has is on your own network
        return address.takeIf { org.plentysoftware.PlentyNet.safeToConnect(it, lookup) }
    }

    /** The host the person typed, when it's on their own network (so Find my product may read it), else null. */
    fun typedLocalHost(url: String): String? = hostOf(url).takeIf { it.isNotEmpty() && !isPublic(url) }

    /** Fetches [url] (following up to five redirects, each one checked again by [nextHop]). */
    private fun fetch(context: Context, url: String, max: Int, accept: String, typedLocal: String?, refused: Int): Triple<ByteArray, String, String> {
        var address = url
        repeat(6) {
            address = nextHop(address, typedLocal) ?: throw Unreadable(context.getString(refused))
            val c = URL(address).openConnection() as HttpURLConnection
            try {
                c.instanceFollowRedirects = false
                c.connectTimeout = 15_000
                c.readTimeout = 20_000
                c.useCaches = false
                // a plain phone browser: some shops send nothing (or a "get our app" page) to anything else
                c.setRequestProperty("User-Agent", "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Mobile Safari/537.36")
                c.setRequestProperty("Accept", accept)
                c.setRequestProperty("Accept-Language", "en-AU,en;q=0.9")
                val code = c.responseCode
                if (code in 300..399) {
                    val next = c.getHeaderField("Location") ?: throw Unreadable(context.getString(R.string.wr_find_failed))
                    address = URL(URL(address), next).toString()
                    if (!address.startsWith("https://") && !address.startsWith("http://")) throw Unreadable(context.getString(R.string.wr_find_not_web))
                    return@repeat
                }
                // shops that keep robots out (a "checking your browser" page) answer 403, 429 or 503
                if (code == 403 || code == 429 || code == 503) throw Unreadable(context.getString(R.string.wr_find_blocked))
                if (code !in 200..299) throw Unreadable(context.getString(R.string.wr_find_answered, code))
                val type = c.contentType.orEmpty()
                val bytes = c.inputStream.use { input ->
                    val out = java.io.ByteArrayOutputStream()
                    val buf = ByteArray(16 * 1024)
                    while (true) {
                        val n = input.read(buf)
                        if (n < 0) break
                        out.write(buf, 0, n)
                        if (out.size() > max) throw Unreadable(context.getString(R.string.wr_find_too_big))
                    }
                    out.toByteArray()
                }
                return Triple(bytes, address, type)
            } finally {
                c.disconnect()
            }
        }
        throw Unreadable(context.getString(R.string.wr_find_failed))
    }

    /**
     * Reads the product at [url]. Throws [Unreadable] with words for people when it can't. [allowLocal]: the person
     * typed or pasted [url] themselves, so it may be on their own network; a link another app handed over is read only
     * when it's out on the internet.
     */
    fun read(context: Context, url: String, allowLocal: Boolean = true): Found {
        if (!url.startsWith("https://") && !url.startsWith("http://")) throw Unreadable(context.getString(R.string.wr_find_not_web))
        val (bytes, finalUrl, type) = try {
            // the page you gave: on your home network only if that's what you typed, and no redirect takes it there
            fetch(context, url, MAX_PAGE, "text/html,application/xhtml+xml", if (allowLocal) typedLocalHost(url) else null, R.string.wr_find_local_page)
        } catch (e: Unreadable) {
            throw e
        } catch (_: java.net.UnknownHostException) {
            throw Unreadable(context.getString(R.string.wr_find_offline))
        } catch (_: java.net.SocketTimeoutException) {
            throw Unreadable(context.getString(R.string.wr_find_slow))
        } catch (_: Exception) {
            throw Unreadable(context.getString(R.string.wr_find_failed))
        }
        val charset = Regex("charset=([\\w-]+)", RegexOption.IGNORE_CASE).find(type)?.groupValues?.get(1)
            ?.let { try { charset(it) } catch (_: Exception) { null } } ?: Charsets.UTF_8
        val found = fromHtml(String(bytes, charset), finalUrl)
        // the shop sent us somewhere else (a product it no longer sells goes to its category page): that page's
        // title isn't the product's name, so nothing is filled in from it
        if (!found.isProduct && pathOf(finalUrl) != pathOf(url)) throw Unreadable(context.getString(R.string.wr_find_moved))
        return found
    }

    private fun pathOf(u: String): String = try {
        URL(u).path.trimEnd('/').lowercase()
    } catch (_: Exception) {
        u
    }

    /**
     * The product's picture, saved as a photo of it (null when there's none, or it isn't a picture). [typed]: the
     * address the person gave: a page can't point its picture at your home network, unless it's the place they typed.
     */
    fun photo(context: Context, store: WarrantyStore, found: Found, typed: String, allowLocal: Boolean = true): Attachment? {
        val img = found.imageUrl
        if (!img.startsWith("https://") && !img.startsWith("http://")) return null
        return try {
            val (bytes, _, type) = fetch(context, img, MAX_IMAGE, "image/*", if (allowLocal) typedLocalHost(typed) else null, R.string.wr_find_local)
            val mime = type.substringBefore(';').trim().lowercase().takeIf { it.startsWith("image/") } ?: sniff(bytes) ?: return null
            if (mime == "image/svg+xml") return null
            val ext = when (mime) { "image/png" -> "png"; "image/webp" -> "webp"; "image/gif" -> "gif"; else -> "jpg" }
            val name = Files.safeName(found.name.ifEmpty { "Product" }.take(60)).ifEmpty { "Product" } + ".$ext"
            store.addFile(bytes.inputStream(), name, mime, Attachment.PHOTO)
        } catch (_: Exception) {
            null
        }
    }

    private fun sniff(b: ByteArray): String? = when {
        b.size > 3 && b[0] == 0xFF.toByte() && b[1] == 0xD8.toByte() -> "image/jpeg"
        b.size > 8 && b[0] == 0x89.toByte() && b[1] == 'P'.code.toByte() -> "image/png"
        b.size > 12 && String(b, 0, 4, Charsets.US_ASCII) == "RIFF" && String(b, 8, 4, Charsets.US_ASCII) == "WEBP" -> "image/webp"
        else -> null
    }

    // ---------------------------------------------------------------------------------------------- reading the page

    /** Everything a product page says about its product. Works without the internet (the tests use it). */
    fun fromHtml(html: String, pageUrl: String = ""): Found {
        val objects = ArrayList<JSONObject>()
        val scripts = Regex("<script[^>]*type\\s*=\\s*[\"']?application/ld\\+json[\"']?[^>]*>(.*?)</script>", setOf(RegexOption.DOT_MATCHES_ALL, RegexOption.IGNORE_CASE))
        for (m in scripts.findAll(html)) {
            val raw = m.groupValues[1].trim().removePrefix("<!--").removeSuffix("-->").trim()
            val value = try {
                JSONTokener(raw).nextValue()
            } catch (_: Exception) {
                continue
            }
            collect(value, objects, 0)
        }
        val products = objects.filter { isType(it, "Product", "ProductGroup", "IndividualProduct", "ProductModel", "Vehicle", "Car") }
        val product = products.maxByOrNull { score(it) }
        val crumbs = objects.filter { isType(it, "BreadcrumbList") }.flatMap { crumbNames(it) }

        val meta = metaTags(html)
        fun m(vararg keys: String) = keys.firstNotNullOfOrNull { k -> meta[k]?.takeIf { it.isNotBlank() } }.orEmpty()

        val offer = product?.let { firstOffer(it) }
        val words by lazy { textOf(html) }
        val siteName = m("og:site_name", "application-name")

        val name = clean(product?.let { text(it.opt("name")) }.orEmpty())
            .ifEmpty { clean(m("og:title", "twitter:title")).let { stripSite(it, siteName) } }
            .ifEmpty { clean(micro(html, "name")) }
            .ifEmpty { stripSite(clean(Regex("<title[^>]*>(.*?)</title>", setOf(RegexOption.DOT_MATCHES_ALL, RegexOption.IGNORE_CASE)).find(html)?.groupValues?.get(1).orEmpty()), siteName) }
        val brand = clean(product?.let { text(it.opt("brand")).ifEmpty { text(it.opt("manufacturer")) } }.orEmpty())
            .ifEmpty { clean(m("product:brand", "og:brand", "brand")) }
            .ifEmpty { clean(micro(html, "brand")) }
            .let(::brandCase)
        val model = clean(product?.let { text(it.opt("model")).ifEmpty { text(it.opt("mpn")) } }.orEmpty())
            .ifEmpty { clean(m("product:mfr_part_no", "product:model")) }
            .ifEmpty { clean(micro(html, "mpn").ifEmpty { micro(html, "model") }) }
            .ifEmpty { modelFromText(words) }

        val price = (offer?.let { o -> money(o.opt("price")) ?: money(o.opt("lowPrice")) ?: o.optJSONObject("priceSpecification")?.let { money(it.opt("price")) } }
            ?: money(m("product:price:amount", "og:price:amount", "product:sale_price:amount"))
            ?: money(micro(html, "price")))?.takeIf { it > 0 }
        val currency = (offer?.let { o -> o.optString("priceCurrency").ifEmpty { o.optJSONObject("priceSpecification")?.optString("priceCurrency").orEmpty() } }.orEmpty()
            .ifEmpty { m("product:price:currency", "og:price:currency") }
            .ifEmpty { micro(html, "priceCurrency") }).trim().uppercase().takeIf { it.matches(Regex("[A-Z]{3}")) }.orEmpty()

        val vendor = clean(offer?.let { text(it.opt("seller")) }.orEmpty()).takeIf { it.length <= 60 }.orEmpty()
            .ifEmpty { clean(siteName) }
            .ifEmpty { host(pageUrl) }

        // how long it's covered: what the page says in its product data, otherwise in its words
        val promise = (offer?.opt("warranty") ?: product?.opt("warranty"))?.let { warrantyFromSchema(it) }
        val worded = if (promise == null) warrantyFromText(words) else null
        val cover = promise ?: worded

        val category = Categories.match(
            listOfNotNull(product?.let { text(it.opt("category")) }, crumbs.joinToString(" "), m("product:category"), name).filter { it.isNotBlank() }
        )

        val image = product?.let { imageOf(it.opt("image")) }.orEmpty().ifEmpty { m("og:image:secure_url", "og:image", "twitter:image") }
        return Found(
            name = name.take(200),
            brand = brand.take(80),
            model = model.take(80),
            category = category,
            price = price,
            currency = currency,
            vendor = vendor.take(80),
            months = cover?.first,
            lifetime = cover?.second == true,
            type = cover?.third.orEmpty(),
            imageUrl = if (image.isEmpty()) "" else resolve(pageUrl, decode(image)),
            url = pageUrl,
            isProduct = product != null || price != null,
        )
    }

    /** "SAMSUNG" as Samsung (shops often shout a brand), but LG, JBL and HP stay as they are. */
    fun brandCase(b: String): String =
        if (b.length > 4 && b.none { it.isLowerCase() } && b.count { it.isLetter() } > 4)
            b.lowercase().split(' ').joinToString(" ") { w -> w.replaceFirstChar { it.titlecase() } }
        else b

    private fun collect(v: Any?, out: MutableList<JSONObject>, depth: Int) {
        if (depth > 12) return
        when (v) {
            is JSONArray -> for (i in 0 until v.length()) collect(v.opt(i), out, depth + 1)
            is JSONObject -> {
                out.add(v)
                v.optJSONArray("@graph")?.let { collect(it, out, depth + 1) }
                // a product group's variants, and things a page lists (an ItemPage's mainEntity)
                v.opt("hasVariant")?.let { collect(it, out, depth + 1) }
                v.opt("mainEntity")?.let { collect(it, out, depth + 1) }
                v.opt("itemListElement")?.let { if (isType(v, "ItemList")) collect(it, out, depth + 1) }
            }
        }
    }

    private fun isType(o: JSONObject, vararg types: String): Boolean {
        val t = o.opt("@type") ?: return false
        val names = when (t) {
            is JSONArray -> (0 until t.length()).map { t.optString(it) }
            else -> listOf(t.toString())
        }.map { it.substringAfterLast('/').substringAfterLast(':') }
        return names.any { n -> types.any { it.equals(n, true) } }
    }

    private fun score(o: JSONObject): Int = listOf("name", "brand", "model", "mpn", "offers", "image", "sku", "description").count { o.has(it) } +
        if (isType(o, "ProductGroup")) -1 else 0

    private fun firstOffer(p: JSONObject): JSONObject? {
        fun pick(v: Any?): JSONObject? = when (v) {
            is JSONArray -> (0 until v.length()).mapNotNull { pick(v.opt(it)) }.firstOrNull { money(it.opt("price")) != null } ?: (0 until v.length()).firstNotNullOfOrNull { pick(v.opt(it)) }
            is JSONObject -> if (isType(v, "AggregateOffer") && v.has("offers") && !v.has("lowPrice") && !v.has("price")) pick(v.opt("offers")) else v
            else -> null
        }
        return pick(p.opt("offers")) ?: p.optJSONArray("hasVariant")?.let { a -> (0 until a.length()).firstNotNullOfOrNull { a.optJSONObject(it)?.let { v -> pick(v.opt("offers")) } } }
    }

    private fun crumbNames(list: JSONObject): List<String> {
        val items = list.optJSONArray("itemListElement") ?: return emptyList()
        return (0 until items.length()).mapNotNull { i ->
            val e = items.optJSONObject(i) ?: return@mapNotNull null
            clean(e.optString("name").ifEmpty { e.optJSONObject("item")?.optString("name").orEmpty() }).takeIf { it.isNotEmpty() }
        }
    }

    /** A schema.org value in words: a string, a thing with a name ({"@type": "Brand", "name": ...}), or the first of a list. */
    private fun text(v: Any?): String = when (v) {
        null, JSONObject.NULL -> ""
        is String -> v
        is JSONObject -> v.optString("name").ifEmpty { v.optString("@value") }
        is JSONArray -> (0 until v.length()).map { text(v.opt(it)) }.firstOrNull { it.isNotBlank() }.orEmpty()
        is Number -> v.toString()
        else -> ""
    }

    private fun imageOf(v: Any?): String = when (v) {
        is String -> v
        is JSONObject -> v.optString("url").ifEmpty { v.optString("contentUrl") }
        is JSONArray -> (0 until v.length()).map { imageOf(v.opt(it)) }.firstOrNull { it.isNotBlank() }.orEmpty()
        else -> ""
    }

    /** A price as written: 1299, "1299.00", "$1,299.00", "1.299,00 €". Null when there's no number. */
    fun money(v: Any?): Double? {
        if (v is Number) return v.toDouble().takeIf { !it.isNaN() }
        val s = (v as? String)?.trim().orEmpty()
        if (s.isEmpty()) return null
        val digits = Regex("[0-9][0-9.,\\s]*").find(s)?.value?.replace(Regex("\\s"), "") ?: return null
        // "1.299,00": the comma is the decimal point; "1,299.00" and "1,299": the comma groups thousands
        val n = when {
            digits.contains(',') && digits.contains('.') -> if (digits.lastIndexOf(',') > digits.lastIndexOf('.')) digits.replace(".", "").replace(',', '.') else digits.replace(",", "")
            digits.contains(',') -> if (Regex(",\\d{1,2}$").containsMatchIn(digits)) digits.replace(',', '.') else digits.replace(",", "")
            else -> digits
        }
        return n.trimEnd('.').toDoubleOrNull()
    }

    /** schema.org's WarrantyPromise: {"durationOfWarranty": {"value": 2, "unitCode": "ANN"}, "warrantyScope": ...}. */
    private fun warrantyFromSchema(v: Any?): Triple<Int?, Boolean, String>? {
        val o = when (v) {
            is JSONObject -> v
            is JSONArray -> (0 until v.length()).firstNotNullOfOrNull { v.optJSONObject(it) }
            is String -> return warrantyFromText(v)
            else -> null
        } ?: return null
        val d = o.opt("durationOfWarranty")
        if (d is String) return warrantyFromText(d) ?: warrantyFromText("$d warranty")
        val q = d as? JSONObject ?: return o.optString("name").takeIf { it.isNotBlank() }?.let { warrantyFromText(it) }
        val value = q.optDouble("value", Double.NaN).takeIf { !it.isNaN() && it > 0 } ?: q.optString("value").toDoubleOrNull() ?: return null
        val unit = (q.optString("unitCode") + " " + q.optString("unitText")).lowercase()
        val months = when {
            Regex("\\bann\\b|year|yr").containsMatchIn(unit) -> (value * 12).toInt()
            Regex("\\bmon\\b|month").containsMatchIn(unit) -> value.toInt()
            Regex("\\bwee\\b|week").containsMatchIn(unit) -> maxOf(1, (value / 4.345).toInt())
            Regex("\\bday\\b|day").containsMatchIn(unit) -> maxOf(1, (value / 30.4).toInt())
            else -> (value * 12).toInt()
        }
        val scope = text(o.opt("warrantyScope")).lowercase()
        val type = if (scope.contains("extend")) "Extended" else "Manufacturer"
        return Triple(months.coerceIn(1, 1200), false, type)
    }

    private val NUMBER_WORDS = mapOf("one" to 1, "two" to 2, "three" to 3, "four" to 4, "five" to 5, "six" to 6, "seven" to 7, "ten" to 10, "twelve" to 12, "eighteen" to 18, "twenty-four" to 24, "thirty-six" to 36)

    /**
     * How long it's covered, from the page's words: "2 Year Manufacturer's Warranty", "Warranty: 12 months",
     * "lifetime warranty". The maker's warranty wins over any other the page offers (an extended one for sale, say).
     */
    fun warrantyFromText(text: String): Triple<Int?, Boolean, String>? {
        val t = text.lowercase().replace('\u00a0', ' ').replace('’', '\'').replace('‘', '\'').replace(Regex("\\s+"), " ")
        val num = "(\\d{1,3}|${NUMBER_WORDS.keys.joinToString("|")})"
        val unit = "(years?|yrs?|months?|mths?)"
        val kinds = "((?:manufacturer'?s?|maker'?s?|limited|standard|full|parts (?:and|&) labou?r|brand|express|product|extended|store|in[- ]store)\\s+){0,3}"
        val before = Regex("\\b$num[\\s-]*$unit'?\\s+$kinds(?:warranty|guarantee)")
        val after = Regex("\\b(?:manufacturer'?s?\\s+)?warranty(?:\\s*(?:period|length|duration|\\(months\\)|\\(years\\)))?\\s*[:\\-–]?\\s*$num[\\s-]*$unit\\b")
        data class Hit(val months: Int, val type: String, val at: Int)
        val hits = ArrayList<Hit>()
        fun months(n: String, u: String): Int? {
            val v = n.toIntOrNull() ?: NUMBER_WORDS[n] ?: return null
            return (if (u.startsWith("y")) v * 12 else v).takeIf { it in 1..1200 }
        }
        for (m in before.findAll(t)) {
            val mo = months(m.groupValues[1], m.groupValues[2]) ?: continue
            val words = m.value
            hits.add(Hit(mo, typeOf(words), m.range.first))
        }
        for (m in after.findAll(t)) {
            val mo = months(m.groupValues[1], m.groupValues[2]) ?: continue
            hits.add(Hit(mo, typeOf(m.value), m.range.first))
        }
        val life = Regex("\\b(?:limited )?lifetime (?:manufacturer'?s? )?(?:warranty|guarantee)").containsMatchIn(t)
        val maker = hits.filter { it.type == "Manufacturer" }
        val plain = hits.filter { it.type.isEmpty() }
        val best = maker.minByOrNull { it.at }
            ?: plain.groupBy { it.months }.maxByOrNull { (_, v) -> v.size * 1000 - v.minOf { it.at } / 1000 }?.value?.first()
        if (best == null && life) return Triple(null, true, "Lifetime")
        if (best == null) return hits.minByOrNull { it.at }?.let { Triple(it.months, false, it.type) }
        return Triple(best.months, false, best.type.ifEmpty { "Manufacturer" })
    }

    /** "MODEL: HW-S800D/XY", "Model Number: WH1160FG2", "Model no. ABC-123" in the page's words. */
    fun modelFromText(text: String): String {
        val m = Regex("\\bmodel(?:\\s+(?:number|no\\.?|#))?\\s*[:#]\\s*([A-Za-z0-9][A-Za-z0-9./_-]{2,30})", RegexOption.IGNORE_CASE).find(text) ?: return ""
        val v = m.groupValues[1].trimEnd('.', '-', '/')
        // a real model has a digit in it, and isn't a sentence's next word
        return if (v.any { it.isDigit() } && v.any { it.isLetter() }) v else ""
    }

    private fun typeOf(words: String): String = when {
        words.contains("extended") -> "Extended"
        words.contains("store") -> "Store"
        else -> if (Regex("manufacturer|maker|brand|limited|standard|parts").containsMatchIn(words)) "Manufacturer" else ""
    }

    /** The page's words, without its scripts, styles and tags. */
    fun textOf(html: String): String = decode(
        html.replace(Regex("<(script|style|noscript|svg)[^>]*>.*?</\\1>", setOf(RegexOption.DOT_MATCHES_ALL, RegexOption.IGNORE_CASE)), " ")
            .replace(Regex("<[^>]+>"), " ")
    ).replace(Regex("\\s+"), " ")

    /** Every <meta property|name="..." content="..."> on the page, first one of each kept. */
    private fun metaTags(html: String): Map<String, String> {
        val out = LinkedHashMap<String, String>()
        for (tag in Regex("<meta\\s[^>]*>", RegexOption.IGNORE_CASE).findAll(html)) {
            val t = tag.value
            fun attr(n: String) = Regex("\\b$n\\s*=\\s*(\"([^\"]*)\"|'([^']*)')", RegexOption.IGNORE_CASE).find(t)?.let { it.groupValues[2].ifEmpty { it.groupValues[3] } }
            val key = (attr("property") ?: attr("name") ?: attr("itemprop"))?.lowercase() ?: continue
            val value = attr("content") ?: continue
            if (key !in out) out[key] = decode(value)
        }
        return out
    }

    /** A microdata value: itemprop="price" content="..." (or the element's words). */
    private fun micro(html: String, prop: String): String {
        val tag = Regex("<[a-z0-9]+[^>]*\\bitemprop\\s*=\\s*[\"']$prop[\"'][^>]*>", RegexOption.IGNORE_CASE).find(html) ?: return ""
        Regex("\\bcontent\\s*=\\s*[\"']([^\"']*)[\"']", RegexOption.IGNORE_CASE).find(tag.value)?.let { return decode(it.groupValues[1]) }
        val rest = html.substring(tag.range.last + 1).take(300)
        return decode(rest.substringBefore('<')).trim()
    }

    private fun stripSite(title: String, site: String): String {
        var t = title
        for (sep in listOf(" | ", " - ", " – ", " — ", " :: ")) {
            val parts = t.split(sep)
            if (parts.size > 1) {
                val last = parts.last().trim()
                if ((site.isNotEmpty() && last.equals(site, true)) || (last.length < 30 && (last.contains('.') || parts.size > 2 || site.isEmpty()))) t = parts.dropLast(1).joinToString(sep)
            }
        }
        return t.trim()
    }

    private fun host(url: String): String = try {
        URL(url).host.removePrefix("www.").removePrefix("m.")
    } catch (_: Exception) {
        ""
    }

    fun resolve(base: String, href: String): String = try {
        if (href.startsWith("//")) "https:$href" else URL(URL(base), href).toString()
    } catch (_: Exception) {
        href
    }

    private fun clean(s: String): String = decode(s).replace(Regex("<[^>]+>"), " ").replace(Regex("\\s+"), " ").trim()

    /** HTML entities to letters (&amp; &#39; &quot; &#x2013;...). */
    fun decode(s: String): String {
        if (!s.contains('&')) return s
        return Regex("&(#x[0-9a-fA-F]+|#\\d+|[a-zA-Z]+);").replace(s) { m ->
            val e = m.groupValues[1]
            when {
                e.startsWith("#x") || e.startsWith("#X") -> e.substring(2).toIntOrNull(16)?.let { String(Character.toChars(it)) } ?: m.value
                e.startsWith("#") -> e.substring(1).toIntOrNull()?.takeIf { it in 1..0x10FFFF }?.let { String(Character.toChars(it)) } ?: m.value
                else -> ENTITIES[e.lowercase()] ?: m.value
            }
        }
    }

    private val ENTITIES = mapOf(
        "amp" to "&", "lt" to "<", "gt" to ">", "quot" to "\"", "apos" to "'", "nbsp" to " ", "ndash" to "–", "mdash" to "—",
        "rsquo" to "’", "lsquo" to "‘", "rdquo" to "”", "ldquo" to "“", "reg" to "®", "trade" to "™", "copy" to "©", "hellip" to "…",
        "times" to "×", "deg" to "°", "eacute" to "é",
    )
}

/** Which of Plenty Warranty's categories a product belongs in, from the shop's own words for it. */
object Categories {
    // checked in this order: the more particular first (a camping fridge is Outdoor, a car seat is Baby and kids)
    private val WORDS = listOf(
        "Baby and kids" to "baby|pram|stroller|car seat|cot|bassinet|nursery|breast pump|kids'?|toddler|toys?",
        "Gaming" to "gaming|console|playstation|ps5|ps4|xbox|nintendo|steam deck|video games?",
        "Cameras" to "cameras?|camera lens|lenses|mirrorless|dslr|gopro|action cam|drones?",
        "Phones and tablets" to "phones?|smartphones?|mobiles?|iphone|ipad|tablets?|galaxy|pixel|smart ?watch(es)?|wearables?|apple watch",
        "Computers" to "computers?|laptops?|notebooks?|macbook|desktops?|monitors?|printers?|keyboards?|mice|mouse|routers?|modems?|mesh wi-?fi|nas|hard drives?|ssd|networking|pc",
        "TV and audio" to "tvs?|televisions?|soundbars?|speakers?|headphones?|earbuds|earphones|audio|home theatre|projectors?|amplifiers?|turntables?|hi-?fi|av receivers?",
        "Bathroom" to "bathroom|shower|toothbrush(es)?|hair ?dryers?|hair straighteners?|shavers?|trimmers? for men|grooming",
        "Laundry" to "washing machines?|washers?|dryers?|laundry|irons?|garment steamers?",
        "Outdoor" to "camping|tents?|bbqs?|barbecues?|outdoor|portable fridges?|swags?|caravan|4wd|fishing|kayaks?",
        "Kitchen" to "kitchen|fridges?|refrigerators?|freezers?|microwaves?|ovens?|dishwashers?|kettles?|toasters?|coffee|espresso|barista|blenders?|air fryers?|cooktops?|rangehoods?|food processors?|stand mixers?|mixers?|cookware|thermomix|slow cookers?|pressure cookers?",
        "Heating and cooling" to "air ?con(ditioners?|ditioning)?|split system|heaters?|fans?|heat pumps?|dehumidifiers?|humidifiers?|air purifiers?|evaporative coolers?|heating|cooling",
        "Garden" to "mowers?|lawn|garden|trimmers?|whipper snippers?|blowers?|hedge|chainsaws?|pressure washers?|pool|irrigation",
        "Tools" to "drills?|saws?|power tools?|tools?|grinders?|impact drivers?|sanders?|multimeters?|welders?|compressors?|workshop",
        "Car" to "cars?|automotive|dash ?cams?|vehicles?|tyres?|car audio|jump starters?",
        "Bedroom" to "mattress(es)?|bed frames?|bedding|pillows?|electric blankets?|bedroom",
        "Furniture" to "furniture|sofas?|couch(es)?|desks?|office chairs?|chairs?|tables?|wardrobes?|bookcases?|drawers",
        "Health" to "health|blood pressure|thermometers?|massage|massagers?|bathroom scales?|hearing",
        "Sport" to "fitness|treadmills?|exercise bikes?|bikes?|bicycles?|e-?bikes?|sports?|gym|rowing machines?|golf",
        "Living room" to "vacuums?|robot vacuum|living room|lounge|lamps?|lighting",
    ).map { (cat, words) -> cat to Regex("\\b($words)\\b", RegexOption.IGNORE_CASE) }

    /** The first of [texts] (most trusted first: the shop's category, its breadcrumbs, then the name) that names one. */
    fun match(texts: List<String>): String {
        for (t in texts) {
            WORDS.firstOrNull { (_, r) -> r.containsMatchIn(t) }?.let { return it.first }
        }
        return ""
    }
}
