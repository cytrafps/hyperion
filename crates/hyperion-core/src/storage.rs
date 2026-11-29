//! Stockages déclarés dans `/etc/hyperion/storage.toml` et résolution des volumes.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Deserialize;

use crate::config::Volume;

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Storage {
    /// Volumes en zvols d'un pool ZFS.
    Zfs { pool: String },
    /// Fichiers bruts dans un dossier.
    Dir { path: PathBuf },
}

/// Tous les stockages du nœud, par nom.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(transparent)]
pub struct Storages(pub BTreeMap<String, Storage>);

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("stockage « {0} » inconnu, déclaré nulle part dans storage.toml")]
pub struct UnknownStorage(pub String);

impl Storages {
    /// Chemin du périphérique bloc ou du fichier d'un volume.
    ///
    /// # Errors
    /// Le volume désigne un stockage qui n'est pas déclaré.
    pub fn resolve(&self, vol: &Volume) -> Result<PathBuf, UnknownStorage> {
        match self.0.get(&vol.storage) {
            Some(Storage::Zfs { pool }) => {
                Ok(PathBuf::from(format!("/dev/zvol/{pool}/{}", vol.name)))
            }
            Some(Storage::Dir { path }) => Ok(path.join(format!("{}.raw", vol.name))),
            None => Err(UnknownStorage(vol.storage.clone())),
        }
    }
}
