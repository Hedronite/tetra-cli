//! `tetractl pack` must point at Tetra, not at the removed `facet ncl`.

mod common;

#[test]
fn pack_hint_names_tetractl_and_not_facet_ncl() {
    let home = tempfile::tempdir().expect("temp dir");
    let out = home.path().join("pack");
    let out = out.to_str().expect("utf-8 path");
    let output = common::tetractl(&["pack", "--out", out], home.path(), home.path());
    assert!(
        output.status.success(),
        "tetractl pack failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("import with: tetractl check|eval"),
        "the import hint must name tetractl: {stdout}"
    );
    assert!(
        !stdout.contains("facet ncl"),
        "the import hint must not name the removed verb: {stdout}"
    );
}
