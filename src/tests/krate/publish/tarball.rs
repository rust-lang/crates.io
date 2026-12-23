use crate::builders::PublishBuilder;
use crate::util::{RequestHelper, TestApp};
use axum::body::Body;
use bytes::{BufMut, Bytes, BytesMut};
use claims::assert_ok;
use crates_io_tarball::TarballBuilder;
use futures_util::stream;
use googletest::prelude::*;
use http::Method;
use insta::assert_snapshot;

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_wrong_files() {
    let (app, _, user) = TestApp::full().with_user().await;

    let builder = PublishBuilder::new("foo", "1.0.0")
        .add_file("foo-1.0.0/a", "")
        .add_file("bar-1.0.0/a", "");

    let response = user.publish_crate(builder).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"invalid path found: bar-1.0.0/a"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_duplicate_files() {
    let (app, _, user) = TestApp::full().with_user().await;

    let builder = PublishBuilder::new("foo", "1.0.0")
        .add_file("foo-1.0.0/src/lib.rs", "")
        .add_file("foo-1.0.0/src/lib.rs", "");

    let response = user.publish_crate(builder).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"duplicate path found: foo-1.0.0/src/lib.rs"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_file_directory_conflict() {
    let (app, _, user) = TestApp::full().with_user().await;

    let builder = PublishBuilder::new("foo", "1.0.0")
        .add_file("foo-1.0.0/src/lib.rs", "")
        .add_file("foo-1.0.0/src/lib.rs/bar", "");

    let response = user.publish_crate(builder).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"path is used as both file and directory: foo-1.0.0/src/lib.rs"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_unsupported_path_character() {
    let (app, _, user) = TestApp::full().with_user().await;

    let builder = PublishBuilder::new("foo", "1.0.0").add_file("foo-1.0.0/src/a:b.rs", "");

    let response = user.publish_crate(builder).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"path contains unsupported character ':': \"foo-1.0.0/src/a:b.rs\""}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_trailing_dot_in_path() {
    let (app, _, user) = TestApp::full().with_user().await;

    let builder = PublishBuilder::new("foo", "1.0.0").add_file("foo-1.0.0/src/lib.rs.", "");

    let response = user.publish_crate(builder).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"path component ends with a dot or space: \"foo-1.0.0/src/lib.rs.\""}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn tarball_entry_limit_applies_to_new_versions() {
    let (_app, _, _, token) = TestApp::full()
        .with_config(|config| config.publish_limits.tarball_entries = 2)
        .with_token()
        .await;

    let version = PublishBuilder::new("foo", "1.0.0").add_file("foo-1.0.0/src/lib.rs", "");
    let response = token.publish_crate(version).await;
    assert_snapshot!(response.status(), @"200 OK");

    let version = PublishBuilder::new("foo", "1.1.0")
        .add_file("foo-1.1.0/src/lib.rs", "")
        .add_file("foo-1.1.0/README.md", "");

    let response = token.publish_crate(version).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball contains more than 2 entries"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn tarball_metadata_file_size_limit() {
    let (_app, _, _, token) = TestApp::full()
        .with_config(|config| config.publish_limits.metadata_file_size = 256)
        .with_token()
        .await;

    let vcs_info = format!(r#"{{"path_in_vcs": "{}"}}"#, "a".repeat(300));
    let version =
        PublishBuilder::new("foo", "1.0.0").add_file("foo-1.0.0/.cargo_vcs_info.json", vcs_info);

    let response = token.publish_crate(version).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"metadata file `foo-1.0.0/.cargo_vcs_info.json` exceeds the maximum size of 256 bytes"}]}"#);

    let version = PublishBuilder::new("foo", "1.0.0").description(&"a".repeat(300));

    let response = token.publish_crate(version).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"metadata file `foo-1.0.0/Cargo.toml` exceeds the maximum size of 256 bytes"}]}"#);

    // Other files are only subject to the overall unpack size limit.
    let version =
        PublishBuilder::new("foo", "1.0.0").add_file("foo-1.0.0/README.md", "a".repeat(300));

    let response = token.publish_crate(version).await;
    assert_snapshot!(response.status(), @"200 OK");
}

async fn publish_tarball_with_entry(entry_type: tar::EntryType) -> String {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let tarball = {
        let mut builder = TarballBuilder::new();

        let mut header = tar::Header::new_gnu();
        assert_ok!(header.set_path("foo-1.1.0/bar"));
        header.set_size(0);
        header.set_entry_type(entry_type);
        if entry_type.is_hard_link() || entry_type.is_symlink() {
            assert_ok!(header.set_link_name("foo-1.1.0/another"));
        }
        if entry_type.is_gnu_sparse() {
            header.as_gnu_mut().unwrap().set_real_size(0);
        }
        header.set_cksum();
        assert_ok!(builder.as_mut().append(&header, &[][..]));

        builder.build()
    };

    let (json, _tarball) = PublishBuilder::new("foo", "1.1.0").build();
    let body = PublishBuilder::create_publish_body(&json, &tarball);

    let response = token.publish_crate(body).await;
    insta::allow_duplicates! {
        assert_snapshot!(response.status(), @"400 Bad Request");
    }
    assert_that!(app.stored_files().await, is_empty());

    response.text()
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_hard_link() {
    let response = publish_tarball_with_entry(tar::EntryType::hard_link()).await;
    assert_snapshot!(response, @r#"{"errors":[{"detail":"unexpected tar entry type Link found: foo-1.1.0/bar"}]}"#);
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_non_utf8_path() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let (app, _, _, token) = TestApp::full().with_token().await;

    let tarball = {
        let mut builder = TarballBuilder::new();

        let mut header = tar::Header::new_gnu();
        assert_ok!(header.set_path(OsStr::from_bytes(b"foo-1.1.0/\xff")));
        header.set_size(0);
        header.set_cksum();
        assert_ok!(builder.as_mut().append(&header, &[][..]));

        builder.build()
    };

    let (json, _tarball) = PublishBuilder::new("foo", "1.1.0").build();
    let body = PublishBuilder::create_publish_body(&json, &tarball);

    let response = token.publish_crate(body).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball is invalid: at byte 0: path is not valid UTF-8"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_mixed_header_formats() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let tarball = TarballBuilder::new()
        .add_file_with_header(tar::Header::new_ustar(), "foo-1.1.0/a", b"")
        .add_file("foo-1.1.0/b", b"")
        .build();

    let (json, _tarball) = PublishBuilder::new("foo", "1.1.0").build();
    let body = PublishBuilder::create_publish_body(&json, &tarball);

    let response = token.publish_crate(body).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball is invalid: at byte 512: archive format changed from Pax to Gnu"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_base256_ustar_uid() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let mut header = tar::Header::new_ustar();
    header.set_uid(0x4080_2a6e);
    let tarball = TarballBuilder::new()
        .add_file_with_header(header, "foo-1.1.0/a", b"")
        .build();

    let (json, _tarball) = PublishBuilder::new("foo", "1.1.0").build();
    let body = PublishBuilder::create_publish_body(&json, &tarball);

    let response = token.publish_crate(body).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball is invalid: at byte 0: invalid tar uid field: found [128, 0, 0, 0, 64, 128, 42, 110]"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_pax_vendor_extension() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let tarball = TarballBuilder::ustar()
        .add_pax_extensions([("LIBARCHIVE.xattr.com.apple.provenance", b"value".as_slice())])
        .add_file("foo-1.1.0/a", b"")
        .build();

    let (json, _tarball) = PublishBuilder::new("foo", "1.1.0").build();
    let body = PublishBuilder::create_publish_body(&json, &tarball);

    let response = token.publish_crate(body).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball is invalid: at byte 0: decode policy rejected input: pax vendor extension LIBARCHIVE.xattr.com.apple.provenance is not allowed"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_repeated_pax_path() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let tarball = TarballBuilder::ustar()
        .add_pax_extensions([
            ("path", "foo-1.1.0/build.rs".as_bytes()),
            ("path", "foo-1.1.0/a".as_bytes()),
        ])
        .add_file("foo-1.1.0/a", b"")
        .build();

    let (json, _tarball) = PublishBuilder::new("foo", "1.1.0").build();
    let body = PublishBuilder::create_publish_body(&json, &tarball);

    let response = token.publish_crate(body).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball is invalid: at byte 0: decode policy rejected input: pax extended header contains duplicate record path"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_trailing_data() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let mut tarball = TarballBuilder::new().add_file("foo-1.1.0/a", b"").build();
    tarball.push(0);

    let (json, _tarball) = PublishBuilder::new("foo", "1.1.0").build();
    let body = PublishBuilder::create_publish_body(&json, &tarball);

    let response = token.publish_crate(body).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball contains data after the end of the gzip stream"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_old_header() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let tarball = TarballBuilder::new()
        .add_file_with_header(tar::Header::new_old(), "foo-1.1.0/a", b"")
        .build();

    let (json, _tarball) = PublishBuilder::new("foo", "1.1.0").build();
    let body = PublishBuilder::create_publish_body(&json, &tarball);

    let response = token.publish_crate(body).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball is invalid: at byte 0: invalid tar identity: found [0, 0, 0, 0, 0, 0, 0, 0]"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_symlink() {
    let response = publish_tarball_with_entry(tar::EntryType::symlink()).await;
    assert_snapshot!(response, @r#"{"errors":[{"detail":"unexpected tar entry type Symlink found: foo-1.1.0/bar"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_chardev() {
    let response = publish_tarball_with_entry(tar::EntryType::character_special()).await;
    assert_snapshot!(response, @r#"{"errors":[{"detail":"unexpected tar entry type Char found: foo-1.1.0/bar"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_blockdev() {
    let response = publish_tarball_with_entry(tar::EntryType::block_special()).await;
    assert_snapshot!(response, @r#"{"errors":[{"detail":"unexpected tar entry type Block found: foo-1.1.0/bar"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_fifo() {
    let response = publish_tarball_with_entry(tar::EntryType::fifo()).await;
    assert_snapshot!(response, @r#"{"errors":[{"detail":"unexpected tar entry type Fifo found: foo-1.1.0/bar"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_contiguous_file() {
    let response = publish_tarball_with_entry(tar::EntryType::contiguous()).await;
    assert_snapshot!(response, @r#"{"errors":[{"detail":"uploaded tarball is invalid: at byte 0: decode policy rejected input: contiguous files (typeflag '7') are not allowed"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_gnu_sparse_file() {
    let response = publish_tarball_with_entry(tar::EntryType::new(b'S')).await;
    assert_snapshot!(response, @r#"{"errors":[{"detail":"uploaded tarball is invalid: at byte 0: unsupported tar typeflag 83"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn new_krate_tarball_with_unknown_entry_type() {
    let response = publish_tarball_with_entry(tar::EntryType::new(b'Z')).await;
    assert_snapshot!(response, @r#"{"errors":[{"detail":"uploaded tarball is invalid: at byte 0: unsupported tar typeflag 90"}]}"#);
}

#[tokio::test(flavor = "multi_thread")]
async fn empty_body() {
    let (app, _, user) = TestApp::full().with_user().await;

    let response = user.publish_crate(&[] as &[u8]).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"invalid metadata length"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn request_body_read_error() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let read_error = std::io::Error::new(
        std::io::ErrorKind::UnexpectedEof,
        "end of file before message length reached",
    );
    let body = Body::from_stream(stream::once(async { Err::<Bytes, _>(read_error) }));
    let url = "/api/v1/crates/new";
    let request = token.request_builder(Method::PUT, url).map(|_| body);

    let response = token.run::<()>(request).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"failed to read request body"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_utf8_manifest() {
    let (app, _, _, token) = TestApp::full().with_token().await;
    let upload = PublishBuilder::new("foo", "1.0.0").custom_manifest(Bytes::from_static(b"\xff"));

    let response = token.publish_crate(upload).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"uploaded tarball is malformed"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn json_len_truncated() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let response = token.publish_crate(&[0u8, 0] as &[u8]).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"invalid metadata length"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn json_bytes_truncated() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let response = token.publish_crate(&[100u8, 0, 0, 0, 0] as &[u8]).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"invalid metadata length for remaining payload: 100"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn tarball_len_truncated() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let json = br#"{ "name": "foo", "vers": "1.0.0" }"#;

    let mut bytes = BytesMut::new();
    bytes.put_u32_le(json.len() as u32);
    bytes.put_slice(json);
    bytes.put_u8(0);
    bytes.put_u8(0);

    let response = token.publish_crate(bytes.freeze()).await;

    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"invalid tarball length"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn tarball_bytes_truncated() {
    let (app, _, _, token) = TestApp::full().with_token().await;

    let json = br#"{ "name": "foo", "vers": "1.0.0" }"#;

    let mut bytes = BytesMut::new();
    bytes.put_u32_le(json.len() as u32);
    bytes.put_slice(json);
    bytes.put_u32_le(100);
    bytes.put_u8(0);

    let response = token.publish_crate(bytes.freeze()).await;
    assert_snapshot!(response.status(), @"400 Bad Request");
    assert_snapshot!(response.text(), @r#"{"errors":[{"detail":"invalid tarball length for remaining payload: 100"}]}"#);
    assert_that!(app.stored_files().await, is_empty());
}
