# Architecture (proposition)

Document de travail. Rien n'est figé tant que le code n'existe pas, mais chaque choix ici découle d'une promesse du README : performant par défaut, contrôle total, rien de caché.

## Vue d'ensemble

```
            navigateur        hyp (CLI)        Terraform
                 \                |                /
                  └──── API HTTP + WebSocket ─────┘
                                  │
                           hyperiond (démon)
            état désiré : /etc/hyperion/*.toml  ⇄  état réel
                 │              │              │
             QEMU/KVM       stockage        réseau
          (QMP, cgroups)  (ZFS, LVM-thin)  (ponts, VLAN, nftables)
                                  │
                       Debian 13, noyau 6.12 LTS
```

## Composants

**Système hôte.** Debian 13 minimal. Objectif : une image système en deux partitions A/B (construite avec mkosi, démarrée par systemd-boot), pour que chaque mise à jour garde la version précédente démarrable. La V0 peut démarrer sur une installation Debian classique avec des paquets, l'image A/B arrive ensuite.

**hyperiond.** Un seul démon par nœud. Il lit l'état désiré dans des fichiers TOML (une machine = un fichier), le compare à l'état réel et applique les différences. Il génère la ligne de commande QEMU, lance chaque machine dans son propre scope systemd et la pilote ensuite par QMP. L'épinglage et l'isolation des cœurs passent par les cgroups v2 (`cpuset`), les hugepages par `hugetlbfs`.

**QEMU sans libvirt.** Le démon parle directement à QEMU. C'est ce qui permet d'afficher la commande exacte et de la rendre modifiable. Le prix : réécrire ce que libvirt apporte (confinement AppArmor par machine, gestion à chaud des périphériques). À prévoir dès la V0 pour le confinement.

**Stockage.** ZFS (zvols) par défaut, LVM-thin et dossier qcow2 en options. Sauvegardes : snapshots incrémentaux envoyés vers un stockage S3 ou un autre nœud.

**Réseau.** Ponts Linux et VLAN configurés par systemd-networkd, pare-feu par nftables, règles par machine et par groupe.

**Console.** Console série par socket Unix, affichage graphique en SPICE ou VNC relayé en WebSocket.

**Interface web.** Application TypeScript servie par le démon. Elle n'utilise que l'API publique : tout ce que fait l'interface est scriptable par la CLI, l'API ou Terraform.

## Décisions

| Sujet | Choix | Pourquoi |
| --- | --- | --- |
| Licence | **AGPL-3.0-or-later** pour le démon et l'interface | Personne ne peut revendre une version fermée en service hébergé, comme pour Proxmox. La CLI, le SDK et le provider Terraform pourront passer en Apache-2.0 pour faciliter les intégrations. |
| Langage du démon | **Rust** | Meilleur pari sur le long terme : les VMM modernes (Cloud Hypervisor, Firecracker, crosvm) et les briques rust-vmm sont en Rust, ce qui ouvre la voie à un moteur maison sans changer de langage. Le système de types évite des bugs qui coûteraient des données. Proxmox écrit aussi ses nouveaux composants en Rust. |
| Interface | **Svelte** (à confirmer) | Léger et rapide, adapté à une interface dense mise à jour en temps réel. |
| Format de config | **TOML** | Lisible, commentable, sans pièges d'indentation. |
| Couche QEMU | **QMP direct**, sans libvirt | Transparence : la commande exacte est affichée et modifiable. |

## Prochaines étapes

1. ~~Lire un fichier TOML et générer la commande QEMU~~ : fait, voir `crates/`.
2. Démarrer et arrêter une VM par QMP, dans un scope systemd.
3. Appliquer l'épinglage des cœurs et les hugepages, mesurer la latence avec et sans (cyclictest dans l'invité).
4. Exposer l'API HTTP et brancher la maquette « Matériel » dessus.
