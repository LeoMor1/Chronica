# Architecture du backend Tauri

## Vue d'ensemble

Organisation **par domaine métier** (`features/`) plutôt que par couche technique.
Chaque feature regroupe ses commandes IPC et sa logique métier, ce qui rend le code
autonome et évite les conflits de noms entre couches.

```
src-tauri/src/
├── main.rs                          Point d'entrée binaire
├── lib.rs                           Config Tauri + specta, enregistrement des commandes
├── app.rs                           Helper partagé : dossier app_data_dir
├── utils/                           Fonctions utilitaires transverses
│   ├── mod.rs
│   └── text.rs                      sanitize() — slugification de chaînes
└── features/
    ├── mod.rs
    ├── pages/                       Feature "pages markdown"
    │   ├── mod.rs
    │   ├── commands.rs              save_page, load_page, list_pages (IPC)
    │   └── service.rs               I/O fichiers .md
    ├── world/                       Feature "monde"
    │   ├── mod.rs                   re-export de World
    │   ├── commands.rs              open_world, open_last_world (IPC)
    │   ├── model.rs                 struct World (exposé au frontend)
    │   ├── marker.rs                lecture/écriture de chronica.json
    │   └── entry.rs                 WorldEntry (titre + path pour la liste)
    └── registry/                    Feature "registre global"
        ├── mod.rs
        ├── commands.rs              get_world_list (IPC)
        └── service.rs               singleton Registry (dernier monde + liste)
```

## Flux de données

```
Frontend (React/TS)
  │  invoke() via bindings générés (specta → src/bindings.ts)
  ▼
features/<domaine>/commands.rs    Validation des entrées, délégation au service
  │
  ▼
features/<domaine>/service.rs     Logique métier, accès disque
  │
  ▼
Système de fichiers               app_data_dir/ (registry.json, pages/*.md, <world>/chronica.json)
```

## Principes

- **Un dossier par domaine** (`pages`, `world`, `registry`) plutôt qu'un dossier par couche.
- **`commands.rs`** = uniquement de l'IPC Tauri (validation + délégation). Pas de logique disque.
- **`service.rs`** / **`model.rs`** / etc. = testable sans Tauri.
- **`app.rs`** = utilitaires transverses (accès au dossier de données).
- **`utils/`** = fonctions pures réutilisables partout (`text::sanitize`, etc.).
- Le singleton `Registry` est initialisé une fois au démarrage dans `lib.rs::run()`.
- Les noms sont dédupliqués : `world::entry` (WorldEntry) vs `registry::service` (Registry) — plus de collision.
