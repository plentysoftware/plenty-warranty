package org.plentysoftware.warranty

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Find my product: what it reads from the kinds of product pages shops actually have. */
class ProductReaderTest {
    @Test
    fun schemaProductWithBrandOfferAndMpn() {
        val html = """
            <html><head><title>Samsung 65" Q80D QLED 4K Smart TV | JB Hi-Fi</title>
            <meta property="og:site_name" content="JB Hi-Fi">
            <script type="application/ld+json">
            {"@context":"https://schema.org","@type":"Product","name":"Samsung 65&quot; Q80D QLED 4K Smart TV",
             "brand":{"@type":"Brand","name":"Samsung"},"mpn":"QA65Q80DAWXXY","sku":"712345",
             "image":["https://www.jbhifi.com.au/cdn/q80d.jpg"],
             "category":"TV & Home Theatre > TVs",
             "offers":{"@type":"Offer","price":"2495.00","priceCurrency":"AUD","availability":"InStock"}}
            </script></head><body>Includes 2 Year Manufacturer's Warranty. Add a 3 year extended warranty for $199.</body></html>
        """.trimIndent()
        val f = ProductReader.fromHtml(html, "https://www.jbhifi.com.au/products/samsung-q80d")
        assertEquals("Samsung 65\" Q80D QLED 4K Smart TV", f.name)
        assertEquals("Samsung", f.brand)
        assertEquals("QA65Q80DAWXXY", f.model)
        assertEquals("TV and audio", f.category)
        assertEquals(2495.0, f.price!!, 0.001)
        assertEquals("AUD", f.currency)
        assertEquals("JB Hi-Fi", f.vendor)
        // the maker's warranty, not the extended one for sale
        assertEquals(24, f.months)
        assertEquals("Manufacturer", f.type)
        assertEquals("https://www.jbhifi.com.au/cdn/q80d.jpg", f.imageUrl)
    }

    @Test
    fun graphWithBreadcrumbsAndOfferArray() {
        val html = """
            <script type="application/ld+json">{"@context":"https://schema.org","@graph":[
              {"@type":"WebPage","name":"Bosch drill"},
              {"@type":"BreadcrumbList","itemListElement":[
                {"@type":"ListItem","position":1,"name":"Home"},
                {"@type":"ListItem","position":2,"item":{"name":"Power Tools"}}]},
              {"@type":["Product","IndividualProduct"],"name":"Bosch 18V Cordless Drill Kit","brand":"Bosch",
               "model":{"@type":"ProductModel","name":"GSR 18V-55"},
               "image":{"@type":"ImageObject","url":"/img/drill.webp"},
               "offers":[{"@type":"Offer","price":""},{"@type":"Offer","price":349,"priceCurrency":"aud",
                 "seller":{"@type":"Organization","name":"Total Tools"}}]}]}</script>
        """.trimIndent()
        val f = ProductReader.fromHtml(html, "https://shop.example.com.au/p/123")
        assertEquals("Bosch 18V Cordless Drill Kit", f.name)
        assertEquals("Bosch", f.brand)
        assertEquals("GSR 18V-55", f.model)
        assertEquals("Tools", f.category)
        assertEquals(349.0, f.price!!, 0.001)
        assertEquals("AUD", f.currency)
        assertEquals("Total Tools", f.vendor)
        assertEquals("https://shop.example.com.au/img/drill.webp", f.imageUrl)
        assertNull(f.months)
    }

    @Test
    fun warrantyPromiseInTheProductData() {
        val html = """<script type="application/ld+json">{"@type":"Product","name":"Dyson V15","brand":"Dyson",
            "offers":{"@type":"Offer","price":"1199","priceCurrency":"AUD",
            "warranty":{"@type":"WarrantyPromise","durationOfWarranty":{"@type":"QuantitativeValue","value":2,"unitCode":"ANN"}}}}</script>"""
        val f = ProductReader.fromHtml(html, "https://www.dyson.com.au/v15")
        assertEquals(24, f.months)
        assertEquals("Manufacturer", f.type)
        assertEquals("", f.category)
    }

    @Test
    fun openGraphOnlyShopsLikeShopify() {
        val html = """
            <meta property="og:site_name" content="Kettle &amp; Co">
            <meta property="og:title" content="Breville the Barista Express &ndash; Stainless">
            <meta property="product:price:amount" content="1,099.95">
            <meta property="product:price:currency" content="AUD">
            <meta property="og:image" content="//cdn.shopify.com/s/files/espresso.jpg">
            <meta name="product:brand" content="Breville">
        """.trimIndent()
        val f = ProductReader.fromHtml(html, "https://kettleandco.com.au/products/barista-express")
        assertEquals("Breville the Barista Express – Stainless", f.name)
        assertEquals("Breville", f.brand)
        assertEquals(1099.95, f.price!!, 0.001)
        assertEquals("AUD", f.currency)
        assertEquals("Kettle & Co", f.vendor)
        assertEquals("Kitchen", f.category)
        assertEquals("https://cdn.shopify.com/s/files/espresso.jpg", f.imageUrl)
    }

    @Test
    fun microdataPages() {
        val html = """
            <div itemscope itemtype="https://schema.org/Product">
              <h1 itemprop="name">Fisher &amp; Paykel 9kg Front Loader Washing Machine</h1>
              <span itemprop="brand">Fisher &amp; Paykel</span>
              <meta itemprop="mpn" content="WH9060J3">
              <span itemprop="price" content="1149.00">$1,149</span><meta itemprop="priceCurrency" content="AUD">
              <p>Warranty: 5 years parts and labour</p>
            </div>
        """.trimIndent()
        val f = ProductReader.fromHtml(html, "https://www.thegoodguys.com.au/fp-wh9060j3")
        assertEquals("Fisher & Paykel 9kg Front Loader Washing Machine", f.name)
        assertEquals("Fisher & Paykel", f.brand)
        assertEquals("WH9060J3", f.model)
        assertEquals(1149.0, f.price!!, 0.001)
        assertEquals("Laundry", f.category)
        assertEquals("thegoodguys.com.au", f.vendor)
        assertEquals(60, f.months)
    }

    @Test
    fun aPageWithNothingInItButATitle() {
        val f = ProductReader.fromHtml("<html><head><title>Cordless Stick Vacuum - Big W</title></head><body>Hello</body></html>", "https://www.bigw.com.au/x")
        assertEquals("Cordless Stick Vacuum", f.name)
        assertEquals("bigw.com.au", f.vendor)
        assertNull(f.price)
        assertTrue(f.brand.isEmpty())
    }

    @Test
    fun anEmptyPageIsEmpty() {
        val f = ProductReader.fromHtml("<html><body>Please enable JavaScript</body></html>", "https://example.com/")
        assertTrue(f.isEmpty)
    }

    @Test
    fun brokenJsonIsSkipped() {
        val html = """<script type="application/ld+json">{"@type":"Product", oops</script>
            <script type="application/ld+json">{"@type":"Product","name":"Kettle","offers":{"price":"79"}}</script>"""
        val f = ProductReader.fromHtml(html, "https://example.com/k")
        assertEquals("Kettle", f.name)
        assertEquals(79.0, f.price!!, 0.001)
    }

    @Test
    fun warrantyWords() {
        assertEquals(12, ProductReader.warrantyFromText("Comes with a 12 month warranty.")?.first)
        assertEquals(24, ProductReader.warrantyFromText("Two-year manufacturer's warranty")?.first)
        assertEquals(36, ProductReader.warrantyFromText("Warranty: 3 years")?.first)
        assertEquals(60, ProductReader.warrantyFromText("Warranty Period 5 Years")?.first)
        assertEquals(true, ProductReader.warrantyFromText("Limited lifetime warranty")?.second)
        assertNull(ProductReader.warrantyFromText("Free delivery on orders over 100"))
        // an extended warranty for sale doesn't beat the maker's
        assertEquals(12, ProductReader.warrantyFromText("Buy a 3 year extended warranty. 1 year manufacturer warranty included.")?.first)
        // the page's own words for the maker's
        assertEquals("Manufacturer", ProductReader.warrantyFromText("2 year limited warranty")?.third)
    }

    @Test
    fun specTablesLikeTheGoodGuysAndJbHiFi() {
        val html = """
            <title>Fisher &amp; Paykel 10kg Front Load Washer | The Good Guys</title>
            <table><tr><td>Model Number:</td><td>WH1060SG1</td></tr>
            <tr><td>Manufacturer&#8217;s Warranty:</td><td>2 Year</td></tr></table>
        """.trimIndent()
        val f = ProductReader.fromHtml(html, "https://www.thegoodguys.com.au/fisher-and-paykel-10kg-front-load-washer-wh1060sg1")
        assertEquals("Fisher & Paykel 10kg Front Load Washer", f.name)
        assertEquals("WH1060SG1", f.model)
        assertEquals(24, f.months)
        assertEquals("Manufacturer", f.type)
        assertEquals("HW-S800D/XY", ProductReader.modelFromText("Samsung S800D Soundbar MODEL: HW-S800D/XY SKU: 770800"))
        assertEquals("", ProductReader.modelFromText("Model: Classic"))
    }

    @Test
    fun prices() {
        assertEquals(1299.0, ProductReader.money("$1,299.00")!!, 0.001)
        assertEquals(1299.0, ProductReader.money("1.299,00 €")!!, 0.001)
        assertEquals(1299.5, ProductReader.money("1299,50")!!, 0.001)
        assertEquals(1299.0, ProductReader.money("1,299")!!, 0.001)
        assertEquals(49.0, ProductReader.money(49)!!, 0.001)
        assertNull(ProductReader.money("Call for price"))
        assertNull(ProductReader.money(""))
    }

    @Test
    fun categories() {
        assertEquals("Kitchen", Categories.match(listOf("Westinghouse 60cm fan forced oven")))
        assertEquals("Bathroom", Categories.match(listOf("Dyson Supersonic hair dryer")))
        assertEquals("Laundry", Categories.match(listOf("LG 8kg heat pump dryer")))
        assertEquals("Baby and kids", Categories.match(listOf("Britax car seat")))
        assertEquals("Outdoor", Categories.match(listOf("Dometic portable fridge 40L")))
        assertEquals("Heating and cooling", Categories.match(listOf("Daikin 7.1kW split system air conditioner")))
        assertEquals("Gaming", Categories.match(listOf("Logitech G502 gaming mouse")))
        assertEquals("Phones and tablets", Categories.match(listOf("Apple iPad Air 11-inch")))
        assertEquals("", Categories.match(listOf("Gift card")))
        // the shop's own category comes before the name
        assertEquals("Computers", Categories.match(listOf("Computers > Monitors", "Samsung Odyssey TV-like display")))
    }

    @Test
    fun linksAsTyped() {
        assertEquals("https://www.jbhifi.com.au/products/x", ProductReader.cleanUrl("https://www.jbhifi.com.au/products/x"))
        assertEquals("https://jbhifi.com.au/products/x", ProductReader.cleanUrl("jbhifi.com.au/products/x"))
        assertEquals("https://a.com/p", ProductReader.cleanUrl("Look at this https://a.com/p."))
        assertNull(ProductReader.cleanUrl("washing machine"))
        assertNull(ProductReader.cleanUrl(""))
        assertFalse(ProductReader.isPublic("http://192.168.1.10/thing"))
        assertFalse(ProductReader.isPublic("http://localhost/thing"))
    }

    @Test
    fun shoutedBrands() {
        assertEquals("Samsung", ProductReader.brandCase("SAMSUNG"))
        assertEquals("Fisher & Paykel", ProductReader.brandCase("FISHER & PAYKEL"))
        assertEquals("LG", ProductReader.brandCase("LG"))
        assertEquals("JBL", ProductReader.brandCase("JBL"))
        assertEquals("iRobot", ProductReader.brandCase("iRobot"))
    }

    @Test
    fun aCategoryPageIsNotAProduct() {
        val f = ProductReader.fromHtml("<title>Front Load Washing Machines | Buy a Quality Front Load Washer</title>", "https://www.thegoodguys.com.au/washing-machines")
        assertFalse(f.isProduct)
        assertTrue(ProductReader.fromHtml("""<script type="application/ld+json">{"@type":"Product","name":"X"}</script>""").isProduct)
    }

    @Test
    fun entities() {
        assertEquals("Fisher & Paykel – 9kg ’n’ more", ProductReader.decode("Fisher &amp; Paykel &#8211; 9kg &rsquo;n&#x2019; more"))
    }
}
