use camino::{Utf8Path, Utf8PathBuf};
use mkutils::Utils;
use std::borrow::Cow;

#[test]
fn join_path_to_various_dirpath_types() {
    let expected = Utf8PathBuf::from("/existing/dir/new-filename.file");

    let dirpath_str = "/existing/dir";
    assert_eq!("new-filename.file".join_path_to(dirpath_str), expected);

    let dirpath_string = String::from("/existing/dir");
    assert_eq!("new-filename.file".join_path_to(&dirpath_string), expected);
    assert_eq!("new-filename.file".join_path_to(dirpath_string), expected);

    let dirpath_utf8 = Utf8Path::new("/existing/dir");
    assert_eq!("new-filename.file".join_path_to(dirpath_utf8), expected);

    let dirpath_buf = Utf8PathBuf::from("/existing/dir");
    assert_eq!("new-filename.file".join_path_to(&dirpath_buf), expected);
    assert_eq!("new-filename.file".join_path_to(dirpath_buf), expected);

    let dirpath_cow: Cow<'_, Utf8Path> = Cow::Borrowed(Utf8Path::new("/existing/dir"));
    assert_eq!("new-filename.file".join_path_to(dirpath_cow), expected);
}

#[test]
fn join_path_to_various_component_types() {
    let dirpath = Utf8PathBuf::from("/existing/dir");
    let expected = Utf8PathBuf::from("/existing/dir/new-filename.file");

    let filename_string = String::from("new-filename.file");
    assert_eq!(filename_string.join_path_to(&dirpath), expected);

    let filename_utf8 = Utf8Path::new("new-filename.file");
    assert_eq!(filename_utf8.join_path_to(&dirpath), expected);

    let filename_buf = Utf8PathBuf::from("new-filename.file");
    assert_eq!(filename_buf.join_path_to(&dirpath), expected);
    assert_eq!(dirpath.join_path(&filename_buf), expected);
}
