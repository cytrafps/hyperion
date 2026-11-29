//! `hyp` : ligne de commande d'Hyperion.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use hyperion_core::{BuildError, Storages, VmConfig, build, parse_storages, parse_vm};

#[derive(Parser)]
#[command(name = "hyp", version, about = "Ligne de commande d'Hyperion")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Vérifie la config d'une machine et liste toutes les erreurs
    Check {
        /// Fichier de la machine, par exemple /etc/hyperion/vm/100.toml
        vm: PathBuf,
    },
    /// Affiche la commande QEMU exacte générée pour une machine
    QemuCmd {
        vm: PathBuf,
        /// Déclaration des stockages
        #[arg(long, default_value = "/etc/hyperion/storage.toml")]
        storage: PathBuf,
        /// Un argument par ligne, sans mise en forme shell
        #[arg(long)]
        argv: bool,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::FAILURE
        }
    }
}

fn run(cmd: Command) -> Result<(), String> {
    match cmd {
        Command::Check { vm } => {
            let cfg = load_vm(&vm)?;
            cfg.validate().map_err(|errs| report(&vm, &errs))?;
            println!("{} ({}) : config valide", cfg.name, cfg.id);
            Ok(())
        }
        Command::QemuCmd { vm, storage, argv } => {
            let cfg = load_vm(&vm)?;
            let storages = load_storages(&storage)?;
            let cmd = build(&cfg, &storages).map_err(|e| match e {
                BuildError::Invalid(errs) => report(&vm, &errs),
                BuildError::Storage(e) => format!("{} : {e}", vm.display()),
            })?;
            if argv {
                cmd.argv().iter().for_each(|a| println!("{a}"));
            } else {
                print!("{}", cmd.to_shell());
            }
            Ok(())
        }
    }
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path)
        .map_err(|e| format!("{} : lecture impossible ({e})", path.display()))
}

fn load_vm(path: &Path) -> Result<VmConfig, String> {
    parse_vm(&read(path)?).map_err(|e| format!("{} : {e}", path.display()))
}

fn load_storages(path: &Path) -> Result<Storages, String> {
    parse_storages(&read(path)?).map_err(|e| format!("{} : {e}", path.display()))
}

fn report(path: &Path, errs: &[hyperion_core::ConfigError]) -> String {
    let mut out = format!("{} : {} erreur(s)", path.display(), errs.len());
    for e in errs {
        out.push_str("\n  - ");
        out.push_str(&e.to_string());
    }
    out
}
