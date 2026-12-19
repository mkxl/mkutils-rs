use camino::Utf8PathBuf;
use mkutils::Utils;

#[test]
fn tmp_dirpath_matches_std_env_temp_dir() {
    let tmp_dirpath = Utf8PathBuf::tmp_dirpath().unwrap();
    let expected = Utf8PathBuf::try_from(std::env::temp_dir()).unwrap();

    assert_eq!(tmp_dirpath, expected);
    assert_eq!(
        "new-filename.file".join_path_to(&tmp_dirpath),
        expected.join("new-filename.file")
    );
}
