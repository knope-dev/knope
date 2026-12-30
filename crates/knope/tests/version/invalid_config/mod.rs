use crate::helpers::TestCase;

/// `--version` doesn't need the config, so it should work even if `knope.toml` is invalid.
#[test]
fn invalid_config() {
    TestCase::new(file!()).run("--version");
}
