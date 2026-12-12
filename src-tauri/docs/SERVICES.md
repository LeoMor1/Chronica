# Services (logique métier)

Chaque domaine dans `features/` possède son propre `service.rs` (ou équivalent).

## `features/pages/service.rs` — Gestion des pages markdown

Stockage dans `app_data_dir/pages/`. Chaque page est un fichier `<slug>.md` où le slug
est dérivé du titre (minuscules, caractères non alphanumériques remplacés par `-`).

| Fonction | Description |
|---|---|
| `save_page(root, title, contents)` | Écrit le fichier markdown (crée le dossier si besoin) |
| `load_page(root, title)` | Lit le contenu d'une page |
| `list_pages(root)` | Liste les noms de fichiers `.md` (triés, sans extension) |

## `features/registry/service.rs` — Registre global (singleton)

Singleton thread-safe (`OnceLock<Mutex<Registry>>`) persisté dans `app_data_dir/registry.json`.

| Méthode | Description |
|---|---|
| `Registry::init(path)` | Initialise le singleton (crée le fichier s'il n'existe pas) |
| `Registry::get()` | Retourne le verrou sur l'instance globale |
| `get_last_world()` | Chemin du dernier monde ouvert |
| `set_last_world(path)` | Met à jour le dernier monde ouvert |
| `add_world(entry)` | Ajoute un monde à la liste |
| `list()` | Retourne la liste complète des mondes enregistrés |

## `features/world/` — Modèle et persistance des mondes

### `marker.rs` — `WorldMarker`

Lit/écrit le fichier `chronica.json` à la racine d'un dossier monde :

```json
{ "title": "Mon Monde", "version": 1.0 }
```

| Méthode | Description |
|---|---|
| `WorldMarker::new(title)` | Crée un marqueur avec version 1.0 |
| `save(dir)` | Écrit `chronica.json` dans le dossier |
| `load(dir)` | Lit et parse `chronica.json` |

### `entry.rs` — `WorldEntry`

Entrée lightweight utilisée dans la liste des mondes (titre + path uniquement).
Construite via `WorldEntry::new(&world)`.

### `model.rs` — `World`

Struct exposé au frontend via specta. Construit à partir d'un `WorldMarker` + chemin.
