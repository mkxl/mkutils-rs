use mkutils::Utils;
use std::rc::Rc;

#[test]
fn update_only_replaces_unequal_values() {
    let original = Rc::new(1);
    let mut value = Rc::clone(&original);
    assert!(!value.update(Rc::new(1)));
    assert!(Rc::ptr_eq(&value, &original));

    let replacement = Rc::new(2);
    assert!(value.update(Rc::clone(&replacement)));
    assert!(Rc::ptr_eq(&value, &replacement));
}
