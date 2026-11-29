//! La commande générée pour les machines d'exemple ne doit changer que volontairement.
//! Après une modification voulue, régénérer les fichiers de référence :
//! `cargo run -p hyp -- qemu-cmd --storage examples/storage.toml examples/vm/100.toml > crates/hyperion-core/tests/golden/100.sh`

use hyperion_core::{BuildError, build, parse_storages, parse_vm};

const STORAGE: &str = include_str!("../../../examples/storage.toml");

fn shell_for(vm_toml: &str) -> String {
    let vm = parse_vm(vm_toml).expect("TOML valide");
    let storages = parse_storages(STORAGE).expect("storage.toml valide");
    build(&vm, &storages)
        .expect("commande construite")
        .to_shell()
}

#[test]
fn win11_gaming_identique_a_la_reference() {
    assert_eq!(
        shell_for(include_str!("../../../examples/vm/100.toml")),
        include_str!("golden/100.sh")
    );
}

#[test]
fn ubuntu_docker_identique_a_la_reference() {
    assert_eq!(
        shell_for(include_str!("../../../examples/vm/101.toml")),
        include_str!("golden/101.sh")
    );
}

#[test]
fn argv_reprend_la_commande_sans_guillemets() {
    let vm = parse_vm(include_str!("../../../examples/vm/101.toml")).unwrap();
    let argv = build(&vm, &parse_storages(STORAGE).unwrap())
        .unwrap()
        .argv();
    assert_eq!(argv[0], "/usr/bin/qemu-system-x86_64");
    assert_eq!(&argv[1..3], ["-nodefaults", "-no-user-config"]);
    let smp = argv.iter().position(|a| a == "-smp").unwrap();
    assert_eq!(argv[smp + 1], "8,sockets=1,cores=4,threads=2");
}

#[test]
fn toutes_les_erreurs_remontent_d_un_coup() {
    let vm = parse_vm(
        r#"
        id = 7
        name = "Mauvais Nom"
        profile = "density"
        [firmware]
        type = "bios"
        secure_boot = true
        [cpu]
        topology = { sockets = 1, cores = 4, threads = 2 }
        pin = "0-1"
        [memory]
        size = "16G"
        hugepages = "1G"
        [[disk]]
        id = "sda"
        volume = "local-zfs:d0"
        aio = "native"
        cache = "writeback"
        [[nic]]
        id = "net0"
        bridge = "vmbr0"
        vlan = 5000
        queues = 16
        [[usb]]
        device = "046d:c547"
        port = "1-4"
        "#,
    )
    .unwrap();
    let errs = vm.validate().unwrap_err();
    let fields: Vec<_> = errs.iter().map(|e| e.field.as_str()).collect();
    assert_eq!(
        fields,
        [
            "id",
            "name",
            "firmware.secure_boot",
            "cpu.pin",
            "memory.balloon",
            "disk.id",
            "disk.aio",
            "nic.vlan",
            "nic.queues",
            "usb"
        ]
    );
    assert!(
        matches!(build(&vm, &parse_storages(STORAGE).unwrap()), Err(BuildError::Invalid(e)) if e.len() == 10)
    );
}

#[test]
fn stockage_inconnu() {
    let src = include_str!("../../../examples/vm/101.toml")
        .replace("local-zfs:vm-101-disk-0", "nvme:vm-101-disk-0");
    let vm = parse_vm(&src).unwrap();
    let err = build(&vm, &parse_storages(STORAGE).unwrap()).unwrap_err();
    assert_eq!(
        err.to_string(),
        "stockage « nvme » inconnu, déclaré nulle part dans storage.toml"
    );
}

#[test]
fn champ_inconnu_refuse() {
    let src = include_str!("../../../examples/vm/101.toml")
        .replace("[memory]", "[memory]\nsizee = \"8G\"");
    assert!(parse_vm(&src).unwrap_err().to_string().contains("sizee"));
}
