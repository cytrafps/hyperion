<p align="center"><img src="brand/svg/logo-horizontal-clair.svg#gh-light-mode-only" height="56" alt="Hyperion"><img src="brand/svg/logo-horizontal-sombre.svg#gh-dark-mode-only" height="56" alt="Hyperion"></p>

<p align="center">Hyperviseur open source, rapide et léger, qui donne le contrôle total sur chaque machine.</p>

---

> **État : prototype.** Rien n'est encore installable. Le dépôt contient les maquettes de l'interface, l'identité visuelle, l'architecture et une première brique Rust qui transforme la config d'une machine en commande QEMU.

## Pourquoi un nouvel hyperviseur

Proxmox VE et ESXi font le travail, mais laissent l'utilisateur régler seul ce qui compte :

- **Performant par défaut.** Chaque machine part avec des réglages adaptés à son usage : CPU en mode `host`, VirtIO, cœurs épinglés dans le même CCD, hugepages, NUMA aligné. Trois profils (Équilibré, Faible latence, Densité) pré-remplissent tout, et chaque valeur reste modifiable.
- **Contrôle total, sans boîte noire.** L'écran Matériel expose tous les paramètres de QEMU. La commande réellement exécutée est affichée et copiable. La configuration d'une machine est un fichier texte versionnable, qui fait foi.
- **Windows sans douleur.** Pilotes VirtIO injectés à l'installation, TPM 2.0 et Secure Boot prêts, passthrough GPU guidé.
- **Le processeur visible.** Une carte des cœurs montre quelle machine tourne où, réservée ou partagée.
- **Mises à jour sans risque.** Système en deux partitions A/B : la version précédente reste démarrable en un clic.

## Maquettes

Ouvrir les fichiers de [`design/maquettes/`](design/maquettes/) dans un navigateur :

| Écran | Fichier |
| --- | --- |
| Vue d'ensemble du nœud : arborescence, carte des cœurs, machines, journal des tâches | [`index.html`](design/maquettes/index.html) |
| Matériel d'une machine : tous les paramètres, commande QEMU et fichier de config | [`vm-materiel.html`](design/maquettes/vm-materiel.html) |
| Création en mode Complet : sept étapes, choix des cœurs, aperçu des écarts avec le profil | [`vm-creation.html`](design/maquettes/vm-creation.html) |

Les données affichées sont des exemples réalistes pour un Ryzen 9 7950X avec 64 Go de mémoire.

## Feuille de route

| Version | Contenu |
| --- | --- |
| V0, un serveur | ISO d'installation, interface web, machines Linux et Windows, console, snapshots, carte des cœurs |
| V1, le quotidien | Sauvegardes (dont S3), conteneurs, modèles, API publique et provider Terraform, import depuis Proxmox et ESXi |
| V2, le cluster | Plusieurs nœuds, migration à chaud, haute disponibilité, stockage partagé |

## Dépôt

```
brand/            logo, favicon, icônes, guide d'usage (guide-logo.png)
crates/           code Rust : config, génération de la commande QEMU, CLI hyp
examples/         configs de machines d'exemple
design/maquettes/ maquettes HTML statiques de l'interface
docs/             architecture et décisions
tools/            script qui régénère les SVG du logo
```

## Prototype

Le démon s'écrit en Rust. Première brique : lire la config TOML d'une machine, la valider et produire la commande QEMU exacte.

```sh
cargo run -p hyp -- check examples/vm/100.toml
cargo run -p hyp -- qemu-cmd --storage examples/storage.toml examples/vm/100.toml
```

Choix techniques et prochaines étapes : [`docs/architecture.md`](docs/architecture.md).

## Licence

[AGPL-3.0-or-later](LICENSE).

## Nom

« Hyperion » est un nom de travail. Une recherche de marque est à faire avant toute publication.
