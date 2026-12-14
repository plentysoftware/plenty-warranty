//! Find my product (handover §8.4): reads a shop's product page and picks out what it says about the product,
//! best first: schema.org Product in JSON-LD, then Open Graph and product meta tags, then microdata; the warranty
//! length from its words; a category from the shop's words. Pages are read with `scraper`.
//!
//! The safety rules are here too, as pure decisions: only https, except an address on the person's own network that
//! they typed themselves; a page, a redirect or a picture can never send the app into their network; every hop is
//! checked ([`next_hop`]). The fetching itself is Plenty Core's network piece, through the app logic.

use std::net::IpAddr;
use std::sync::OnceLock;

use regex::Regex;
use scraper::{ElementRef, Html, Node, Selector};
use serde_json::{Map, Value};

use crate::money;
use crate::record::Warranty;
use crate::say;
use crate::words::{fill, w};

/// The most a page may be.
pub const MAX_PAGE: u64 = 8 * 1024 * 1024;
/// The most its picture may be.
pub const MAX_IMAGE: u64 = 12 * 1024 * 1024;
/// A plain phone browser's User-Agent: some shops send nothing (or a "get our app" page) to anything else.
pub const USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Mobile Safari/537.36";
/// What the page is asked for as.
pub const ACCEPT_PAGE: &str = "text/html,application/xhtml+xml";
/// What the picture is asked for as.
pub const ACCEPT_IMAGE: &str = "image/*";
/// Redirects followed at most.
pub const MAX_HOPS: usize = 5;

/// What a product page says. Anything it doesn't say is empty.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Found {
    /// Name.
    pub name: String,
    /// Brand.
    pub brand: String,
    /// Model (mpn).
    pub model: String,
    /// One of the 20 built-in categories.
    pub category: String,
    /// Price in cents.
    pub price: Option<i64>,
    /// Currency code.
    pub currency: String,
    /// The shop.
    pub vendor: String,
    /// How long it's covered, in months.
    pub months: Option<i64>,
    /// Covered for life.
    pub lifetime: bool,
    /// Manufacturer, Extended, Store… when the page says.
    pub kind: String,
    /// The picture's address.
    pub image_url: String,
    /// The page's address.
    pub url: String,
    /// The page describes a product (product data, or a price), not just a page with a title.
    pub is_product: bool,
}

impl Found {
    /// Nothing useful in it.
    pub fn is_empty(&self) -> bool {
        self.name.is_empty()
            && self.brand.is_empty()
            && self.model.is_empty()
            && self.price.is_none()
    }
}

fn re(cell: &'static OnceLock<Option<Regex>>, pattern: &str) -> Option<&'static Regex> {
    cell.get_or_init(|| Regex::new(pattern).ok()).as_ref()
}

// ------------------------------------------------------------------------------------------------- addresses

/// A web address in parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url {
    /// "http" or "https" (lower case).
    pub scheme: String,
    /// The host, lower case, without brackets or a trailing dot.
    pub host: String,
    /// ":8080", or "".
    pub port: String,
    /// The path and query ("/p?x=1"), "" for none.
    pub rest: String,
}

/// An address read into its parts; `None` when it isn't `scheme://host…`.
pub fn parse(url: &str) -> Option<Url> {
    let (scheme, after) = url.split_once("://")?;
    if scheme.is_empty()
        || !scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    {
        return None;
    }
    let end = after.find(['/', '?', '#']).unwrap_or(after.len());
    let authority = after.get(..end)?;
    let rest = after.get(end..).unwrap_or("");
    let hostport = authority.rsplit('@').next().unwrap_or(authority);
    let (host, port) = if let Some(v6) = hostport.strip_prefix('[') {
        let (h, p) = v6.split_once(']')?;
        (h, p)
    } else {
        match hostport.rsplit_once(':') {
            Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) => (h, &hostport[h.len()..]),
            _ => (hostport, ""),
        }
    };
    let host = host.to_lowercase().trim_end_matches('.').to_string();
    if host.is_empty() {
        return None;
    }
    Some(Url {
        scheme: scheme.to_lowercase(),
        host,
        port: port.to_string(),
        rest: rest.to_string(),
    })
}

/// An address's host, or "".
pub fn host_of(url: &str) -> String {
    parse(url).map(|u| u.host).unwrap_or_default()
}

fn path_of(url: &str) -> String {
    match parse(url) {
        Some(u) => {
            let p = u.rest.split(['?', '#']).next().unwrap_or("");
            p.trim_end_matches('/').to_lowercase()
        }
        None => url.to_string(),
    }
}

/// The first web address in some text ("Look at this https://…").
pub fn find_url(text: &str) -> Option<String> {
    let start = text
        .find("https://")
        .into_iter()
        .chain(text.find("http://"))
        .min()?;
    let rest = text.get(start..)?;
    let end = rest
        .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\''))
        .unwrap_or(rest.len());
    let u = rest.get(..end)?.trim_end_matches(['.', ',', ')', ']']);
    Some(u.to_string())
}

/// An address as typed: "jbhifi.com.au/…" gets https:// in front. `None` when it isn't one, or it's any other kind
/// of address (file:, content:, javascript:…): only web pages are read.
pub fn clean_url(typed: &str) -> Option<String> {
    let t = typed.trim();
    if t.is_empty() {
        return None;
    }
    let url = if let Some(found) = find_url(t) {
        found
    } else {
        // another kind of address ("file:///…"); a port after a name ("nas:8080") is fine
        let scheme_end = t.find(':');
        if let Some(i) = scheme_end {
            let scheme = t.get(..i).unwrap_or("");
            let next = t.get(i + 1..).and_then(|s| s.chars().next());
            let is_scheme = scheme
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c));
            if is_scheme && !next.is_some_and(|c| c.is_ascii_digit()) {
                return None;
            }
        }
        if t.contains(' ') || (!t.contains('.') && !t.contains(':')) {
            return None;
        }
        format!("https://{t}")
    };
    (!host_of(&url).is_empty()).then_some(url)
}

/// What the safety rules need from the phone: whether a name or address is on the person's own network (Plenty
/// Core's `net::is_local` / `is_local_ip`), and a name's addresses.
pub trait Net {
    /// A host that is local by its look (an address at home, `localhost`, `nas.local`…).
    fn is_local(&self, host: &str) -> bool;
    /// An address at home (or this phone, multicast, unspecified).
    fn is_local_ip(&self, ip: IpAddr) -> bool;
    /// A name's addresses; `None` when it can't be looked up.
    fn resolve(&self, host: &str) -> Option<Vec<IpAddr>>;
}

/// Whether an address is out on the internet: not this phone, not the person's network, and every address the name
/// has is out there too.
pub fn is_public(url: &str, net: &dyn Net) -> bool {
    let host = host_of(url);
    if host.is_empty() || net.is_local(&host) {
        return false;
    }
    match net.resolve(&host) {
        Some(all) => !all.is_empty() && all.iter().all(|a| !net.is_local_ip(*a)),
        None => false,
    }
}

/// The host the person typed, when it's on their own network (so Find my product may read it).
pub fn typed_local_host(url: &str, net: &dyn Net) -> Option<String> {
    let h = host_of(url);
    (!h.is_empty() && !is_public(url, net)).then_some(h)
}

/// Where a fetch may go next. Out on the internet: always (plain http:// is made https://). This phone or the
/// person's network: only the very place they typed (`typed_local`), and then plain http only where every address
/// the name has is at home. Anything that isn't a web address: never.
pub fn next_hop(address: &str, typed_local: Option<&str>, net: &dyn Net) -> Option<String> {
    let lower = address.to_lowercase();
    if !lower.starts_with("https://") && !lower.starts_with("http://") {
        return None;
    }
    let host = host_of(address);
    if host.is_empty() {
        return None;
    }
    if is_public(address, net) {
        return Some(if lower.starts_with("http://") {
            format!("https://{}", address.get(7..).unwrap_or(""))
        } else {
            address.to_string()
        });
    }
    if typed_local != Some(host.as_str()) {
        return None;
    }
    let at_home = net.is_local(&host)
        || net
            .resolve(&host)
            .is_some_and(|all| !all.is_empty() && all.iter().all(|a| net.is_local_ip(*a)));
    at_home.then(|| address.to_string())
}

/// A relative address made whole against the page's.
pub fn resolve(base: &str, href: &str) -> String {
    let h = href.trim();
    if let Some(rest) = h.strip_prefix("//") {
        return format!("https://{rest}");
    }
    if parse(h).is_some() {
        return h.to_string();
    }
    let Some(b) = parse(base) else {
        return h.to_string();
    };
    let root = format!("{}://{}{}", b.scheme, host_with_brackets(&b.host), b.port);
    if h.starts_with('/') {
        return format!("{root}{h}");
    }
    let path = b.rest.split(['?', '#']).next().unwrap_or("");
    if h.starts_with('?') {
        return format!("{root}{path}{h}");
    }
    let dir = match path.rfind('/') {
        Some(i) => path.get(..=i).unwrap_or("/"),
        None => "/",
    };
    format!("{root}{dir}{h}")
}

fn host_with_brackets(h: &str) -> String {
    if h.contains(':') {
        format!("[{h}]")
    } else {
        h.to_string()
    }
}

/// A fetch's problem, said in today's words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// The shop keeps apps out (403, 429, 503).
    Blocked,
    /// Another error from the site.
    Answered(u16),
    /// No internet.
    Offline,
    /// Too slow.
    Slow,
    /// The page is too big.
    TooBig,
    /// Not a web page.
    NotWeb,
    /// Anything else.
    Failed,
    /// The picture is on the person's own network.
    LocalPicture,
    /// The link leads into the person's own network.
    LocalLink,
    /// A redirect to a different page.
    Moved,
}

impl Problem {
    /// The words.
    pub fn words(self) -> String {
        match self {
            Problem::Blocked => w("wr_find_blocked"),
            Problem::Answered(n) => fill("wr_find_answered", &[&n.to_string()]),
            Problem::Offline => w("wr_find_offline"),
            Problem::Slow => w("wr_find_slow"),
            Problem::TooBig => w("wr_find_too_big"),
            Problem::NotWeb => w("wr_find_not_web"),
            Problem::Failed => w("wr_find_failed"),
            Problem::LocalPicture => w("wr_find_local"),
            Problem::LocalLink => w("wr_find_local_page"),
            Problem::Moved => w("wr_find_moved"),
        }
    }

    /// From an HTTP status that isn't a success or a redirect.
    pub fn from_status(code: u16) -> Problem {
        match code {
            403 | 429 | 503 => Problem::Blocked,
            n => Problem::Answered(n),
        }
    }
}

/// The page's character set from its `Content-Type`, when it says one other than UTF-8 (the app decodes with it,
/// or as UTF-8).
pub fn charset(content_type: &str) -> Option<String> {
    let lower = content_type.to_lowercase();
    let i = lower.find("charset=")?;
    let v: String = lower
        .get(i + 8..)?
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    (!v.is_empty()).then_some(v)
}

/// The page as text: UTF-8, or Latin-1 / Windows-1252 when it says so.
pub fn page_text(bytes: &[u8], content_type: &str) -> String {
    match charset(content_type).as_deref() {
        Some("iso-8859-1" | "latin1" | "windows-1252") => {
            bytes.iter().map(|b| char::from(*b)).collect()
        }
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// After reading: the shop sent the app somewhere else (a product it no longer sells goes to its category page), so
/// that page's title isn't the product's name and nothing is filled in from it.
pub fn moved(found: &Found, asked: &str, landed: &str) -> bool {
    !found.is_product && path_of(landed) != path_of(asked)
}

/// What kind of picture the bytes are (only real images are kept; never SVG).
pub fn sniff_image(bytes: &[u8], content_type: &str) -> Option<&'static str> {
    let t = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let from_type = match t.as_str() {
        "image/jpeg" | "image/jpg" => Some("image/jpeg"),
        "image/png" => Some("image/png"),
        "image/webp" => Some("image/webp"),
        "image/gif" => Some("image/gif"),
        "image/svg+xml" => return None,
        _ => None,
    };
    let sniffed = if bytes.starts_with(&[0xFF, 0xD8]) && bytes.len() > 3 {
        Some("image/jpeg")
    } else if bytes.starts_with(&[0x89, b'P']) && bytes.len() > 8 {
        Some("image/png")
    } else if bytes.len() > 12
        && bytes.get(..4) == Some(b"RIFF")
        && bytes.get(8..12) == Some(b"WEBP")
    {
        Some("image/webp")
    } else if bytes.starts_with(b"GIF8") {
        Some("image/gif")
    } else {
        None
    };
    // the bytes decide: a page that says image/png but sends something else isn't kept
    sniffed.or(if t.starts_with("image/") && sniffed.is_none() {
        None
    } else {
        from_type
    })
}

/// The picture's file name: the product's name (60 at most) and the ending.
pub fn picture_name(found: &Found, mime: &str) -> String {
    let base = if found.name.is_empty() {
        "Product"
    } else {
        &found.name
    };
    let safe = crate::record::safe_name(&crate::json::take(base, 60));
    let safe = if safe.is_empty() {
        "Product".to_string()
    } else {
        safe
    };
    let ext = match mime {
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => "jpg",
    };
    format!("{safe}.{ext}")
}

// ------------------------------------------------------------------------------------------------- the page

/// HTML entities to letters (`&amp;` `&#39;` `&quot;` `&#x2013;`…), for words inside a page's JSON.
pub fn decode(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(rest.get(..i).unwrap_or(""));
        let after = rest.get(i + 1..).unwrap_or("");
        let end = after.find(';').filter(|e| *e > 0 && *e <= 10);
        let decoded = end.and_then(|e| {
            let name = after.get(..e)?;
            let c = if let Some(hex) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                u32::from_str_radix(hex, 16)
                    .ok()
                    .and_then(char::from_u32)
                    .map(String::from)
            } else if let Some(dec) = name.strip_prefix('#') {
                dec.parse::<u32>()
                    .ok()
                    .filter(|n| *n >= 1)
                    .and_then(char::from_u32)
                    .map(String::from)
            } else if name.chars().all(|c| c.is_ascii_alphabetic()) {
                entity(&name.to_lowercase()).map(String::from)
            } else {
                None
            };
            c.map(|c| (c, e))
        });
        match decoded {
            Some((c, e)) => {
                out.push_str(&c);
                rest = after.get(e + 1..).unwrap_or("");
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn entity(name: &str) -> Option<&'static str> {
    Some(match name {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => " ",
        "ndash" => "–",
        "mdash" => "—",
        "rsquo" => "’",
        "lsquo" => "‘",
        "rdquo" => "”",
        "ldquo" => "“",
        "reg" => "®",
        "trade" => "™",
        "copy" => "©",
        "hellip" => "…",
        "times" => "×",
        "deg" => "°",
        "eacute" => "é",
        _ => return None,
    })
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Words cleaned: entities decoded, tags out, spaces collapsed.
fn clean(s: &str) -> String {
    let d = decode(s);
    let mut out = String::new();
    let mut in_tag = false;
    for c in d.chars() {
        match c {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    collapse(&out)
}

fn is_type(o: &Map<String, Value>, types: &[&str]) -> bool {
    let names: Vec<String> = match o.get("@type") {
        Some(Value::Array(a)) => a.iter().map(crate::json::item_string).collect(),
        Some(v) => vec![crate::json::item_string(v)],
        None => return false,
    };
    names.iter().any(|n| {
        let n = n.rsplit('/').next().unwrap_or(n);
        let n = n.rsplit(':').next().unwrap_or(n);
        types.iter().any(|t| t.eq_ignore_ascii_case(n))
    })
}

fn collect<'a>(v: &'a Value, out: &mut Vec<&'a Map<String, Value>>, depth: usize) {
    if depth > 12 {
        return;
    }
    match v {
        Value::Array(a) => a.iter().for_each(|x| collect(x, out, depth + 1)),
        Value::Object(o) => {
            out.push(o);
            if let Some(g) = o.get("@graph").filter(|g| g.is_array()) {
                collect(g, out, depth + 1);
            }
            if let Some(x) = o.get("hasVariant") {
                collect(x, out, depth + 1);
            }
            if let Some(x) = o.get("mainEntity") {
                collect(x, out, depth + 1);
            }
            if is_type(o, &["ItemList"]) {
                if let Some(x) = o.get("itemListElement") {
                    collect(x, out, depth + 1);
                }
            }
        }
        _ => {}
    }
}

fn score(o: &Map<String, Value>) -> i64 {
    let n = [
        "name",
        "brand",
        "model",
        "mpn",
        "offers",
        "image",
        "sku",
        "description",
    ]
    .iter()
    .filter(|k| o.contains_key(**k))
    .count();
    i64::try_from(n).unwrap_or(0) - i64::from(is_type(o, &["ProductGroup"]))
}

/// A schema.org value in words: a string, a thing with a name, or the first of a list.
fn text(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Object(o)) => {
            let n = crate::json::opt_string(o, "name");
            if n.is_empty() {
                crate::json::opt_string(o, "@value")
            } else {
                n
            }
        }
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| text(Some(x)))
            .find(|s| !s.trim().is_empty())
            .unwrap_or_default(),
        Some(Value::Number(n)) => n.to_string(),
        Some(_) => String::new(),
    }
}

fn image_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Object(o)) => {
            let u = crate::json::opt_string(o, "url");
            if u.is_empty() {
                crate::json::opt_string(o, "contentUrl")
            } else {
                u
            }
        }
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| image_of(Some(x)))
            .find(|s| !s.trim().is_empty())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// A price as a page writes it: 1299, "1299.00", "$1,299.00", "1.299,00 €", "1,299" (thousands), "1299,50"
/// (decimal); in cents. `None` when there's no number.
pub fn page_money(v: Option<&Value>) -> Option<i64> {
    match v? {
        Value::Number(n) => money::from_f64(n.as_f64()?),
        Value::String(s) => {
            let s = s.trim();
            let start = s.find(|c: char| c.is_ascii_digit())?;
            let digits: String = s
                .get(start..)?
                .chars()
                .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',') || c.is_whitespace())
                .filter(|c| !c.is_whitespace())
                .collect();
            let n = if digits.contains(',') && digits.contains('.') {
                if digits.rfind(',') > digits.rfind('.') {
                    digits.replace('.', "").replace(',', ".")
                } else {
                    digits.replace(',', "")
                }
            } else if digits.contains(',') {
                let after = digits.rsplit(',').next().unwrap_or("");
                if (1..=2).contains(&after.len()) && after.chars().all(|c| c.is_ascii_digit()) {
                    digits.replace(',', ".")
                } else {
                    digits.replace(',', "")
                }
            } else {
                digits
            };
            let n = n.trim_end_matches('.');
            crate::json::java_double(n).and_then(money::from_f64)
        }
        _ => None,
    }
}

fn first_offer(p: &Map<String, Value>) -> Option<&Map<String, Value>> {
    fn pick(v: Option<&Value>) -> Option<&Map<String, Value>> {
        match v? {
            Value::Array(a) => a
                .iter()
                .filter_map(|x| pick(Some(x)))
                .find(|o| page_money(o.get("price")).is_some())
                .or_else(|| a.iter().find_map(|x| pick(Some(x)))),
            Value::Object(o) => {
                if is_type(o, &["AggregateOffer"])
                    && o.contains_key("offers")
                    && !o.contains_key("lowPrice")
                    && !o.contains_key("price")
                {
                    pick(o.get("offers"))
                } else {
                    Some(o)
                }
            }
            _ => None,
        }
    }
    pick(p.get("offers")).or_else(|| match p.get("hasVariant") {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(Value::as_object)
            .find_map(|v| pick(v.get("offers"))),
        _ => None,
    })
}

fn crumb_names(list: &Map<String, Value>) -> Vec<String> {
    match list.get("itemListElement") {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_object)
            .filter_map(|e| {
                let mut n = crate::json::opt_string(e, "name");
                if n.is_empty() {
                    n = e
                        .get("item")
                        .and_then(Value::as_object)
                        .map(|i| crate::json::opt_string(i, "name"))
                        .unwrap_or_default();
                }
                let c = clean(&n);
                (!c.is_empty()).then_some(c)
            })
            .collect(),
        _ => Vec::new(),
    }
}

const NUMBER_WORDS: [(&str, i64); 12] = [
    ("one", 1),
    ("two", 2),
    ("three", 3),
    ("four", 4),
    ("five", 5),
    ("six", 6),
    ("seven", 7),
    ("ten", 10),
    ("twelve", 12),
    ("eighteen", 18),
    ("twenty-four", 24),
    ("thirty-six", 36),
];

fn type_of(words: &str) -> &'static str {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    if words.contains("extended") {
        "Extended"
    } else if words.contains("store") {
        "Store"
    } else if re(&R, "manufacturer|maker|brand|limited|standard|parts")
        .is_some_and(|r| r.is_match(words))
    {
        "Manufacturer"
    } else {
        ""
    }
}

/// How long it's covered, from a page's words ("2 Year Manufacturer's Warranty", "Warranty: 12 months",
/// "lifetime warranty"): months, for life, and the kind. The maker's warranty wins over any other the page offers.
pub fn warranty_from_text(text: &str) -> Option<(Option<i64>, bool, String)> {
    static BEFORE: OnceLock<Option<Regex>> = OnceLock::new();
    static AFTER: OnceLock<Option<Regex>> = OnceLock::new();
    static LIFE: OnceLock<Option<Regex>> = OnceLock::new();
    let t = collapse(
        &text
            .to_lowercase()
            .replace('\u{a0}', " ")
            .replace(['’', '‘'], "'"),
    );
    let num = format!(
        "(\\d{{1,3}}|{})",
        NUMBER_WORDS
            .iter()
            .map(|(w, _)| *w)
            .collect::<Vec<_>>()
            .join("|")
    );
    let unit = "(years?|yrs?|months?|mths?)";
    let kinds = "((?:manufacturer'?s?|maker'?s?|limited|standard|full|parts (?:and|&) labou?r|brand|express|product|extended|store|in[- ]store)\\s+){0,3}";
    let before = re(
        &BEFORE,
        &format!("\\b{num}[\\s-]*{unit}'?\\s+{kinds}(?:warranty|guarantee)"),
    )?;
    let after = re(
        &AFTER,
        &format!("\\b(?:manufacturer'?s?\\s+)?warranty(?:\\s*(?:period|length|duration|\\(months\\)|\\(years\\)))?\\s*[:\\-–]?\\s*{num}[\\s-]*{unit}\\b"),
    )?;
    let months = |n: &str, u: &str| -> Option<i64> {
        let v = n
            .parse::<i64>()
            .ok()
            .or_else(|| NUMBER_WORDS.iter().find(|(w, _)| *w == n).map(|(_, v)| *v))?;
        let m = if u.starts_with('y') { v * 12 } else { v };
        (1..=1200).contains(&m).then_some(m)
    };
    struct Hit {
        months: i64,
        kind: &'static str,
        at: usize,
    }
    let mut hits = Vec::new();
    for r in [before, after] {
        for c in r.captures_iter(&t) {
            let (Some(all), Some(n), Some(u)) = (c.get(0), c.get(1), c.get(2)) else {
                continue;
            };
            if let Some(m) = months(n.as_str(), u.as_str()) {
                hits.push(Hit {
                    months: m,
                    kind: type_of(all.as_str()),
                    at: all.start(),
                });
            }
        }
    }
    let life = re(
        &LIFE,
        "\\b(?:limited )?lifetime (?:manufacturer'?s? )?(?:warranty|guarantee)",
    )
    .is_some_and(|r| r.is_match(&t));
    let maker = hits
        .iter()
        .filter(|h| h.kind == "Manufacturer")
        .min_by_key(|h| h.at);
    let plain: Vec<&Hit> = hits.iter().filter(|h| h.kind.is_empty()).collect();
    let best = maker.or_else(|| {
        // the length the page says most often (the earliest of those)
        let mut groups: Vec<(i64, Vec<&Hit>)> = Vec::new();
        for h in &plain {
            match groups.iter_mut().find(|(m, _)| *m == h.months) {
                Some((_, v)) => v.push(h),
                None => groups.push((h.months, vec![h])),
            }
        }
        groups
            .into_iter()
            .max_by_key(|(_, v)| {
                let n = i64::try_from(v.len()).unwrap_or(0);
                let first = v.iter().map(|h| h.at).min().unwrap_or(0);
                n * 1000 - i64::try_from(first / 1000).unwrap_or(0)
            })
            .and_then(|(_, v)| v.first().copied())
    });
    match best {
        None if life => Some((None, true, "Lifetime".into())),
        None => hits
            .iter()
            .min_by_key(|h| h.at)
            .map(|h| (Some(h.months), false, h.kind.to_string())),
        Some(b) => Some((
            Some(b.months),
            false,
            if b.kind.is_empty() {
                "Manufacturer"
            } else {
                b.kind
            }
            .to_string(),
        )),
    }
}

/// schema.org's WarrantyPromise (`{"durationOfWarranty": {"value": 2, "unitCode": "ANN"}}`).
fn warranty_from_schema(v: &Value) -> Option<(Option<i64>, bool, String)> {
    static Y: OnceLock<Option<Regex>> = OnceLock::new();
    static M: OnceLock<Option<Regex>> = OnceLock::new();
    static WK: OnceLock<Option<Regex>> = OnceLock::new();
    static D: OnceLock<Option<Regex>> = OnceLock::new();
    let o = match v {
        Value::Object(o) => o,
        Value::Array(a) => a.iter().find_map(Value::as_object)?,
        Value::String(s) => return warranty_from_text(s),
        _ => return None,
    };
    let d = o.get("durationOfWarranty");
    if let Some(Value::String(s)) = d {
        return warranty_from_text(s).or_else(|| warranty_from_text(&format!("{s} warranty")));
    }
    let Some(Value::Object(q)) = d else {
        let n = crate::json::opt_string(o, "name");
        return if n.trim().is_empty() {
            None
        } else {
            warranty_from_text(&n)
        };
    };
    let value = crate::json::opt_double(q, "value").filter(|v| *v > 0.0)?;
    let unit = format!(
        "{} {}",
        crate::json::opt_string(q, "unitCode"),
        crate::json::opt_string(q, "unitText")
    )
    .to_lowercase();
    let is = |cell: &'static OnceLock<Option<Regex>>, p: &str| {
        re(cell, p).is_some_and(|r| r.is_match(&unit))
    };
    let months = if is(&Y, "\\bann\\b|year|yr") {
        (value * 12.0) as i64
    } else if is(&M, "\\bmon\\b|month") {
        value as i64
    } else if is(&WK, "\\bwee\\b|week") {
        ((value / 4.345) as i64).max(1)
    } else if is(&D, "\\bday\\b|day") {
        ((value / 30.4) as i64).max(1)
    } else {
        (value * 12.0) as i64
    };
    let scope = text(o.get("warrantyScope")).to_lowercase();
    let kind = if scope.contains("extend") {
        "Extended"
    } else {
        "Manufacturer"
    };
    Some((Some(months.clamp(1, 1200)), false, kind.into()))
}

/// "MODEL: HW-S800D/XY", "Model Number: WH1160FG2", "Model no. ABC-123" in a page's words (a real model has a digit
/// and a letter).
pub fn model_from_text(text: &str) -> String {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    let Some(r) = re(
        &R,
        "(?i)\\bmodel(?:\\s+(?:number|no\\.?|#))?\\s*[:#]\\s*([A-Za-z0-9][A-Za-z0-9./_-]{2,30})",
    ) else {
        return String::new();
    };
    let Some(m) = r.captures(text).and_then(|c| c.get(1)) else {
        return String::new();
    };
    let v = m.as_str().trim_end_matches(['.', '-', '/']);
    if v.chars().any(|c| c.is_ascii_digit()) && v.chars().any(char::is_alphabetic) {
        v.to_string()
    } else {
        String::new()
    }
}

/// "SAMSUNG" as Samsung (shops often shout a brand), but LG, JBL and HP stay as they are.
pub fn brand_case(b: &str) -> String {
    let letters = b.chars().filter(|c| c.is_alphabetic()).count();
    if b.chars().count() > 4 && !b.chars().any(char::is_lowercase) && letters > 4 {
        b.to_lowercase()
            .split(' ')
            .map(|w| {
                let mut c = w.chars();
                match c.next() {
                    Some(f) => f.to_uppercase().chain(c).collect(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        b.to_string()
    }
}

fn strip_site(title: &str, site: &str) -> String {
    let mut t = title.to_string();
    for sep in [" | ", " - ", " – ", " — ", " :: "] {
        let parts: Vec<&str> = t.split(sep).collect();
        if parts.len() > 1 {
            let last = parts.last().map(|s| s.trim()).unwrap_or("");
            let drop = (!site.is_empty() && last.eq_ignore_ascii_case(site))
                || (last.chars().count() < 30
                    && (last.contains('.') || parts.len() > 2 || site.is_empty()));
            if drop {
                t = parts.get(..parts.len() - 1).unwrap_or(&[]).join(sep);
            }
        }
    }
    t.trim().to_string()
}

fn shop_host(url: &str) -> String {
    let h = host_of(url);
    let h = h.strip_prefix("www.").unwrap_or(&h);
    h.strip_prefix("m.").unwrap_or(h).to_string()
}

fn sel(s: &str) -> Option<Selector> {
    Selector::parse(s).ok()
}

fn own_text(e: ElementRef<'_>) -> String {
    for child in e.children() {
        match child.value() {
            Node::Text(t) => {
                let s = t.trim();
                if !s.is_empty() {
                    return crate::json::take(s, 300);
                }
            }
            Node::Element(_) => return String::new(),
            _ => {}
        }
    }
    String::new()
}

/// The page's words, without its scripts, styles and tags.
pub fn text_of(doc: &Html) -> String {
    let mut out = String::new();
    for node in doc.tree.nodes() {
        if let Node::Text(t) = node.value() {
            let hidden = node.ancestors().any(|a| {
                a.value().as_element().is_some_and(|e| {
                    matches!(e.name(), "script" | "style" | "noscript" | "svg" | "title")
                })
            });
            if !hidden {
                out.push(' ');
                out.push_str(t);
            }
        }
    }
    collapse(&out)
}

/// Everything a product page says about its product (works without the internet; the tests use it).
pub fn from_html(html: &str, page_url: &str) -> Found {
    let doc = Html::parse_document(html);
    let mut values: Vec<Value> = Vec::new();
    if let Some(s) = sel("script") {
        for e in doc.select(&s) {
            let t = e.value().attr("type").unwrap_or("").trim().to_lowercase();
            if t != "application/ld+json" {
                continue;
            }
            let raw: String = e.text().collect();
            let raw = raw.trim();
            let raw = raw.strip_prefix("<!--").unwrap_or(raw);
            let raw = raw.strip_suffix("-->").unwrap_or(raw).trim();
            if let Some(Ok(v)) = serde_json::Deserializer::from_str(raw)
                .into_iter::<Value>()
                .next()
            {
                values.push(v);
            }
        }
    }
    let mut objects = Vec::new();
    for v in &values {
        collect(v, &mut objects, 0);
    }
    let product = objects
        .iter()
        .copied()
        .filter(|o| {
            is_type(
                o,
                &[
                    "Product",
                    "ProductGroup",
                    "IndividualProduct",
                    "ProductModel",
                    "Vehicle",
                    "Car",
                ],
            )
        })
        .fold(None::<&Map<String, Value>>, |best, o| match best {
            Some(b) if score(b) >= score(o) => Some(b),
            _ => Some(o),
        });
    let crumbs: Vec<String> = objects
        .iter()
        .filter(|o| is_type(o, &["BreadcrumbList"]))
        .flat_map(|o| crumb_names(o))
        .collect();

    let mut meta: Vec<(String, String)> = Vec::new();
    if let Some(s) = sel("meta") {
        for e in doc.select(&s) {
            let v = e.value();
            let key = v
                .attr("property")
                .or_else(|| v.attr("name"))
                .or_else(|| v.attr("itemprop"));
            let (Some(key), Some(content)) = (key, v.attr("content")) else {
                continue;
            };
            let key = key.to_lowercase();
            if !meta.iter().any(|(k, _)| *k == key) {
                meta.push((key, content.to_string()));
            }
        }
    }
    let m = |keys: &[&str]| -> String {
        keys.iter()
            .find_map(|k| {
                meta.iter()
                    .find(|(x, v)| x == k && !v.trim().is_empty())
                    .map(|(_, v)| v.clone())
            })
            .unwrap_or_default()
    };
    let micro = |prop: &str| -> String {
        let Some(s) = sel("[itemprop]") else {
            return String::new();
        };
        for e in doc.select(&s) {
            if e.value()
                .attr("itemprop")
                .is_some_and(|p| p.trim().eq_ignore_ascii_case(prop))
            {
                if let Some(c) = e.value().attr("content") {
                    return c.to_string();
                }
                return own_text(e);
            }
        }
        String::new()
    };
    let title: String = sel("title")
        .and_then(|s| doc.select(&s).next().map(|e| e.text().collect()))
        .unwrap_or_default();
    let words = text_of(&doc);
    let offer = product.and_then(first_offer);
    let site = m(&["og:site_name", "application-name"]);

    let or = |a: String, b: &dyn Fn() -> String| if a.is_empty() { b() } else { a };
    let name = or(clean(&text(product.and_then(|p| p.get("name")))), &|| {
        or(
            strip_site(&clean(&m(&["og:title", "twitter:title"])), &site),
            &|| or(clean(&micro("name")), &|| strip_site(&clean(&title), &site)),
        )
    });
    let brand = brand_case(&or(
        clean(
            &product
                .map(|p| or(text(p.get("brand")), &|| text(p.get("manufacturer"))))
                .unwrap_or_default(),
        ),
        &|| {
            or(clean(&m(&["product:brand", "og:brand", "brand"])), &|| {
                clean(&micro("brand"))
            })
        },
    ));
    let model = or(
        clean(
            &product
                .map(|p| or(text(p.get("model")), &|| text(p.get("mpn"))))
                .unwrap_or_default(),
        ),
        &|| {
            or(
                clean(&m(&["product:mfr_part_no", "product:model"])),
                &|| {
                    or(clean(&or(micro("mpn"), &|| micro("model"))), &|| {
                        model_from_text(&words)
                    })
                },
            )
        },
    );
    let price = offer
        .and_then(|o| {
            page_money(o.get("price"))
                .or_else(|| page_money(o.get("lowPrice")))
                .or_else(|| {
                    o.get("priceSpecification")
                        .and_then(Value::as_object)
                        .and_then(|ps| page_money(ps.get("price")))
                })
        })
        .or_else(|| {
            page_money(Some(&Value::String(m(&[
                "product:price:amount",
                "og:price:amount",
                "product:sale_price:amount",
            ]))))
        })
        .or_else(|| page_money(Some(&Value::String(micro("price")))))
        .filter(|p| *p > 0);
    let currency = {
        let from_offer = offer
            .map(|o| {
                or(crate::json::opt_string(o, "priceCurrency"), &|| {
                    o.get("priceSpecification")
                        .and_then(Value::as_object)
                        .map(|ps| crate::json::opt_string(ps, "priceCurrency"))
                        .unwrap_or_default()
                })
            })
            .unwrap_or_default();
        let c = or(from_offer, &|| {
            or(m(&["product:price:currency", "og:price:currency"]), &|| {
                micro("priceCurrency")
            })
        });
        let c = c.trim().to_uppercase();
        if c.len() == 3 && c.chars().all(|x| x.is_ascii_uppercase()) {
            c
        } else {
            String::new()
        }
    };
    let seller = clean(&text(offer.and_then(|o| o.get("seller"))));
    let vendor = or(
        if seller.chars().count() <= 60 {
            seller
        } else {
            String::new()
        },
        &|| or(clean(&site), &|| shop_host(page_url)),
    );
    let promise = offer
        .and_then(|o| o.get("warranty"))
        .or_else(|| product.and_then(|p| p.get("warranty")))
        .and_then(warranty_from_schema);
    let cover = promise.or_else(|| warranty_from_text(&words));
    let mut texts: Vec<String> = Vec::new();
    if let Some(p) = product {
        texts.push(text(p.get("category")));
    }
    texts.push(crumbs.join(" "));
    texts.push(m(&["product:category"]));
    texts.push(name.clone());
    let category = crate::categories::best(
        &texts
            .into_iter()
            .filter(|t| !t.trim().is_empty())
            .collect::<Vec<_>>(),
    );
    let image = or(
        product
            .map(|p| image_of(p.get("image")))
            .unwrap_or_default(),
        &|| m(&["og:image:secure_url", "og:image", "twitter:image"]),
    );
    let (months, lifetime, kind) = cover.unwrap_or((None, false, String::new()));
    Found {
        name: crate::json::take(&name, 200),
        brand: crate::json::take(&brand, 80),
        model: crate::json::take(&model, 80),
        category,
        price,
        currency,
        vendor: crate::json::take(&vendor, 80),
        months,
        lifetime,
        kind,
        image_url: if image.is_empty() {
            String::new()
        } else {
            resolve(page_url, &decode(&image))
        },
        url: page_url.to_string(),
        is_product: product.is_some() || price.is_some(),
    }
}

/// What filling in did: the boxes filled (in words), and the line to show.
#[derive(Debug, Clone, PartialEq)]
pub struct Filled {
    /// The warranty with the empty boxes filled.
    pub warranty: Warranty,
    /// The line under Find my product.
    pub said: String,
    /// Whether the length chips should move (the length was filled).
    pub length_filled: bool,
}

/// Fills only empty boxes from what the page said, and says what it filled (0.20.4's words). `length_touched`: the
/// person already chose a length. `photo`: the picture's file, kept as a Photo and the warranty's picture.
pub fn fill_in(
    x: &Warranty,
    f: &Found,
    length_touched: bool,
    link: &str,
    photo: Option<crate::record::Attachment>,
) -> Filled {
    let mut x = x.clone();
    let mut filled: Vec<String> = Vec::new();
    let blank = |s: &str| s.trim().is_empty();
    if blank(&x.name) && !f.name.is_empty() {
        x.name = f.name.clone();
        filled.push(w("wr_find_w_name"));
    }
    if blank(&x.brand) && !f.brand.is_empty() {
        x.brand = f.brand.clone();
        filled.push(w("wr_find_w_brand"));
    }
    if blank(&x.model) && !f.model.is_empty() {
        x.model = f.model.clone();
        filled.push(w("wr_find_w_model"));
    }
    if blank(&x.category) && !f.category.is_empty() {
        x.category = f.category.clone();
        filled.push(w("wr_find_w_category"));
    }
    if blank(&x.vendor) && !f.vendor.is_empty() {
        x.vendor = f.vendor.clone();
        filled.push(w("wr_find_w_shop"));
    }
    if x.price.is_none() && f.price.is_some() {
        x.price = f.price;
        if !f.currency.is_empty() {
            x.currency = f.currency.clone();
        }
        filled.push(w("wr_find_w_price"));
    }
    let mut length_filled = false;
    if !length_touched && (f.lifetime || f.months.is_some()) {
        x.expires_on.clear();
        if f.lifetime {
            x.lifetime = true;
        } else if let Some(m) = f.months {
            x.lifetime = false;
            x.years = m / 12;
            x.months = m % 12;
            x.days = 0;
        }
        length_filled = true;
        filled.push(w("wr_find_length_word"));
    }
    if blank(&x.kind) && !f.kind.is_empty() {
        x.kind = f.kind.clone();
    }
    if !f.url.is_empty() && (x.url.is_empty() || x.url == link) {
        x.url = f.url.clone();
    }
    if let Some(p) = photo {
        if x.cover.is_empty() {
            x.cover = p.id.clone();
        }
        x.files.push(p);
        filled.push(w("wr_find_photo_word"));
    }
    let said = if filled.is_empty() && f.is_empty() {
        format!("{} {}", w("wr_find_none"), w("wr_find_link_kept"))
    } else if filled.is_empty() {
        w("wr_find_already")
    } else {
        let list = say::list(&filled.iter().map(|s| s.to_lowercase()).collect::<Vec<_>>());
        let follow = if f.months.is_some() || f.lifetime {
            w("wr_find_check_length")
        } else {
            w("wr_find_no_length")
        };
        format!("{} {follow}", fill("wr_find_filled", &[&list]))
    };
    Filled {
        warranty: x,
        said,
        length_filled,
    }
}

/// "No link? Search the web for it": what's searched for (brand, model and name, or what's typed in the link box
/// when it isn't a link); `None` when there's nothing ("Type its name first, then search").
pub fn search_words(x: &Warranty, typed: &str) -> Option<String> {
    let q = [x.brand.as_str(), x.model.as_str(), x.name.as_str()]
        .iter()
        .filter(|s| !s.trim().is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    let q = if q.is_empty() && clean_url(typed).is_none() {
        typed.trim().to_string()
    } else {
        q.trim().to_string()
    };
    (!q.is_empty()).then_some(q)
}

/// The browser's search address when the phone has no web search app (DuckDuckGo, as 0.20.4).
pub fn search_address(q: &str) -> String {
    let enc: String = q
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'-' | b'_' | b'.' | b'~' | b'!' | b'*' | b'\'' | b'(' | b')'
                )
            {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    format!("https://duckduckgo.com/?q={enc}")
}

#[cfg(test)]
mod tests;
