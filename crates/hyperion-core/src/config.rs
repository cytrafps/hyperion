//! Config d'une machine, telle qu'écrite dans `/etc/hyperion/vm/<id>.toml`.
//!
//! Le fichier fait foi : l'interface, l'API et la CLI le lisent et l'écrivent.
//! Les profils ne fournissent que des valeurs par défaut, toujours surchargeables.

use std::collections::HashSet;
use std::fmt;

use serde::Deserialize;

use crate::units::{Bytes, CpuList, GIB, MIB};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VmConfig {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub profile: Profile,
    pub firmware: Firmware,
    pub cpu: Cpu,
    pub memory: Memory,
    #[serde(default, rename = "disk")]
    pub disks: Vec<Disk>,
    #[serde(default, rename = "nic")]
    pub nics: Vec<Nic>,
    #[serde(default, rename = "pci")]
    pub pci: Vec<PciDevice>,
    #[serde(default, rename = "usb")]
    pub usb: Vec<UsbDevice>,
    pub autostart: Option<Autostart>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    #[default]
    Balanced,
    Latency,
    Density,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Firmware {
    #[serde(rename = "type")]
    pub kind: FirmwareKind,
    #[serde(default)]
    pub secure_boot: bool,
    pub tpm: Option<Tpm>,
    /// Variables UEFI, obligatoire en UEFI : `local-zfs:vm-100-efi`.
    pub efidisk: Option<Volume>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FirmwareKind {
    Uefi,
    Bios,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Tpm {
    #[serde(rename = "2.0")]
    V2,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cpu {
    #[serde(default = "default_cpu_model")]
    pub model: String,
    pub topology: Topology,
    /// Cœurs physiques réservés. Absent : l'ordonnanceur place la machine.
    pub pin: Option<CpuList>,
    /// Enlightenments Hyper-V, pour les invités Windows.
    #[serde(default)]
    pub hyperv: bool,
    /// Flags ajoutés tels quels au modèle : `["+invtsc"]`.
    #[serde(default)]
    pub flags: Vec<String>,
}

fn default_cpu_model() -> String {
    "host".to_owned()
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Topology {
    pub sockets: u32,
    pub cores: u32,
    pub threads: u32,
}

impl Topology {
    #[must_use]
    pub fn vcpus(&self) -> u32 {
        self.sockets
            .saturating_mul(self.cores)
            .saturating_mul(self.threads)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Memory {
    pub size: Bytes,
    /// Absent : défaut du profil (1 Go en faible latence, aucune sinon).
    pub hugepages: Option<Hugepages>,
    /// Absent : défaut du profil (actif en densité seulement).
    pub balloon: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Hugepages {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "2M")]
    Size2M,
    #[serde(rename = "1G")]
    Size1G,
}

impl Hugepages {
    #[must_use]
    pub fn page_size(self) -> Option<u64> {
        match self {
            Self::None => None,
            Self::Size2M => Some(2 * MIB),
            Self::Size1G => Some(GIB),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Disk {
    pub id: String,
    pub volume: Volume,
    /// Taille à la création. Ignorée pour un volume qui existe déjà.
    pub size: Option<Bytes>,
    #[serde(default)]
    pub cache: Cache,
    #[serde(default)]
    pub aio: Aio,
    #[serde(default = "yes")]
    pub iothread: bool,
    #[serde(default = "yes")]
    pub discard: bool,
    #[serde(default = "yes")]
    pub ssd: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cache {
    #[default]
    None,
    Writeback,
    Writethrough,
    Directsync,
    Unsafe,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum Aio {
    #[default]
    #[serde(rename = "io_uring")]
    IoUring,
    #[serde(rename = "native")]
    Native,
    #[serde(rename = "threads")]
    Threads,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Nic {
    pub id: String,
    pub bridge: String,
    pub vlan: Option<u16>,
    /// Files de la carte (multiqueue). Absent : une seule.
    pub queues: Option<u32>,
    /// Absent : adresse locale stable, déduite de l'ID et du numéro de carte.
    pub mac: Option<String>,
    #[serde(default)]
    pub model: NicModel,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NicModel {
    #[default]
    Virtio,
    E1000e,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PciDevice {
    /// Une fonction PCI : `0000:03:00.0`. Une entrée par fonction.
    pub host: String,
    /// Sortie vidéo principale de la machine.
    #[serde(default)]
    pub primary_gpu: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UsbDevice {
    /// Périphérique précis, où qu'il soit branché : `046d:c547`.
    pub device: Option<String>,
    /// Port physique de l'hôte, quel que soit le périphérique : `1-4`.
    pub port: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Autostart {
    pub order: u32,
    /// Secondes d'attente avant de démarrer la machine suivante.
    #[serde(default)]
    pub delay: u32,
}

/// Référence à un volume : `stockage:nom`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Volume {
    pub storage: String,
    pub name: String,
}

impl TryFrom<String> for Volume {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.split_once(':') {
            Some((st, n)) if is_ident(st) && is_ident(n) => Ok(Self {
                storage: st.to_owned(),
                name: n.to_owned(),
            }),
            _ => Err(format!(
                "volume invalide : « {s} », attendu « stockage:nom »"
            )),
        }
    }
}

impl fmt::Display for Volume {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.storage, self.name)
    }
}

fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Une erreur de config, rattachée au champ concerné.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub field: String,
    pub message: String,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} : {}", self.field, self.message)
    }
}

impl VmConfig {
    #[must_use]
    pub fn hugepages(&self) -> Hugepages {
        self.memory.hugepages.unwrap_or(match self.profile {
            Profile::Latency => Hugepages::Size1G,
            Profile::Balanced | Profile::Density => Hugepages::None,
        })
    }

    #[must_use]
    pub fn balloon(&self) -> bool {
        self.memory
            .balloon
            .unwrap_or(self.profile == Profile::Density)
    }

    /// Cœurs réservés à la machine seule (faible latence) ou partagés.
    #[must_use]
    pub fn exclusive_pin(&self) -> bool {
        self.profile == Profile::Latency
    }

    /// Vérifie la cohérence de la config et renvoie toutes les erreurs d'un coup.
    ///
    /// # Errors
    /// La liste des erreurs trouvées, vide jamais.
    #[allow(clippy::too_many_lines)]
    pub fn validate(&self) -> Result<(), Vec<ConfigError>> {
        let mut errs = Vec::new();
        let mut err = |field: &str, message: String| {
            errs.push(ConfigError {
                field: field.to_owned(),
                message,
            });
        };

        if !(100..=999_999_999).contains(&self.id) {
            err(
                "id",
                format!("{} hors de la plage 100 à 999999999", self.id),
            );
        }
        if self.name.is_empty()
            || self.name.len() > 63
            || !self
                .name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || self.name.starts_with('-')
        {
            err(
                "name",
                format!(
                    "« {} » : minuscules, chiffres et tirets, 63 caractères au plus",
                    self.name
                ),
            );
        }

        let fw = &self.firmware;
        match fw.kind {
            FirmwareKind::Uefi if fw.efidisk.is_none() => {
                err(
                    "firmware.efidisk",
                    "obligatoire en UEFI pour garder les variables (clés, ordre de démarrage)"
                        .into(),
                );
            }
            FirmwareKind::Bios if fw.secure_boot => {
                err("firmware.secure_boot", "demande un firmware UEFI".into());
            }
            FirmwareKind::Bios if fw.efidisk.is_some() => {
                err("firmware.efidisk", "inutile en BIOS".into());
            }
            _ => {}
        }

        let t = self.cpu.topology;
        if t.sockets == 0 || t.cores == 0 || !(1..=2).contains(&t.threads) {
            err(
                "cpu.topology",
                "sockets et cores au moins 1, threads 1 ou 2".into(),
            );
        } else if t.vcpus() > 512 {
            err(
                "cpu.topology",
                format!("{} vCPU, 512 au maximum", t.vcpus()),
            );
        }
        if let Some(pin) = &self.cpu.pin {
            let wanted = t.sockets * t.cores;
            if pin.cores().len() as u64 != u64::from(wanted) {
                err(
                    "cpu.pin",
                    format!(
                        "{} cœur(s) physique(s) épinglé(s) pour {wanted} cœur(s) dans la topologie : il en faut autant",
                        pin.cores().len()
                    ),
                );
            }
        }
        for flag in &self.cpu.flags {
            if !(flag.starts_with('+') || flag.starts_with('-'))
                || flag.len() < 2
                || flag.contains(',')
            {
                err("cpu.flags", format!("« {flag} » : écrire +flag ou -flag"));
            }
        }

        let hp = self.hugepages();
        if let Some(page) = hp.page_size()
            && !self.memory.size.0.is_multiple_of(page)
        {
            err(
                "memory.size",
                format!(
                    "{} n'est pas un multiple des hugepages choisies",
                    self.memory.size
                ),
            );
        }
        if self.memory.size.0 < 64 * MIB {
            err("memory.size", "64M au minimum".into());
        }
        if self.balloon() && hp != Hugepages::None {
            err(
                "memory.balloon",
                "incompatible avec les hugepages, toute la mémoire est préallouée".into(),
            );
        }

        let mut seen = HashSet::new();
        for d in &self.disks {
            if !is_numbered(&d.id, "scsi") {
                err("disk.id", format!("« {} » : attendu scsi0, scsi1…", d.id));
            }
            if !seen.insert(d.id.as_str()) {
                err("disk.id", format!("« {} » utilisé deux fois", d.id));
            }
            if d.aio == Aio::Native && !matches!(d.cache, Cache::None | Cache::Directsync) {
                err(
                    "disk.aio",
                    format!(
                        "{} : native demande cache = \"none\" ou \"directsync\"",
                        d.id
                    ),
                );
            }
        }
        if self.disks.is_empty() {
            err("disk", "au moins un disque".into());
        }

        let mut seen = HashSet::new();
        for n in &self.nics {
            if !is_numbered(&n.id, "net") {
                err("nic.id", format!("« {} » : attendu net0, net1…", n.id));
            }
            if !seen.insert(n.id.as_str()) {
                err("nic.id", format!("« {} » utilisé deux fois", n.id));
            }
            if let Some(v) = n.vlan
                && !(1..=4094).contains(&v)
            {
                err("nic.vlan", format!("{v} hors de la plage 1 à 4094"));
            }
            if let Some(q) = n.queues {
                if q == 0 || q > t.vcpus().max(1) {
                    err(
                        "nic.queues",
                        format!(
                            "{q} file(s) pour {} vCPU : entre 1 et le nombre de vCPU",
                            t.vcpus()
                        ),
                    );
                }
                if n.model != NicModel::Virtio && q > 1 {
                    err(
                        "nic.queues",
                        "plusieurs files demandent le modèle virtio".into(),
                    );
                }
            }
            if let Some(mac) = &n.mac
                && !is_mac(mac)
            {
                err("nic.mac", format!("« {mac} » : attendu AA:BB:CC:DD:EE:FF"));
            }
        }

        let mut gpus = 0;
        for p in &self.pci {
            if !is_pci_function(&p.host) {
                err(
                    "pci.host",
                    format!(
                        "« {} » : attendu une fonction complète, comme 0000:03:00.0",
                        p.host
                    ),
                );
            }
            gpus += usize::from(p.primary_gpu);
        }
        if gpus > 1 {
            err(
                "pci.primary_gpu",
                "un seul GPU principal par machine".into(),
            );
        }

        for u in &self.usb {
            match (&u.device, &u.port) {
                (Some(d), None) if !is_usb_id(d) => err(
                    "usb.device",
                    format!("« {d} » : attendu vvvv:pppp en hexadécimal"),
                ),
                (None, Some(p)) if !is_usb_port(p) => {
                    err("usb.port", format!("« {p} » : attendu bus-port, comme 1-4"));
                }
                (Some(_), Some(_)) | (None, None) => {
                    err("usb", "indiquer soit device, soit port".into());
                }
                _ => {}
            }
        }

        if errs.is_empty() { Ok(()) } else { Err(errs) }
    }
}

fn is_numbered(id: &str, prefix: &str) -> bool {
    id.strip_prefix(prefix).is_some_and(|n| {
        !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && (n == "0" || !n.starts_with('0'))
    })
}

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_mac(s: &str) -> bool {
    let parts: Vec<_> = s.split(':').collect();
    parts.len() == 6 && parts.iter().all(|p| is_hex(p, 2))
}

fn is_pci_function(s: &str) -> bool {
    // dddd:bb:ss.f
    let Some((rest, func)) = s.rsplit_once('.') else {
        return false;
    };
    let parts: Vec<_> = rest.split(':').collect();
    parts.len() == 3
        && is_hex(parts[0], 4)
        && is_hex(parts[1], 2)
        && is_hex(parts[2], 2)
        && func.len() == 1
        && matches!(func.as_bytes()[0], b'0'..=b'7')
}

fn is_usb_id(s: &str) -> bool {
    s.split_once(':')
        .is_some_and(|(v, p)| is_hex(v, 4) && is_hex(p, 4))
}

fn is_usb_port(s: &str) -> bool {
    s.split_once('-').is_some_and(|(b, p)| {
        !b.is_empty()
            && b.bytes().all(|c| c.is_ascii_digit())
            && !p.is_empty()
            && p.split('.')
                .all(|x| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit()))
    })
}
