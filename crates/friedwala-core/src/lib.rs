//! Pure-Rust menu + order estimator. Menu data is SAMPLE content until confirmed with the stall.

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub price_inr: u32,
    pub veg: bool,
}

pub const MENU: &[Item] = &[
    Item {
        id: 1,
        name: "Fried Chicken Bucket (6 pcs)",
        category: "Fried",
        price_inr: 399,
        veg: false,
    },
    Item {
        id: 2,
        name: "Crispy Chicken Strips",
        category: "Fried",
        price_inr: 179,
        veg: false,
    },
    Item {
        id: 3,
        name: "Chicken Popcorn",
        category: "Fried",
        price_inr: 149,
        veg: false,
    },
    Item {
        id: 4,
        name: "Crispy Veg Burger",
        category: "Burgers",
        price_inr: 99,
        veg: true,
    },
    Item {
        id: 5,
        name: "Zinger Chicken Burger",
        category: "Burgers",
        price_inr: 139,
        veg: false,
    },
    Item {
        id: 6,
        name: "Peri Peri Fries",
        category: "Sides",
        price_inr: 89,
        veg: true,
    },
    Item {
        id: 7,
        name: "Cheese Fingers",
        category: "Sides",
        price_inr: 119,
        veg: true,
    },
    Item {
        id: 8,
        name: "Cold Drink",
        category: "Drinks",
        price_inr: 40,
        veg: true,
    },
];

/// Items in a category; "All" (or empty) returns everything.
pub fn by_category(category: &str) -> Vec<&'static Item> {
    MENU.iter()
        .filter(|i| {
            category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || i.category.eq_ignore_ascii_case(category)
        })
        .collect()
}

/// Sum of item prices for a comma-separated id list ("1,1,4"). Unknown ids are ignored.
pub fn order_total(ids_csv: &str) -> u32 {
    ids_csv
        .split(',')
        .filter_map(|s| s.trim().parse::<u32>().ok())
        .filter_map(|id| MENU.iter().find(|i| i.id == id))
        .map(|i| i.price_inr)
        .sum()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Hand-rolled JSON (no dependencies) for a category.
pub fn menu_json(category: &str) -> String {
    let rows: Vec<String> = by_category(category)
        .iter()
        .map(|i| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"price\":{},\"veg\":{}}}",
                i.id,
                esc(i.name),
                esc(i.category),
                i.price_inr,
                i.veg
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

pub const NAME: &str = "Friedwala Durgapur (Ariyan Adda)";
pub const CATEGORY: &str = "Fast food restaurant";
pub const PHONE: &str = "093331 55333";
pub const WEBSITE: &str = "https://friedwala.com";
pub const HOURS: &str = "12 PM - 10 PM";
pub const PLUS_CODE: &str = "H89P+PM Durgapur, West Bengal";
pub const RATING: &str = "5.0";

pub const ADDRESS: &str =
    "Stall No.17, IQ City Residential Complex, Mohunbagan Ave, Durgapur, West Bengal 713206";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_menu() {
        assert_eq!(by_category("All").len(), MENU.len());
        assert_eq!(by_category("").len(), MENU.len());
    }
    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(by_category("sides").len(), 2);
        assert!(by_category("nope").is_empty());
    }
    #[test]
    fn total_sums_and_ignores_bad_ids() {
        assert_eq!(order_total("1,8,8"), 399 + 80);
        assert_eq!(order_total("99,x,,6"), 89);
        assert_eq!(order_total(""), 0);
    }
    #[test]
    fn ids_are_unique() {
        for i in MENU {
            assert_eq!(MENU.iter().filter(|j| j.id == i.id).count(), 1);
        }
    }
    #[test]
    fn json_shape() {
        let j = menu_json("Drinks");
        assert_eq!(j, "[{\"id\":8,\"name\":\"Cold Drink\",\"category\":\"Drinks\",\"price\":40,\"veg\":true}]");
        assert_eq!(menu_json("zzz"), "[]");
    }
    #[test]
    fn listing_details_from_maps() {
        assert_eq!(PHONE, "093331 55333");
        assert!(WEBSITE.ends_with("friedwala.com"));
        assert_eq!(CATEGORY, "Fast food restaurant");
        assert!(NAME.contains("Ariyan Adda"));
    }
    #[test]
    fn address_mentions_durgapur() {
        assert!(ADDRESS.contains("Durgapur") && ADDRESS.contains("713206"));
    }
}
