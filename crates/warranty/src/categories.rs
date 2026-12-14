//! Plenty Warranty's 20 built-in categories, and which one a product belongs in from the shop's own words for it
//! (0.20.4's word lists, checked in its order: the more particular first, so a camping fridge is Outdoor and a car
//! seat is Baby and kids).

use std::sync::OnceLock;

use regex::Regex;

const WORDS: [(&str, &str); 19] = [
    ("Baby and kids", "baby|pram|stroller|car seat|cot|bassinet|nursery|breast pump|kids'?|toddler|toys?"),
    ("Gaming", "gaming|console|playstation|ps5|ps4|xbox|nintendo|steam deck|video games?"),
    ("Cameras", "cameras?|camera lens|lenses|mirrorless|dslr|gopro|action cam|drones?"),
    ("Phones and tablets", "phones?|smartphones?|mobiles?|iphone|ipad|tablets?|galaxy|pixel|smart ?watch(es)?|wearables?|apple watch"),
    ("Computers", "computers?|laptops?|notebooks?|macbook|desktops?|monitors?|printers?|keyboards?|mice|mouse|routers?|modems?|mesh wi-?fi|nas|hard drives?|ssd|networking|pc"),
    ("TV and audio", "tvs?|televisions?|soundbars?|speakers?|headphones?|earbuds|earphones|audio|home theatre|projectors?|amplifiers?|turntables?|hi-?fi|av receivers?"),
    ("Bathroom", "bathroom|shower|toothbrush(es)?|hair ?dryers?|hair straighteners?|shavers?|trimmers? for men|grooming"),
    ("Laundry", "washing machines?|washers?|dryers?|laundry|irons?|garment steamers?"),
    ("Outdoor", "camping|tents?|bbqs?|barbecues?|outdoor|portable fridges?|swags?|caravan|4wd|fishing|kayaks?"),
    ("Kitchen", "kitchen|fridges?|refrigerators?|freezers?|microwaves?|ovens?|dishwashers?|kettles?|toasters?|coffee|espresso|barista|blenders?|air fryers?|cooktops?|rangehoods?|food processors?|stand mixers?|mixers?|cookware|thermomix|slow cookers?|pressure cookers?"),
    ("Heating and cooling", "air ?con(ditioners?|ditioning)?|split system|heaters?|fans?|heat pumps?|dehumidifiers?|humidifiers?|air purifiers?|evaporative coolers?|heating|cooling"),
    ("Garden", "mowers?|lawn|garden|trimmers?|whipper snippers?|blowers?|hedge|chainsaws?|pressure washers?|pool|irrigation"),
    ("Tools", "drills?|saws?|power tools?|tools?|grinders?|impact drivers?|sanders?|multimeters?|welders?|compressors?|workshop"),
    ("Car", "cars?|automotive|dash ?cams?|vehicles?|tyres?|car audio|jump starters?"),
    ("Bedroom", "mattress(es)?|bed frames?|bedding|pillows?|electric blankets?|bedroom"),
    ("Furniture", "furniture|sofas?|couch(es)?|desks?|office chairs?|chairs?|tables?|wardrobes?|bookcases?|drawers"),
    ("Health", "health|blood pressure|thermometers?|massage|massagers?|bathroom scales?|hearing"),
    ("Sport", "fitness|treadmills?|exercise bikes?|bikes?|bicycles?|e-?bikes?|sports?|gym|rowing machines?|golf"),
    ("Living room", "vacuums?|robot vacuum|living room|lounge|lamps?|lighting"),
];

/// The 20 built-in categories, in 0.20.4's order (`wr_categories`), for the Category box's suggestions.
pub const BUILT_IN: [&str; 20] = [
    "Kitchen",
    "Laundry",
    "Living room",
    "Bedroom",
    "Bathroom",
    "Garage",
    "Garden",
    "Tools",
    "Computers",
    "Phones and tablets",
    "TV and audio",
    "Cameras",
    "Gaming",
    "Heating and cooling",
    "Car",
    "Baby and kids",
    "Outdoor",
    "Furniture",
    "Health",
    "Sport",
];

/// The kinds of warranty suggested (0.20.4's `wr_types`).
pub const KINDS: [&str; 6] = [
    "Manufacturer",
    "Extended",
    "Store",
    "Insurance",
    "Lifetime",
    "Repair",
];

fn compiled() -> &'static Vec<(&'static str, Regex)> {
    static C: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    C.get_or_init(|| {
        WORDS
            .iter()
            .filter_map(|(c, w)| {
                Regex::new(&format!("(?i)\\b({w})\\b"))
                    .ok()
                    .map(|r| (*c, r))
            })
            .collect()
    })
}

/// The first of `texts` (most trusted first: the shop's category, its breadcrumbs, then the name) that names one.
pub fn best(texts: &[String]) -> String {
    for t in texts {
        if let Some((c, _)) = compiled().iter().find(|(_, r)| r.is_match(t)) {
            return (*c).to_string();
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0.20.4's categories test, as vectors
    #[test]
    fn categories() {
        let one = |s: &str| best(&[s.to_string()]);
        assert_eq!(one("Westinghouse 60cm fan forced oven"), "Kitchen");
        assert_eq!(one("Dyson Supersonic hair dryer"), "Bathroom");
        assert_eq!(one("LG 8kg heat pump dryer"), "Laundry");
        assert_eq!(one("Britax car seat"), "Baby and kids");
        assert_eq!(one("Dometic portable fridge 40L"), "Outdoor");
        assert_eq!(
            one("Daikin 7.1kW split system air conditioner"),
            "Heating and cooling"
        );
        assert_eq!(one("Logitech G502 gaming mouse"), "Gaming");
        assert_eq!(one("Apple iPad Air 11-inch"), "Phones and tablets");
        assert_eq!(one("Gift card"), "");
        assert_eq!(
            best(&[
                "Computers > Monitors".into(),
                "Samsung Odyssey TV-like display".into()
            ]),
            "Computers"
        );
        assert_eq!(BUILT_IN.len(), 20);
    }
}
