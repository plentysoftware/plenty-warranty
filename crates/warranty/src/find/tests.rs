//! 0.20.4's ProductReaderTest and Warranty020Test, as vectors, plus the shop cases (JB Hi-Fi reads fully, The Good
//! Guys redirects a gone product, Bunnings blocks apps).

use super::*;
use crate::record::{Ctx, PHOTO};
use jiff::civil::Date;
use std::net::Ipv4Addr;

#[test]
fn schema_product_with_brand_offer_and_mpn() {
    let html = r#"<html><head><title>Samsung 65" Q80D QLED 4K Smart TV | JB Hi-Fi</title>
        <meta property="og:site_name" content="JB Hi-Fi">
        <script type="application/ld+json">
        {"@context":"https://schema.org","@type":"Product","name":"Samsung 65&quot; Q80D QLED 4K Smart TV",
         "brand":{"@type":"Brand","name":"Samsung"},"mpn":"QA65Q80DAWXXY","sku":"712345",
         "image":["https://www.jbhifi.com.au/cdn/q80d.jpg"],
         "category":"TV & Home Theatre > TVs",
         "offers":{"@type":"Offer","price":"2495.00","priceCurrency":"AUD","availability":"InStock"}}
        </script></head><body>Includes 2 Year Manufacturer's Warranty. Add a 3 year extended warranty for $199.</body></html>"#;
    let f = from_html(html, "https://www.jbhifi.com.au/products/samsung-q80d");
    assert_eq!(f.name, "Samsung 65\" Q80D QLED 4K Smart TV");
    assert_eq!(f.brand, "Samsung");
    assert_eq!(f.model, "QA65Q80DAWXXY");
    assert_eq!(f.category, "TV and audio");
    assert_eq!(f.price, Some(249_500));
    assert_eq!(f.currency, "AUD");
    assert_eq!(f.vendor, "JB Hi-Fi");
    assert_eq!(f.months, Some(24));
    assert_eq!(f.kind, "Manufacturer");
    assert_eq!(f.image_url, "https://www.jbhifi.com.au/cdn/q80d.jpg");
}

#[test]
fn graph_with_breadcrumbs_and_offer_array() {
    let html = r#"<script type="application/ld+json">{"@context":"https://schema.org","@graph":[
          {"@type":"WebPage","name":"Bosch drill"},
          {"@type":"BreadcrumbList","itemListElement":[
            {"@type":"ListItem","position":1,"name":"Home"},
            {"@type":"ListItem","position":2,"item":{"name":"Power Tools"}}]},
          {"@type":["Product","IndividualProduct"],"name":"Bosch 18V Cordless Drill Kit","brand":"Bosch",
           "model":{"@type":"ProductModel","name":"GSR 18V-55"},
           "image":{"@type":"ImageObject","url":"/img/drill.webp"},
           "offers":[{"@type":"Offer","price":""},{"@type":"Offer","price":349,"priceCurrency":"aud",
             "seller":{"@type":"Organization","name":"Total Tools"}}]}]}</script>"#;
    let f = from_html(html, "https://shop.example.com.au/p/123");
    assert_eq!(f.name, "Bosch 18V Cordless Drill Kit");
    assert_eq!(f.brand, "Bosch");
    assert_eq!(f.model, "GSR 18V-55");
    assert_eq!(f.category, "Tools");
    assert_eq!(f.price, Some(34_900));
    assert_eq!(f.currency, "AUD");
    assert_eq!(f.vendor, "Total Tools");
    assert_eq!(f.image_url, "https://shop.example.com.au/img/drill.webp");
    assert_eq!(f.months, None);
}

#[test]
fn warranty_promise_in_the_product_data() {
    let html = r#"<script type="application/ld+json">{"@type":"Product","name":"Dyson V15","brand":"Dyson",
        "offers":{"@type":"Offer","price":"1199","priceCurrency":"AUD",
        "warranty":{"@type":"WarrantyPromise","durationOfWarranty":{"@type":"QuantitativeValue","value":2,"unitCode":"ANN"}}}}</script>"#;
    let f = from_html(html, "https://www.dyson.com.au/v15");
    assert_eq!(f.months, Some(24));
    assert_eq!(f.kind, "Manufacturer");
    assert_eq!(f.category, "");
}

#[test]
fn open_graph_only_shops_like_shopify() {
    let html = r#"
        <meta property="og:site_name" content="Kettle &amp; Co">
        <meta property="og:title" content="Breville the Barista Express &ndash; Stainless">
        <meta property="product:price:amount" content="1,099.95">
        <meta property="product:price:currency" content="AUD">
        <meta property="og:image" content="//cdn.shopify.com/s/files/espresso.jpg">
        <meta name="product:brand" content="Breville">"#;
    let f = from_html(html, "https://kettleandco.com.au/products/barista-express");
    assert_eq!(f.name, "Breville the Barista Express – Stainless");
    assert_eq!(f.brand, "Breville");
    assert_eq!(f.price, Some(109_995));
    assert_eq!(f.currency, "AUD");
    assert_eq!(f.vendor, "Kettle & Co");
    assert_eq!(f.category, "Kitchen");
    assert_eq!(f.image_url, "https://cdn.shopify.com/s/files/espresso.jpg");
}

#[test]
fn microdata_pages() {
    let html = r#"
        <div itemscope itemtype="https://schema.org/Product">
          <h1 itemprop="name">Fisher &amp; Paykel 9kg Front Loader Washing Machine</h1>
          <span itemprop="brand">Fisher &amp; Paykel</span>
          <meta itemprop="mpn" content="WH9060J3">
          <span itemprop="price" content="1149.00">$1,149</span><meta itemprop="priceCurrency" content="AUD">
          <p>Warranty: 5 years parts and labour</p>
        </div>"#;
    let f = from_html(html, "https://www.thegoodguys.com.au/fp-wh9060j3");
    assert_eq!(f.name, "Fisher & Paykel 9kg Front Loader Washing Machine");
    assert_eq!(f.brand, "Fisher & Paykel");
    assert_eq!(f.model, "WH9060J3");
    assert_eq!(f.price, Some(114_900));
    assert_eq!(f.category, "Laundry");
    assert_eq!(f.vendor, "thegoodguys.com.au");
    assert_eq!(f.months, Some(60));
}

#[test]
fn a_page_with_nothing_but_a_title() {
    let f = from_html(
        "<html><head><title>Cordless Stick Vacuum - Big W</title></head><body>Hello</body></html>",
        "https://www.bigw.com.au/x",
    );
    assert_eq!(f.name, "Cordless Stick Vacuum");
    assert_eq!(f.vendor, "bigw.com.au");
    assert_eq!(f.price, None);
    assert!(f.brand.is_empty());
}

#[test]
fn an_empty_page_is_empty_and_broken_json_is_skipped() {
    assert!(from_html(
        "<html><body>Please enable JavaScript</body></html>",
        "https://example.com/"
    )
    .is_empty());
    let html = r#"<script type="application/ld+json">{"@type":"Product", oops</script>
        <script type="application/ld+json">{"@type":"Product","name":"Kettle","offers":{"price":"79"}}</script>"#;
    let f = from_html(html, "https://example.com/k");
    assert_eq!(f.name, "Kettle");
    assert_eq!(f.price, Some(7900));
}

#[test]
fn warranty_words() {
    let m = |s: &str| warranty_from_text(s).and_then(|x| x.0);
    assert_eq!(m("Comes with a 12 month warranty."), Some(12));
    assert_eq!(m("Two-year manufacturer's warranty"), Some(24));
    assert_eq!(m("Warranty: 3 years"), Some(36));
    assert_eq!(m("Warranty Period 5 Years"), Some(60));
    assert_eq!(
        warranty_from_text("Limited lifetime warranty").map(|x| x.1),
        Some(true)
    );
    assert!(warranty_from_text("Free delivery on orders over 100").is_none());
    assert_eq!(
        m("Buy a 3 year extended warranty. 1 year manufacturer warranty included."),
        Some(12)
    );
    assert_eq!(
        warranty_from_text("2 year limited warranty").map(|x| x.2),
        Some("Manufacturer".into())
    );
}

#[test]
fn spec_tables_like_the_good_guys_and_jb_hi_fi() {
    let html = r#"
        <title>Fisher &amp; Paykel 10kg Front Load Washer | The Good Guys</title>
        <table><tr><td>Model Number:</td><td>WH1060SG1</td></tr>
        <tr><td>Manufacturer&#8217;s Warranty:</td><td>2 Year</td></tr></table>"#;
    let f = from_html(
        html,
        "https://www.thegoodguys.com.au/fisher-and-paykel-10kg-front-load-washer-wh1060sg1",
    );
    assert_eq!(f.name, "Fisher & Paykel 10kg Front Load Washer");
    assert_eq!(f.model, "WH1060SG1");
    assert_eq!(f.months, Some(24));
    assert_eq!(f.kind, "Manufacturer");
    assert_eq!(
        model_from_text("Samsung S800D Soundbar MODEL: HW-S800D/XY SKU: 770800"),
        "HW-S800D/XY"
    );
    assert_eq!(model_from_text("Model: Classic"), "");
}

#[test]
fn prices() {
    let p = |s: &str| page_money(Some(&Value::String(s.into())));
    assert_eq!(p("$1,299.00"), Some(129_900));
    assert_eq!(p("1.299,00 €"), Some(129_900));
    assert_eq!(p("1299,50"), Some(129_950));
    assert_eq!(p("1,299"), Some(129_900));
    assert_eq!(page_money(Some(&serde_json::json!(49))), Some(4900));
    assert_eq!(p("Call for price"), None);
    assert_eq!(p(""), None);
}

#[test]
fn links_as_typed() {
    assert_eq!(
        clean_url("https://www.jbhifi.com.au/products/x").as_deref(),
        Some("https://www.jbhifi.com.au/products/x")
    );
    assert_eq!(
        clean_url("jbhifi.com.au/products/x").as_deref(),
        Some("https://jbhifi.com.au/products/x")
    );
    assert_eq!(
        clean_url("Look at this https://a.com/p.").as_deref(),
        Some("https://a.com/p")
    );
    assert_eq!(clean_url("washing machine"), None);
    assert_eq!(clean_url(""), None);
    assert_eq!(clean_url("file:///sdcard/Download/page.html"), None);
    assert_eq!(clean_url("content://com.android.providers/1"), None);
    assert_eq!(clean_url("javascript:alert(1)"), None);
    assert_eq!(clean_url("intent://x#Intent;end"), None);
    assert_eq!(
        clean_url("nas:8080/item").as_deref(),
        Some("https://nas:8080/item")
    );
    assert_eq!(host_of("https://nas:8080/item"), "nas");
    assert_eq!(host_of("https://user@Shop.Example./p"), "shop.example");
}

#[test]
fn shouted_brands_and_entities() {
    assert_eq!(brand_case("SAMSUNG"), "Samsung");
    assert_eq!(brand_case("FISHER & PAYKEL"), "Fisher & Paykel");
    assert_eq!(brand_case("LG"), "LG");
    assert_eq!(brand_case("JBL"), "JBL");
    assert_eq!(brand_case("iRobot"), "iRobot");
    assert_eq!(
        decode("Fisher &amp; Paykel &#8211; 9kg &rsquo;n&#x2019; more"),
        "Fisher & Paykel – 9kg ’n’ more"
    );
    assert_eq!(decode("AT&T &bogus;"), "AT&T &bogus;");
}

#[test]
fn a_category_page_is_not_a_product() {
    let f = from_html(
        "<title>Front Load Washing Machines | Buy a Quality Front Load Washer</title>",
        "https://www.thegoodguys.com.au/washing-machines",
    );
    assert!(!f.is_product);
    assert!(moved(
        &f,
        "https://www.thegoodguys.com.au/fp-gone-123",
        "https://www.thegoodguys.com.au/washing-machines"
    ));
    assert!(!moved(&f, "https://x.com/a/", "https://x.com/a"));
    assert!(
        from_html(
            r#"<script type="application/ld+json">{"@type":"Product","name":"X"}</script>"#,
            ""
        )
        .is_product
    );
    assert_eq!(Problem::Moved.words(), "That link took the app to a different page (the shop may not sell it any more), so nothing was filled in from it.");
    assert_eq!(Problem::from_status(403), Problem::Blocked);
    assert_eq!(
        Problem::from_status(404).words(),
        "The shop's site answered with an error (404)."
    );
}

/// A pretend network: shop.example is on the internet, nas.example and sneaky.example are at home.
struct FakeNet;
impl Net for FakeNet {
    fn is_local(&self, host: &str) -> bool {
        host == "localhost"
            || host.ends_with(".local")
            || host.parse::<IpAddr>().is_ok_and(|ip| self.is_local_ip(ip))
    }
    fn is_local_ip(&self, ip: IpAddr) -> bool {
        match ip {
            IpAddr::V4(v) => v.is_private() || v.is_loopback() || v.is_link_local(),
            IpAddr::V6(v) => v.is_loopback(),
        }
    }
    fn resolve(&self, host: &str) -> Option<Vec<IpAddr>> {
        let ip = |a, b, c, d| IpAddr::V4(Ipv4Addr::new(a, b, c, d));
        match host {
            "shop.example" | "cdn.example" => Some(vec![ip(203, 0, 113, 7)]),
            "nas.example" => Some(vec![ip(192, 168, 1, 10)]),
            "sneaky.example" => Some(vec![ip(203, 0, 113, 8), ip(10, 0, 0, 1)]),
            h => h.parse::<IpAddr>().ok().map(|a| vec![a]),
        }
    }
}

#[test]
fn internet_pages_go_over_https() {
    let n = FakeNet;
    assert_eq!(
        next_hop("http://shop.example/p", None, &n).as_deref(),
        Some("https://shop.example/p")
    );
    assert_eq!(
        next_hop("https://shop.example/p", None, &n).as_deref(),
        Some("https://shop.example/p")
    );
    assert_eq!(next_hop("ftp://shop.example/p", None, &n), None);
    assert_eq!(next_hop("file:///etc/hosts", None, &n), None);
}

#[test]
fn home_addresses_only_when_typed() {
    let n = FakeNet;
    assert_eq!(next_hop("http://192.168.1.10/admin", None, &n), None);
    assert_eq!(next_hop("http://127.0.0.1:8080/", None, &n), None);
    assert_eq!(next_hop("https://nas.example/x", None, &n), None);
    assert_eq!(next_hop("https://sneaky.example/x", None, &n), None);
    assert_eq!(
        next_hop("http://192.168.1.10/item", Some("192.168.1.10"), &n).as_deref(),
        Some("http://192.168.1.10/item")
    );
    assert_eq!(
        next_hop("http://192.168.1.11/item", Some("192.168.1.10"), &n),
        None
    );
    assert_eq!(
        next_hop("https://nas.example/item", Some("nas.example"), &n).as_deref(),
        Some("https://nas.example/item")
    );
    // typed, but the name has an address out on the internet as well: never plain http
    assert_eq!(
        next_hop("http://sneaky.example/item", Some("sneaky.example"), &n),
        None
    );
    assert!(!is_public("http://192.168.1.10/", &n));
    assert!(is_public("https://shop.example/", &n));
    assert!(!is_public("https://nowhere.example/", &n));
    assert_eq!(
        typed_local_host("http://192.168.1.10/x", &n).as_deref(),
        Some("192.168.1.10")
    );
    assert_eq!(typed_local_host("https://shop.example/x", &n), None);
}

#[test]
fn addresses_resolved_and_pictures_sniffed() {
    assert_eq!(
        resolve("https://shop.example.com.au/p/123", "/img/d.webp"),
        "https://shop.example.com.au/img/d.webp"
    );
    assert_eq!(
        resolve("https://shop.example.com.au/p/123", "d.webp"),
        "https://shop.example.com.au/p/d.webp"
    );
    assert_eq!(
        resolve("https://a.com/p", "//cdn.b.com/x.jpg"),
        "https://cdn.b.com/x.jpg"
    );
    assert_eq!(
        resolve("https://a.com:8443/p", "/x"),
        "https://a.com:8443/x"
    );
    assert_eq!(
        sniff_image(&[0xFF, 0xD8, 0xFF, 0xE0], ""),
        Some("image/jpeg")
    );
    assert_eq!(sniff_image(b"<svg></svg>", "image/svg+xml"), None);
    assert_eq!(sniff_image(b"<html>", "image/png"), None);
    assert_eq!(
        sniff_image(b"RIFF0000WEBPVP8 ", "application/octet-stream"),
        Some("image/webp")
    );
    assert_eq!(
        charset("text/html; charset=ISO-8859-1").as_deref(),
        Some("iso-8859-1")
    );
    assert_eq!(
        page_text(&[0x63, 0x61, 0x66, 0xE9], "text/html; charset=iso-8859-1"),
        "café"
    );
}

#[test]
fn filling_only_empty_boxes() {
    let c = Ctx::new(Date::new(2026, 12, 5).unwrap(), 0, 1);
    let mut x = Warranty::new("w", &c);
    x.name = "My TV".into();
    let f = from_html(
        r#"<script type="application/ld+json">{"@type":"Product","name":"Samsung TV","brand":"Samsung",
        "offers":{"price":"999","priceCurrency":"AUD"}}</script><p>2 year manufacturer's warranty</p>"#,
        "https://shop.example/tv",
    );
    let photo = crate::record::Attachment::new("p", "Samsung TV.jpg", PHOTO, "image/jpeg", 10);
    let r = fill_in(&x, &f, false, "https://shop.example/tv", Some(photo));
    assert_eq!(r.warranty.name, "My TV");
    assert_eq!(r.warranty.brand, "Samsung");
    assert_eq!(r.warranty.price, Some(99_900));
    assert_eq!((r.warranty.years, r.warranty.months), (2, 0));
    assert_eq!(r.warranty.cover, "p");
    assert_eq!(
        r.said,
        "Filled in the brand, category, shop, price, how long it's covered and picture. How long it's covered is what the shop's page says: check it against the box or the receipt."
    );
    let again = fill_in(&r.warranty, &f, true, "", None);
    assert_eq!(
        again.said,
        "Everything the page says is already filled in. Nothing was changed."
    );
    let none = fill_in(&Warranty::new("e", &c), &Found::default(), false, "", None);
    assert!(none
        .said
        .starts_with("That page doesn't describe its product"));
    assert_eq!(search_words(&x, "").as_deref(), Some("My TV"));
    assert_eq!(
        search_words(&Warranty::new("e", &c), "https://a.com/x"),
        None
    );
    assert_eq!(
        search_address("LG washer"),
        "https://duckduckgo.com/?q=LG%20washer"
    );
    assert_eq!(picture_name(&f, "image/png"), "Samsung TV.png");
}
