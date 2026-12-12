# Commandes IPC (Tauri)

Toutes les commandes sont enregistrées dans `lib.rs` via `collect_commands!` et génèrent
les bindings TypeScript dans `src/bindings.ts` (mode debug).

## Pages — `features/pages/commands.rs`

| Commande | Arguments | Retour | Description |
|---|---|---|---|
| `save_page` | `title: string, contents: string` | `void` | Sauvegarde une page markdown dans `app_data_dir/pages/<slug>.md` |
| `load_page` | `title: string` | `string` | Lit le contenu d'une page existante |
| `list_pages` | — | `string[]` | Liste les titres de toutes les pages (sans extension `.md`) |

## Registre — `features/registry/commands.rs`

| Commande | Arguments | Retour | Description |
|---|---|---|---|
| `get_world_list` | — | `WorldEntry[]` | Retourne la liste des mondes enregistrés (titre + path) |

## Mondes — `features/world/commands.rs`

| Commande | Arguments | Retour | Description |
|---|---|---|---|
| `open_world` | `path: string` | `World` | Charge un monde depuis son dossier (lit `chronica.json`) |
| `open_last_world` | — | `World` | Ouvre le dernier monde utilisé (depuis le registre global) |

## Types exposés au frontend

- **`World`** : `{ title: string, path: string, version: number }`
- **`WorldEntry`** : `{ title: string, path: string }`
