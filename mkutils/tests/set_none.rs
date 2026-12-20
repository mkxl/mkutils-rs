use mkutils::Utils;

#[test]
fn set_none_clears_some_and_keeps_none() {
    let mut value = Some(42);
    value.set_none();
    assert_eq!(value, None);

    let mut already_none: Option<String> = None;
    already_none.set_none();
    assert_eq!(already_none, None);
}
