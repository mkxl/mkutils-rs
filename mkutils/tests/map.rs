use std::collections::{BTreeMap, HashMap};

#[test]
fn builds_hash_map() {
    let map: HashMap<String, i64> = mkutils::map! {
        "foo" => 3,
        "bar" => 5_u8,
    };

    assert_eq!(map.get("foo"), Some(&3));
    assert_eq!(map.get("bar"), Some(&5));
}

#[test]
fn builds_btree_map() {
    let map: BTreeMap<String, String> = mkutils::map! {
        "foo" => "one",
        "bar" => "two",
    };

    assert_eq!(map.get("foo"), Some(&String::from("one")));
    assert_eq!(map.get("bar"), Some(&String::from("two")));
}

#[test]
fn accepts_trailing_comma() {
    let map: HashMap<String, String> = mkutils::map! {
        "foo" => "bar",
    };

    assert_eq!(map.get("foo"), Some(&String::from("bar")));
}

#[test]
fn accepts_path_keus() {
    let map: HashMap<Option<bool>, String> = mkutils::map! {
        Option::<bool>::None => "bar",
    };

    assert_eq!(map.get(&None), Some(&String::from("bar")));
}

#[test]
fn builds_with_explicit_target_type() {
    let map = mkutils::map! {
        type HashMap<String, i64>;
        "foo" => 3,
        "bar" => 5_u8,
    };

    assert_eq!(map.get("foo"), Some(&3));
    assert_eq!(map.get("bar"), Some(&5));
}

#[test]
fn builds_empty_with_explicit_target_type() {
    let map = mkutils::map! { type BTreeMap<String, i64>; };

    assert!(map.is_empty());
}

#[test]
fn accepts_call_and_block_keys_without_target_type() {
    fn key(value: u8) -> String {
        value.to_string()
    }

    let map: HashMap<String, i64> = mkutils::map! {
        key(1) => 10,
        {
            let mut suffix = String::from("tw");
            suffix.push('o');
            suffix
        } => 20,
    };

    assert_eq!(map.get("1"), Some(&10));
    assert_eq!(map.get("two"), Some(&20));
}
