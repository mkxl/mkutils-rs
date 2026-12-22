#[test]
fn single_argument_needs_no_ordering() {
    struct Unordered;

    let _: Unordered = mkutils::min!(Unordered,);
    let _: Unordered = mkutils::max!(Unordered);
}

#[test]
fn compares_each_argument_once_in_order() {
    let mut values = [3, 1, 4, 2].into_iter();
    let mut next = |expected| {
        let value = values.next().unwrap();
        assert_eq!(value, expected);
        value
    };
    assert_eq!(mkutils::min!(next(3), next(1), next(4), next(2),), 1);
    assert_eq!(values.next(), None);

    assert_eq!(mkutils::max!(3, 1, 4, 2), 4);
}
