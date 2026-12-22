use park_fit::game::Car;
use serde_json::Value;
use std::collections::HashSet;

fn catalogue() -> Vec<Value> {
    serde_json::from_str(include_str!("../data/cars/v0.2.json")).unwrap()
}

#[test]
fn ranked_dimensions_and_sources_are_mandatory() {
    let cars = catalogue();
    let mut ids = HashSet::new();
    let mut ranks = HashSet::new();
    for c in &cars {
        let string = |key: &str| c[key].as_str().filter(|s| !s.trim().is_empty()).unwrap();
        let number = |key: &str| c[key].as_u64().filter(|x| *x > 0).unwrap();
        assert!(ids.insert(string("id")));
        assert!(
            string("id")
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        );
        for field in ["brand", "name", "trim"] {
            string(field);
        }
        let market = string("market");
        assert!(matches!(market, "domestic" | "imported"));
        let mut sources = vec!["spec_url", "radius_url"];
        if let Some(special) = c.get("special") {
            assert_eq!(special, true);
            for key in ["rank", "count", "period", "sales_url"] {
                assert!(c.get(key).is_none());
            }
        } else {
            assert_eq!(string("period"), "2026-01/2026-11");
            assert!(number("rank") <= 10 && ranks.insert((market, number("rank"))));
            number("count");
            assert_ne!(string("spec_url"), string("sales_url"));
            sources.push("sales_url");
        }
        assert_eq!(
            number("length_mm"),
            number("wheelbase_mm") + number("front_mm") + number("rear_mm")
        );
        assert!(number("radius_mm") > number("wheelbase_mm"));
        number("width_mm");
        number("height_mm");
        for field in sources {
            let url = string(field);
            let (host, path) = url
                .strip_prefix(concat!("https", "://"))
                .unwrap()
                .split_once('/')
                .unwrap();
            assert!(host.contains('.') && !path.is_empty() && !url.contains(char::is_whitespace));
        }
    }
    for rank in 1..=10 {
        assert!(ranks.contains(&("imported", rank)));
        assert_eq!(ranks.contains(&("domestic", rank)), !matches!(rank, 2 | 8));
    }
}

#[test]
fn avante_n_is_extra_and_uses_hyundais_n_sedan_geometry() {
    let cars = catalogue();
    let n = cars.iter().find(|c| c["id"] == "avante-n").unwrap();
    assert_eq!(cars.len(), 19);
    assert_eq!(n["special"], true);
    assert_eq!(n["name"], "아반떼 N");
    assert_eq!(n["market"], "domestic");
    let hyundai = concat!("https", "://www.hyundai.com/");
    let spec = n["spec_url"]
        .as_str()
        .unwrap()
        .strip_prefix(hyundai)
        .unwrap();
    let turn = n["radius_url"]
        .as_str()
        .unwrap()
        .strip_prefix(hyundai)
        .unwrap();
    assert!(spec.contains("/avante_n-"));
    assert!(turn.contains("/i30-sedan-n/"));
    let n: Car = serde_json::from_value(n.clone()).unwrap();
    assert_eq!((n.length_mm, n.width_mm, n.height_mm), (4710, 1825, 1415));
    assert_eq!((n.front_mm, n.wheelbase_mm, n.rear_mm), (920, 2720, 1070));
    assert_eq!(n.radius_mm, 11700 / 2);
    assert_eq!(n.vehicle().radius, 5.85);
}

#[test]
fn ranked_and_special_fields_cannot_be_mixed() {
    let mut ranked = catalogue().remove(0);
    ranked["special"] = true.into();
    assert!(serde_json::from_value::<Car>(ranked.clone()).is_err());
    for key in ["rank", "count", "sales_url", "period"] {
        ranked.as_object_mut().unwrap().remove(key);
    }
    assert!(serde_json::from_value::<Car>(ranked.clone()).is_ok());
    ranked["special"] = false.into();
    assert!(serde_json::from_value::<Car>(ranked).is_err());
}
