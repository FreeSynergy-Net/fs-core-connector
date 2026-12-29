//! The program that asked, as the stamp names it: the package id and the version of the installed package.
//!
//! Pattern: Value Object - two checked values that belong together; there is no half program. The door makes it from its own measurement
//! of the image against the installed catalog, never from a value the client sends.

use fs_core_value::{PackageName, Version};

/// The installed package of the program that asked: its id and its version, so the released description of exactly that package is found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StampProgram {
    package: PackageName,
    version: Version,
}

impl StampProgram {
    /// The program `package` at `version`.
    #[must_use]
    pub const fn new(package: PackageName, version: Version) -> Self {
        Self { package, version }
    }

    /// The package id.
    #[must_use]
    pub const fn package(&self) -> &PackageName {
        &self.package
    }

    /// The version of the installed package.
    #[must_use]
    pub const fn version(&self) -> &Version {
        &self.version
    }
}
