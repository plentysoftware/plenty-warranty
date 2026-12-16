#!/usr/bin/env bash
# Test data for the Screens check (plenty-apps' tools/screens.py runs this after first open, each pass, with adb on hand
# and PLENTY_PKG set). It puts sample warranties on the test phone (ending soon, covered, ended, one with an open
# claim), so the lists, the detail screens and Edit are drawn with something in them. Then it goes through Add a
# warranty and Find my product itself (screens.py doesn't open the + button's screens): pictures and what's in each box
# go to out/shots, beside screens.py's own.
set -u
pkg="${PLENTY_PKG:?}"
here="$(cd "$(dirname "$0")" && pwd)"
adb shell am force-stop "$pkg"
# the Rust app (0.21.0) takes 0.20.4's warranties.json over once, into its own store (files/warranty): that store is
# set aside, so the next start takes these warranties over, as an update from 0.20.4 does
adb shell "run-as $pkg rm -rf files/warranty"
python3 - "$pkg" > /tmp/warranty-seed.json <<'EOF'
import datetime, json, sys, time, uuid
t = datetime.date.today()
def ago(days): return (t - datetime.timedelta(days=days)).isoformat()
now = int(time.time() * 1000)
def w(name, brand, model, cat, vendor, bought, years=0, months=0, price=None, **kw):
    d = dict(id=uuid.uuid4().hex, name=name, brand=brand, model=model, category=cat, vendor=vendor, purchaseDate=bought,
             years=years, months=months, days=0, currency="AUD", type="Manufacturer", share="private", created=now, updated=now)
    if price is not None: d["price"] = price
    d.update(kw)
    return d
print(json.dumps([
    w("Washing machine", "Fisher & Paykel", "WH1060SG1", "Laundry", "The Good Guys", ago(350), years=1, price=1149.0,
      serials=["FP123456789"], tags=["laundry"], notes="Delivered and installed.", url="https://www.thegoodguys.com.au/"),
    w("65\" TV", "Samsung", "QA65Q80DAWXXY", "TV and audio", "JB Hi-Fi", ago(60), years=2, price=2495.0),
    w("Cordless drill kit", "Ryobi", "R18DDBL-220S", "Tools", "Bunnings", ago(900), years=1, price=199.0,
      claims=[dict(id=uuid.uuid4().hex, date=ago(20), status="In Progress", number="RY-55821", description="Chuck slips under load.",
                   resolution="", resolvedDate="", files=[], updated=now)]),
    w("Kettle", "Breville", "BKE830", "Kitchen", "Kmart", ago(30), lifetime=False, years=1, months=0, price=79.0),
    w("Mattress", "Koala", "", "Bedroom", "Koala", ago(400), years=10, price=1290.0),
]))
EOF
# through /data/local/tmp (adb exec-in doesn't run a quoted shell line, so nothing was written before)
adb push /tmp/warranty-seed.json /data/local/tmp/warranty-seed.json >/dev/null
adb shell chmod 644 /data/local/tmp/warranty-seed.json
adb shell "run-as $pkg sh -c 'mkdir -p files && cp /data/local/tmp/warranty-seed.json files/warranties.json'"
adb shell rm -f /data/local/tmp/warranty-seed.json
n=$(adb shell "run-as $pkg cat files/warranties.json" | grep -o '"brand"' | wc -l)
echo "sample warranties: $n"
[ "$n" -ge 5 ] || { echo "the sample warranties weren't written"; exit 1; }

# ---- Add a warranty and Find my product, from the + button and from a link shared by the browser
python3 - "$pkg" <<'EOF'
import os, re, subprocess, sys, time, xml.etree.ElementTree as ET
pkg = sys.argv[1]
out = os.path.join("out", "shots")
os.makedirs(out, exist_ok=True)
stamp = str(int(time.time()))[-5:]
n = [0]
def adb(*a, timeout=60): return subprocess.run(["adb", *a], capture_output=True, text=True, timeout=timeout).stdout
def dump():
    adb("shell", "uiautomator", "dump", "/sdcard/ui.xml")
    x = adb("shell", "cat", "/sdcard/ui.xml")
    try: return ET.fromstring(x[x.index("<?xml"):] if "<?xml" in x else x)
    except Exception: return None
def shot(name):
    n[0] += 1
    base = os.path.join(out, f"9{stamp}-{n[0]:02d}-{name}")
    with open(base + ".png", "wb") as f:
        f.write(subprocess.run(["adb", "exec-out", "screencap", "-p"], capture_output=True, timeout=60).stdout)
    # what each box says, so the result can be read as words
    root = dump()
    if root is not None:
        lines = []
        for e in root.iter("node"):
            t, d, c = e.get("text") or "", e.get("content-desc") or "", e.get("class") or ""
            if t or (d and "EditText" in c):
                lines.append(f"{c.split('.')[-1]}: {t or d}")
        open(base + ".txt", "w").write("\n".join(lines))
def find(text):
    root = dump()
    if root is None: return None
    for e in root.iter("node"):
        if (e.get("content-desc") or "") == text or (e.get("text") or "") == text:
            b = re.findall(r"\d+", e.get("bounds") or "")
            if len(b) == 4: return ((int(b[0]) + int(b[2])) // 2, (int(b[1]) + int(b[3])) // 2)
    return None
def tap(text):
    p = find(text)
    if p: adb("shell", "input", "tap", str(p[0]), str(p[1])); time.sleep(1.5)
    return p is not None
def scroll():
    adb("shell", "input", "swipe", "540", "1900", "540", "700", "400"); time.sleep(1)
def start():
    adb("shell", "am", "force-stop", pkg)
    adb("shell", "monkey", "-p", pkg, "-c", "android.intent.category.LAUNCHER", "1"); time.sleep(4)

# 1. the + button on Warranties: a new warranty, Find my product open
start()
if tap("Add a warranty"):
    shot("add-warranty-top")
    for i in range(4):
        scroll(); shot(f"add-warranty-scroll-{i + 1}")
    adb("shell", "input", "keyevent", "4"); time.sleep(1)
    # Fill in with nothing typed: says what to do
    start(); tap("Add a warranty"); tap("Fill in"); shot("add-fill-in-empty")
start()
# 2. links shared from the browser, the way Chrome shares a page (real shops' pages: on the normal phone only)
links = [] if os.environ.get("PLENTY_SCREEN_VARIANT", "normal") != "normal" else [
    ("jbhifi", "https://www.jbhifi.com.au/products/samsung-s800d-s-series-ultra-slim-soundbar-black-2024"),
    ("goodguys", "https://www.thegoodguys.com.au/fisher-and-paykel-10kg-front-load-washer-wh1060p4"),
    # a product the shop no longer sells: it goes to the category page, so nothing should be filled in
    ("goodguys-gone", "https://www.thegoodguys.com.au/fisher-and-paykel-10kg-front-load-washer-wh1060sg1"),
    ("bunnings", "https://www.bunnings.com.au/ryobi-18v-one-hp-brushless-compact-drill-driver-2ah-kit_p1181046"),
]
for name, url in links:
    adb("shell", "am", "force-stop", pkg)
    # one string for adb shell (it joins its words with spaces, so the text is quoted for the phone's shell)
    said = adb("shell", f"am start -a android.intent.action.SEND -t text/plain --es android.intent.extra.TEXT 'Look at this {url}' -n {pkg}/org.plentysoftware.warranty.MainActivity")
    open(os.path.join(out, f"9{stamp}-shared-{name}-am.txt"), "w").write(said)
    time.sleep(25)
    shot(f"shared-{name}-top")
    scroll(); shot(f"shared-{name}-2")
    scroll(); shot(f"shared-{name}-3")
adb("shell", "am", "force-stop", pkg)
EOF
echo "add a warranty walkthrough: done"
