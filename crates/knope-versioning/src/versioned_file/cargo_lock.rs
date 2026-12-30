use relative_path::RelativePathBuf;
use toml_edit::{Array, DocumentMut, TomlError, value};
use tracing::warn;

use crate::{Action, semver::Version};

/// Represents a Cargo.lock file.
#[derive(Clone, Debug)]
pub struct CargoLock {
    pub(super) path: RelativePathBuf,
    document: DocumentMut,
    diff: Vec<String>,
}

impl CargoLock {
    /// Parses the raw TOML without checking the format, yet.
    pub fn new(path: RelativePathBuf, toml: &str) -> Result<Self, Error> {
        let document: DocumentMut = toml.parse().map_err(|source| Error::Toml {
            source: Box::new(source),
            path: path.clone(),
        })?;
        Ok(Self {
            path,
            document,
            diff: Vec::new(),
        })
    }

    pub fn set_version(
        mut self,
        new_version: &Version,
        dependency: Option<&str>,
    ) -> Result<Self, SetError> {
        let dependency = dependency.ok_or(SetError::MissingDependency)?;

        match self.document.get("version") {
            None => warn!("Unknown version of Cargo.lock, outcome may be unexpected"),
            Some(version)
                if version
                    .as_integer()
                    .is_some_and(|version| (3..=4).contains(&version)) => {}
            Some(version) => {
                warn!("Unsupported version of Cargo.lock: {version}. Outcome may be unexpected");
            }
        }

        let packages = self
            .document
            .get_mut("package")
            .and_then(|package| package.as_array_of_tables_mut())
            .ok_or_else(|| SetError::MissingPackageArray(self.path.clone()))?;
        let mut old_references = Vec::new();
        for package in packages.iter_mut() {
            let name = package
                .get("name")
                .and_then(|name| name.as_str())
                .ok_or_else(|| SetError::MalformedPackage(self.path.clone()))?;
            // Only crates in this workspace (or other path dependencies) have no `source`.
            // An entry with one is a different crate which happens to share the name.
            if name != dependency || package.contains_key("source") {
                continue;
            }
            self.diff.push(format!("{name} = {new_version}"));
            match package.get_mut("version") {
                Some(version) => {
                    if let Some(old_version) = version.as_str() {
                        old_references.push(format!("{dependency} {old_version}"));
                    }
                    *version = value(new_version.to_string());
                }
                None => {
                    package.insert("version", value(new_version.to_string()));
                }
            }
        }

        // When several packages share a name, the packages depending on them list the version too.
        for dependency_reference in packages
            .iter_mut()
            .filter_map(|package| package.get_mut("dependencies")?.as_array_mut())
            .flat_map(Array::iter_mut)
        {
            if dependency_reference
                .as_str()
                .is_some_and(|reference| old_references.iter().any(|old| old == reference))
            {
                let decor = dependency_reference.decor().clone();
                *dependency_reference = format!("{dependency} {new_version}").into();
                *dependency_reference.decor_mut() = decor;
            }
        }
        Ok(self)
    }

    pub(super) fn write(self) -> Option<Action> {
        if self.diff.is_empty() {
            return None;
        }
        Some(Action::WriteToFile {
            content: self.document.to_string(),
            path: self.path,
            diff: self.diff.join(", "),
        })
    }
}

#[derive(Debug, thiserror::Error)]
#[cfg_attr(feature = "miette", derive(miette::Diagnostic))]
pub enum Error {
    #[error("Invalid TOML in {path}: {source}")]
    #[cfg_attr(
        feature = "miette",
        diagnostic(code(knope_versioning::cargo_lock::toml))
    )]
    Toml {
        path: RelativePathBuf,
        #[source]
        source: Box<TomlError>,
    },
}

#[derive(Debug, thiserror::Error)]
#[cfg_attr(feature = "miette", derive(miette::Diagnostic))]
pub enum SetError {
    #[error("Dependency was not specified when setting the version")]
    #[cfg_attr(
        feature = "miette",
        diagnostic(
            code(knope_versioning::cargo_lock::missing_dependency),
            help("This is likely a bug, please report it."),
            url("https://github.com/knope-dev/knope/issues"),
        )
    )]
    MissingDependency,
    #[error("{0} is expected to have an array of packages, but it does not")]
    #[cfg_attr(
        feature = "miette",
        diagnostic(code(knope_versioning::cargo_lock::missing_package_array)),
        help("The Cargo.lock may be malformed, or Knope may not yet support a newer format.")
    )]
    MissingPackageArray(RelativePathBuf),
    #[error(
        "Every package in {0} is expected to have a 'name' field containing a string, but one does not"
    )]
    #[cfg_attr(
        feature = "miette",
        diagnostic(code(knope_versioning::cargo_lock::missing_package_name)),
        help("The Cargo.lock may be malformed, or Knope may not yet support a newer format.")
    )]
    MalformedPackage(RelativePathBuf),
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use pretty_assertions::assert_eq;

    use super::*;

    fn set_version(lock: &str, version: &str) -> Option<Action> {
        CargoLock::new(RelativePathBuf::from("Cargo.lock"), lock)
            .unwrap()
            .set_version(&Version::from_str(version).unwrap(), Some("log"))
            .unwrap()
            .write()
    }

    #[test]
    fn leave_other_crates_with_the_same_name() {
        let lock = r#"version = 4

[[package]]
name = "app"
version = "0.1.0"
dependencies = [
 "log 0.4.29",
]

[[package]]
name = "cli"
version = "0.1.0"
dependencies = [
 "app",
 "log 0.1.0",
]

[[package]]
name = "log"
version = "0.1.0"

[[package]]
name = "log"
version = "0.4.29"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5e5032e24019045c762d3c0f28f5b6b8bbf38563a65908389bf7978758920897"
"#;

        let expected = Action::WriteToFile {
            path: RelativePathBuf::from("Cargo.lock"),
            content: lock.replace("\"log 0.1.0\"", "\"log 0.2.0\"").replace(
                "name = \"log\"\nversion = \"0.1.0\"",
                "name = \"log\"\nversion = \"0.2.0\"",
            ),
            diff: "log = 0.2.0".to_string(),
        };

        assert_eq!(set_version(lock, "0.2.0"), Some(expected));
    }

    #[test]
    fn only_other_crates_with_the_same_name() {
        let lock = r#"version = 4

[[package]]
name = "log"
version = "0.4.29"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5e5032e24019045c762d3c0f28f5b6b8bbf38563a65908389bf7978758920897"
"#;

        assert_eq!(set_version(lock, "0.2.0"), None);
    }
}
