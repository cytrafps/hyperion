//! Cœur d'Hyperion : config des machines, stockages et commande QEMU.

pub mod config;
pub mod qemu;
pub mod storage;
pub mod units;

pub use config::{ConfigError, VmConfig};
pub use qemu::{BuildError, QemuCommand, build};
pub use storage::Storages;

/// Lit une config de machine depuis du TOML, sans la valider.
///
/// # Errors
/// Le TOML est mal formé, ou un champ est inconnu ou mal typé.
pub fn parse_vm(toml_src: &str) -> Result<VmConfig, toml::de::Error> {
    toml::from_str(toml_src)
}

/// Lit la liste des stockages depuis du TOML.
///
/// # Errors
/// Le TOML est mal formé, ou un stockage est mal décrit.
pub fn parse_storages(toml_src: &str) -> Result<Storages, toml::de::Error> {
    toml::from_str(toml_src)
}
