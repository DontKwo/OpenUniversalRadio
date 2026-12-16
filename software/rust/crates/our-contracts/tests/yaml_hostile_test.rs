use our_contracts::{parse_yaml_to_json, to_yaml};
use our_testkit::XorShift64;
use serde_json::Value;

// Runs the parser on a small-stack thread so runaway recursion fails the test, not the process.
fn parse_on_small_stack(input: String) -> bool {
    std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(move || parse_yaml_to_json(&input).is_ok())
        .expect("spawn")
        .join()
        .is_ok()
}

#[test]
fn random_token_soup_never_panics() {
    let backslash = String::from_utf8(vec![0x5c]).expect("ascii");
    let tokens: Vec<String> = [
        "a", "key", ":", ": ", "-", "- ", " ", "  ", "\n", "\t", "#", "\"", "'", "[", "]", "{", "}", ",", "|", ">", "&", "*", "!", "%", "@",
        "1", "-1", "1e309", "0x10", "true", "null", "~", "n", "u0000", "é", "日本", "\u{feff}", "\r\n", "---", "...",
    ]
    .iter()
    .map(|t| t.to_string())
    .chain(std::iter::once(backslash))
    .collect();
    let mut rng = XorShift64::new(0xDEAD_BEEF_CAFE_F00D);
    for _ in 0..20_000 {
        let mut text = String::new();
        for _ in 0..rng.below(40) {
            text.push_str(&tokens[rng.below(tokens.len())]);
        }
        let _ = parse_yaml_to_json(&text);
    }
}

#[test]
fn deep_block_nesting_does_not_overflow_the_stack() {
    let mut text = String::new();
    for depth in 0..5_000 {
        text.push_str(&" ".repeat(depth * 2));
        text.push_str("k:\n");
    }
    assert!(parse_on_small_stack(text), "deep block nesting must return, not crash");
}

#[test]
fn deep_flow_nesting_does_not_overflow_the_stack() {
    let text = format!("k: {}{}", "[".repeat(50_000), "]".repeat(50_000));
    assert!(parse_on_small_stack(text), "deep flow nesting must return, not crash");
}

#[test]
fn very_long_scalar_and_many_keys_return() {
    let long_scalar = format!("k: \"{}\"", "x".repeat(2_000_000));
    assert!(parse_yaml_to_json(&long_scalar).is_ok());
    let mut many = String::new();
    for i in 0..50_000 {
        many.push_str(&format!("key_{i}: {i}\n"));
    }
    let parsed = parse_yaml_to_json(&many).expect("many keys parse");
    assert_eq!(parsed.as_object().map(|m| m.len()), Some(50_000));
}

#[test]
fn writer_output_parses_back_to_the_same_value() {
    let windows_path = ["C:", "Temp", "dk test ñ 日本"].join(&String::from_utf8(vec![0x5c]).expect("ascii"));
    let cases: Vec<Value> = vec![
        serde_json::json!({"name": "Rtl Sdr: V4", "min_hz": 500000.0, "can_tx": false, "tags": ["a b", "c#d", "é", ""]}),
        serde_json::json!({"s": "line \"quoted\" and 'single'", "n": -12.5, "z": null, "nested": {"list": [1, 2, {"k": "v"}]}}),
        serde_json::json!({"colon": "a: b", "dash": "- x", "hash": "# not a comment", "path": windows_path}),
    ];
    for case in cases {
        let text = to_yaml(&case).expect("serialize");
        let back = parse_yaml_to_json(&text).expect("parse back");
        assert_eq!(back, case, "round trip changed the value:\n{text}");
    }
}
