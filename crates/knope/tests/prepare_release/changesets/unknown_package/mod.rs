use crate::helpers::{
    GitCommand::{Commit, Tag},
    TestCase,
};

/// Change files for a package that isn't configured (e.g., a typo) are skipped, with a warning
#[test]
fn unknown_package() {
    TestCase::new(file!())
        .git(&[
            Commit("Initial commit"),
            Tag("first/v1.2.3"),
            Tag("second/v0.4.6"),
        ])
        .run("release");
}
