#![cfg(all(feature = "serde", feature = "tui"))]

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use mkutils::{KeyBinding, KeyMap, Rgb, Utils};
use ratatui::style::Color;
use serde::Deserialize;
use std::io::Cursor;

#[derive(Deserialize)]
struct Config {
    color: Rgb,
    key_binding: KeyBinding<String>,
    key_map: KeyMap<String>,
}

fn assert_expected_config(config: &Config) {
    assert_eq!(Color::from(config.color), Color::Rgb(0xB7, 0xB9, 0xBC));

    assert_eq!(
        config.key_binding.keys,
        vec![KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)]
    );
    assert_eq!(config.key_binding.binding, "quit");

    let bindings = config.key_map.bindings();
    assert_eq!(bindings.len(), 2);
    assert_eq!(
        bindings[0].keys,
        vec![KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)]
    );
    assert_eq!(bindings[0].binding, "quit");
    assert_eq!(
        bindings[1].keys,
        vec![
            KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT),
        ]
    );
    assert_eq!(bindings[1].binding, "go");
}

#[test]
fn deserialize_from_owned_mkl_value() {
    let mkl_value = serde_mkl::mkl! {
        color: "#B7B9BC",
        key_binding: {
            keys: ["ctrl+q"],
            binding: "quit",
        },
        key_map: [
            {
                keys: ["ctrl+q"],
                binding: "quit",
            },
            {
                keys: ["g", "shift+enter"],
                binding: "go",
            },
        ],
    };

    let config: Config = mkl_value.into_value_from_mkl().unwrap();

    assert_expected_config(&config);
}

#[test]
fn deserialize_from_owned_json_value() {
    let json_value = serde_json::json!({
        "color": "#B7B9BC",
        "key_binding": {
            "keys": ["ctrl+q"],
            "binding": "quit",
        },
        "key_map": [
            {
                "keys": ["ctrl+q"],
                "binding": "quit",
            },
            {
                "keys": ["g", "shift+enter"],
                "binding": "go",
            },
        ],
    });

    let config: Config = json_value.into_value_from_json().unwrap();

    assert_expected_config(&config);
}

#[test]
fn deserialize_from_owned_yaml_value() {
    let yaml_str = r##"
color: "#B7B9BC"
key_binding:
  keys:
    - "ctrl+q"
  binding: quit
key_map:
  - keys:
      - "ctrl+q"
    binding: quit
  - keys:
      - "g"
      - "shift+enter"
    binding: go
"##;
    let yaml_value: serde_yaml_ng::Value = yaml_str.to_value_from_yaml_slice().unwrap();
    let config: Config = yaml_value.into_value_from_yaml().unwrap();

    assert_expected_config(&config);
}

#[test]
fn deserialize_from_borrowed_json_with_escapes() {
    let json_str = r#"{
        "color": "\u0023B7B9BC",
        "key_binding": {
            "keys": ["ctrl\u002bq"],
            "binding": "quit"
        },
        "key_map": [
            {
                "keys": ["\u0063trl+q"],
                "binding": "quit"
            },
            {
                "keys": ["\u0067", "shift\u002benter"],
                "binding": "go"
            }
        ]
    }"#;

    let config: Config = json_str.to_value_from_json_slice().unwrap();

    assert_expected_config(&config);
}

#[test]
fn deserialize_from_borrowed_mkl_with_escapes() {
    let mkl_str = r#"
color: "\u0023B7B9BC"
key_binding: {
    keys: ["ctrl\u002bq"],
    binding: "quit",
}
key_map: [
    {
        keys: ["\u0063trl+q"],
        binding: "quit",
    },
    {
        keys: ["\u0067", "shift\u002benter"],
        binding: "go",
    },
]
"#;

    let config: Config = mkl_str.to_value_from_mkl_slice().unwrap();

    assert_expected_config(&config);
}

#[test]
fn deserialize_from_readers() {
    let json_str = r##"{
        "color": "#B7B9BC",
        "key_binding": { "keys": ["ctrl+q"], "binding": "quit" },
        "key_map": [
            { "keys": ["ctrl+q"], "binding": "quit" },
            { "keys": ["g", "shift+enter"], "binding": "go" }
        ]
    }"##;

    let from_json_reader: Config = Cursor::new(json_str).to_value_from_json_reader().unwrap();

    assert_expected_config(&from_json_reader);

    let mkl_str = r##"
color: "#B7B9BC"
key_binding: { keys: ["ctrl+q"], binding: "quit" }
key_map: [
    { keys: ["ctrl+q"], binding: "quit" },
    { keys: ["g", "shift+enter"], binding: "go" },
]
"##;

    let from_mkl_reader: Config = Cursor::new(mkl_str).to_value_from_mkl_reader().unwrap();

    assert_expected_config(&from_mkl_reader);
}

#[test]
fn deserialize_invalid_inputs_return_errors() {
    let bad_rgb = serde_json::json!("not-a-color").into_value_from_json::<Rgb>();
    assert!(bad_rgb.is_err());

    let wrong_type_rgb = serde_json::json!(123).into_value_from_json::<Rgb>();
    assert!(wrong_type_rgb.is_err());

    let bad_key = serde_json::json!({
        "keys": ["ctrl+"],
        "binding": "quit",
    })
    .into_value_from_json::<KeyBinding<String>>();
    assert!(bad_key.is_err());

    let wrong_type_key = serde_json::json!({
        "keys": [42],
        "binding": "quit",
    })
    .into_value_from_json::<KeyBinding<String>>();
    assert!(wrong_type_key.is_err());
}
