#![cfg(feature = "serde")]

use mkutils::Utils;
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Sample {
    name: String,
    count: u32,
}

#[test]
fn to_yaml_and_into_value_from_yaml() {
    let sample = Sample {
        name: "mkutils".to_owned(),
        count: 42,
    };

    let yaml_value = sample.to_yaml().unwrap();
    let round_tripped: Sample = yaml_value.into_value_from_yaml().unwrap();

    assert_eq!(round_tripped, sample);
}
