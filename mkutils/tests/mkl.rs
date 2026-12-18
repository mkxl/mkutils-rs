#![cfg(feature = "serde")]

use mkutils::Utils;
use serde::{Deserialize, Serialize};
use std::io::Cursor;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Sample {
    name: String,
    count: u32,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
struct BorrowedSample<'a> {
    name: &'a str,
}

#[test]
fn to_mkl_and_into_value_from_mkl() {
    let sample = Sample {
        name: "mkutils".to_owned(),
        count: 42,
    };

    let mkl_value = sample.to_mkl().unwrap();
    let round_tripped: Sample = mkl_value.into_value_from_mkl().unwrap();

    assert_eq!(round_tripped, sample);
}

#[test]
fn to_mkl_str_and_to_value_from_mkl_slice() {
    let sample = Sample {
        name: "mkutils".to_owned(),
        count: 42,
    };

    let mkl_str = sample.to_mkl_str().unwrap();
    let round_tripped: Sample = mkl_str.to_value_from_mkl_slice().unwrap();

    assert_eq!(round_tripped, sample);

    let borrowed: BorrowedSample<'_> = mkl_str.to_value_from_mkl_slice().unwrap();

    assert_eq!(borrowed, BorrowedSample { name: "mkutils" });
}

#[test]
fn to_mkl_bytes_and_to_value_from_mkl_slice() {
    let sample = Sample {
        name: "mkutils".to_owned(),
        count: 7,
    };

    let bytes = sample.to_mkl_bytes().unwrap();
    let round_tripped: Sample = bytes.to_value_from_mkl_slice().unwrap();

    assert_eq!(round_tripped, sample);
}

#[test]
fn to_mkl_object() {
    let value = 123_i64.to_mkl_object("answer");

    assert_eq!(value.to_mkl_str().unwrap(), "answer: 123\n");
}

#[test]
fn to_value_from_mkl_reader() {
    let sample = Sample {
        name: "reader".to_owned(),
        count: 9,
    };
    let bytes = sample.to_mkl_bytes().unwrap();
    let round_tripped: Sample = Cursor::new(bytes).to_value_from_mkl_reader().unwrap();

    assert_eq!(round_tripped, sample);
}

#[test]
fn write_as_mkl_to() {
    let sample = Sample {
        name: "writer".to_owned(),
        count: 11,
    };
    let mut buffer = Vec::new();

    sample.write_as_mkl_to(&mut buffer).unwrap();

    let round_tripped: Sample = buffer.to_value_from_mkl_slice().unwrap();

    assert_eq!(round_tripped, sample);
}
