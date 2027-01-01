use crate::helpers::{GitCommand::*, TestCase};

/// The same file listed twice in `versioned_files`, each time with its own `regex`, must have
/// every match updated (the same as one entry with both patterns).
#[test]
fn regex_same_file_twice() {
    TestCase::new(file!())
        .git(&[
            Commit("initial commit"),
            Tag("0.1.0"),
            Commit("feat: A new feature"),
        ])
        .run("release");
}
