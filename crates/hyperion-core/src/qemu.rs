//! Génération de la commande QEMU à partir d'une config validée.
//!
//! Rien n'est implicite : `-nodefaults` coupe tous les périphériques par défaut
//! de QEMU, chaque périphérique présent vient d'une ligne de la config.

use std::fmt::Write as _;

use crate::config::{Aio, Cache, ConfigError, FirmwareKind, Hugepages, NicModel, VmConfig};
use crate::storage::{Storages, UnknownStorage};

pub const QEMU_BIN: &str = "/usr/bin/qemu-system-x86_64";
pub const RUN_DIR: &str = "/run/hyperion";
const OVMF_CODE: &str = "/usr/share/OVMF/OVMF_CODE_4M.fd";
const OVMF_CODE_SECBOOT: &str = "/usr/share/OVMF/OVMF_CODE_4M.secboot.fd";
const HYPERV: &str =
    "hv_relaxed,hv_vapic,hv_spinlocks=0x1fff,hv_time,hv_synic,hv_stimer,hv_vpindex";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arg {
    pub flag: &'static str,
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QemuCommand {
    pub program: String,
    pub args: Vec<Arg>,
    /// Ce que hyperiond applique autour de QEMU (épinglage, VLAN, TPM…).
    pub notes: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("config invalide ({} erreur(s))", .0.len())]
    Invalid(Vec<ConfigError>),
    #[error(transparent)]
    Storage(#[from] UnknownStorage),
}

impl QemuCommand {
    /// Arguments tels que passés à `execve`, programme compris.
    #[must_use]
    pub fn argv(&self) -> Vec<String> {
        let mut v = vec![self.program.clone()];
        for a in &self.args {
            v.push(a.flag.to_owned());
            v.extend(a.value.clone());
        }
        v
    }

    /// Commande lisible et copiable dans un shell : un argument par ligne.
    #[must_use]
    pub fn to_shell(&self) -> String {
        let mut out = self.program.clone();
        for a in &self.args {
            out.push_str(" \\\n  ");
            out.push_str(a.flag);
            if let Some(v) = &a.value {
                out.push(' ');
                out.push_str(&shell_quote(v));
            }
        }
        out.push('\n');
        if !self.notes.is_empty() {
            out.push('\n');
            for n in &self.notes {
                let _ = writeln!(out, "# {n}");
            }
        }
        out
    }
}

fn shell_quote(s: &str) -> String {
    let safe = |c: char| c.is_ascii_alphanumeric() || "_-./:=,@+".contains(c);
    if !s.is_empty() && s.chars().all(safe) {
        s.to_owned()
    } else {
        format!("'{}'", s.replace('\'', r"'\''"))
    }
}

/// Adresse MAC locale et stable pour une carte sans adresse fixée.
fn derived_mac(vm_id: u32, index: usize) -> String {
    // FNV-1a sur l'ID et le numéro de carte : stable d'un démarrage à l'autre.
    let mut h: u32 = 0x811c_9dc5;
    for b in vm_id
        .to_le_bytes()
        .into_iter()
        .chain(u32::try_from(index).unwrap_or(u32::MAX).to_le_bytes())
    {
        h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
    }
    let [a, b, c, _] = h.to_be_bytes();
    format!("52:54:00:{a:02X}:{b:02X}:{c:02X}")
}

/// Construit la commande QEMU d'une machine.
///
/// # Errors
/// La config est invalide, ou un volume désigne un stockage inconnu.
#[allow(clippy::too_many_lines)]
pub fn build(vm: &VmConfig, storages: &Storages) -> Result<QemuCommand, BuildError> {
    vm.validate().map_err(BuildError::Invalid)?;

    let run = format!("{RUN_DIR}/{}", vm.id);
    let mut args = vec![
        Arg {
            flag: "-nodefaults",
            value: None,
        },
        Arg {
            flag: "-no-user-config",
            value: None,
        },
    ];
    let mut notes = Vec::new();
    let mut push = |flag: &'static str, value: String| {
        args.push(Arg {
            flag,
            value: Some(value),
        });
    };

    push("-name", format!("{},debug-threads=on", vm.name));

    // Machine et mémoire
    let hp = vm.hugepages();
    let mut machine = "q35,accel=kvm,kernel-irqchip=on".to_owned();
    if hp != Hugepages::None {
        machine.push_str(",memory-backend=mem0");
    }
    push("-machine", machine);

    // Processeur
    let mut cpu = vm.cpu.model.clone();
    for f in &vm.cpu.flags {
        cpu.push(',');
        cpu.push_str(f);
    }
    if vm.cpu.hyperv {
        cpu.push(',');
        cpu.push_str(HYPERV);
    }
    push("-cpu", cpu);
    let t = vm.cpu.topology;
    push(
        "-smp",
        format!(
            "{},sockets={},cores={},threads={}",
            t.vcpus(),
            t.sockets,
            t.cores,
            t.threads
        ),
    );

    push("-m", vm.memory.size.to_string());
    if let Hugepages::Size2M | Hugepages::Size1G = hp {
        let dir = if hp == Hugepages::Size1G {
            "/dev/hugepages1G"
        } else {
            "/dev/hugepages"
        };
        push(
            "-object",
            format!(
                "memory-backend-file,id=mem0,size={},mem-path={dir},prealloc=on",
                vm.memory.size
            ),
        );
    }

    // Firmware
    if vm.firmware.kind == FirmwareKind::Uefi {
        let code = if vm.firmware.secure_boot {
            OVMF_CODE_SECBOOT
        } else {
            OVMF_CODE
        };
        push(
            "-drive",
            format!("if=pflash,unit=0,format=raw,readonly=on,file={code}"),
        );
        if let Some(efi) = &vm.firmware.efidisk {
            push(
                "-drive",
                format!(
                    "if=pflash,unit=1,format=raw,file={}",
                    storages.resolve(efi)?.display()
                ),
            );
        }
    }
    if vm.firmware.tpm.is_some() {
        push("-chardev", format!("socket,id=tpm0,path={run}/swtpm.sock"));
        push("-tpmdev", "emulator,id=tpm,chardev=tpm0".to_owned());
        push("-device", "tpm-crb,tpmdev=tpm".to_owned());
        notes.push(format!(
            "TPM : swtpm lancé par hyperiond sur {run}/swtpm.sock"
        ));
    }

    // Disques : un contrôleur VirtIO SCSI par disque, chacun avec son iothread
    let mut boot = 1;
    for d in &vm.disks {
        let path = storages.resolve(&d.volume)?;
        let ctl = format!("ctl-{}", d.id);
        let mut controller = format!("virtio-scsi-pci,id={ctl}");
        if d.iothread {
            push("-object", format!("iothread,id=io-{}", d.id));
            let _ = write!(controller, ",iothread=io-{}", d.id);
        }
        push("-device", controller);
        let cache = match d.cache {
            Cache::None => "none",
            Cache::Writeback => "writeback",
            Cache::Writethrough => "writethrough",
            Cache::Directsync => "directsync",
            Cache::Unsafe => "unsafe",
        };
        let aio = match d.aio {
            Aio::IoUring => "io_uring",
            Aio::Native => "native",
            Aio::Threads => "threads",
        };
        let mut drive = format!(
            "file={},if=none,id=drive-{},format=raw,cache={cache},aio={aio}",
            path.display(),
            d.id
        );
        if d.discard {
            drive.push_str(",discard=unmap");
        }
        push("-drive", drive);
        let mut dev = format!(
            "scsi-hd,drive=drive-{id},bus={ctl}.0,bootindex={boot}",
            id = d.id
        );
        if d.ssd {
            dev.push_str(",rotation_rate=1");
        }
        push("-device", dev);
        boot += 1;
    }

    // Réseau : le VLAN est posé sur le port du pont, pas dans QEMU
    for (i, n) in vm.nics.iter().enumerate() {
        let tap = format!("tap{}i{i}", vm.id);
        let q = n.queues.unwrap_or(1);
        let mut netdev = format!(
            "tap,id={},ifname={tap},script=no,downscript=no,vhost=on",
            n.id
        );
        if q > 1 {
            let _ = write!(netdev, ",queues={q}");
        }
        push("-netdev", netdev);
        let mac = n.mac.clone().unwrap_or_else(|| derived_mac(vm.id, i));
        let model = match n.model {
            NicModel::Virtio => "virtio-net-pci",
            NicModel::E1000e => "e1000e",
        };
        let mut dev = format!("{model},netdev={},mac={mac},bootindex={boot}", n.id);
        if q > 1 {
            let _ = write!(dev, ",mq=on,vectors={}", 2 * q + 2);
        }
        push("-device", dev);
        boot += 1;
        match n.vlan {
            Some(v) => notes.push(format!(
                "{} : port {tap} sur le pont {}, VLAN {v}",
                n.id, n.bridge
            )),
            None => notes.push(format!("{} : port {tap} sur le pont {}", n.id, n.bridge)),
        }
    }

    // Passthrough PCI
    for p in &vm.pci {
        let slot = p.host.rsplit_once('.').map_or("", |(s, _)| s);
        let siblings = vm.pci.iter().filter(|o| o.host.starts_with(slot)).count();
        let mut dev = format!("vfio-pci,host={}", p.host);
        if p.host.ends_with(".0") && siblings > 1 {
            dev.push_str(",multifunction=on");
        }
        if p.primary_gpu {
            dev.push_str(",x-vga=on");
        }
        push("-device", dev);
    }

    // USB
    if !vm.usb.is_empty() {
        push("-device", "qemu-xhci,id=xhci".to_owned());
    }
    for u in &vm.usb {
        let target = match (&u.device, &u.port) {
            (Some(d), _) => {
                let (v, p) = d.split_once(':').unwrap_or_default();
                format!("vendorid=0x{v},productid=0x{p}")
            }
            (None, Some(port)) => {
                let (bus, p) = port.split_once('-').unwrap_or_default();
                format!("hostbus={bus},hostport={p}")
            }
            (None, None) => unreachable!("rejeté par validate()"),
        };
        push("-device", format!("usb-host,bus=xhci.0,{target}"));
    }

    // Mémoire dynamique et agent invité
    if vm.balloon() {
        push("-device", "virtio-balloon-pci,id=balloon0".to_owned());
    }
    push(
        "-chardev",
        format!("socket,id=qga0,path={run}/qga.sock,server=on,wait=off"),
    );
    push("-device", "virtio-serial-pci,id=vserial0".to_owned());
    push(
        "-device",
        "virtserialport,chardev=qga0,name=org.qemu.guest_agent.0".to_owned(),
    );

    // Affichage : le GPU passé, sinon un écran VGA servi en VNC par socket
    push("-display", "none".to_owned());
    if vm.pci.iter().any(|p| p.primary_gpu) {
        push("-vga", "none".to_owned());
    } else {
        push("-vga", "std".to_owned());
        push("-vnc", format!("unix:{run}/vnc.sock"));
    }
    push(
        "-chardev",
        format!("socket,id=ser0,path={run}/serial0.sock,server=on,wait=off"),
    );
    push("-serial", "chardev:ser0".to_owned());
    push("-qmp", format!("unix:{run}/qmp.sock,server=on,wait=off"));

    if let Some(pin) = &vm.cpu.pin {
        let mode = if vm.exclusive_pin() {
            "réservés, retirés de l'ordonnanceur de l'hôte"
        } else {
            "partagés"
        };
        notes.insert(0, format!("Cœurs physiques {pin} {mode} : threads vCPU épinglés par hyperiond (cpuset), pas par QEMU"));
    }

    Ok(QemuCommand {
        program: QEMU_BIN.to_owned(),
        args,
        notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guillemets_shell() {
        assert_eq!(shell_quote("q35,accel=kvm"), "q35,accel=kvm");
        assert_eq!(shell_quote("a b"), "'a b'");
        assert_eq!(shell_quote("l'été"), r"'l'\''été'");
    }

    #[test]
    fn mac_derivee_stable_et_locale() {
        let a = derived_mac(100, 0);
        assert_eq!(a, derived_mac(100, 0));
        assert_ne!(a, derived_mac(100, 1));
        assert_ne!(a, derived_mac(101, 0));
        assert!(a.starts_with("52:54:00:"));
    }
}
