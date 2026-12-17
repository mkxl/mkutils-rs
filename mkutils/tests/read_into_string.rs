use mkutils::Utils;
use std::io::Cursor;

#[test]
fn read_into_string_owned_and_mut_ref() {
    let owned = Cursor::new(b"hello world").read_into_string().unwrap();

    assert_eq!(owned, "hello world");

    let mut cursor = Cursor::new(b"from mut ref");
    let borrowed = (&mut cursor).read_into_string().unwrap();

    assert_eq!(borrowed, "from mut ref");
}

#[cfg(feature = "async")]
#[tokio::test]
async fn read_into_string_async_owned_and_mut_ref() {
    let owned = Cursor::new(b"hello async").read_into_string_async().await.unwrap();

    assert_eq!(owned, "hello async");

    let mut cursor = Cursor::new(b"from async mut ref");
    let borrowed = (&mut cursor).read_into_string_async().await.unwrap();

    assert_eq!(borrowed, "from async mut ref");
}
