use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, OnceLock},
};

use serde::{Deserialize, Serialize};

use crate::features::world::entry::WorldEntry;

/// Registre global persisté dans `app_data_dir/registry.json`.
///
/// Contient la liste des mondes connus et le chemin du dernier monde ouvert.
/// Accès thread-safe via singleton [`Registry::get`].
#[derive(Serialize, Deserialize)]
pub struct Registry {
    world_list: Vec<WorldEntry>,
    last_world: String,
}

static INSTANCE: OnceLock<Mutex<Registry>> = OnceLock::new();
static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

impl Registry {
    /// Crée un registre vide (aucun monde, aucun dernier monde).
    fn empty() -> Registry {
        Registry {
            world_list: Vec::new(),
            last_world: String::new(),
        }
    }

    /// Retourne le chemin du fichier `registry.json` dans le dossier `path`.
    fn file_path(path: &Path) -> PathBuf {
        path.join("registry.json")
    }

    /// Charge le registre depuis le fichier JSON situé dans `path`.
    ///
    /// # Erreurs
    /// Si le fichier n'existe pas ou est illisible/invalide.
    fn load(path: &Path) -> Result<Self, String> {
        let file = Registry::file_path(path);
        if !file.exists() {
            return Err(format!("Le fichier n'existe pas: {}", file.display()));
        }
        let json = fs::read_to_string(file).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }

    /// Persiste le registre dans `app_data_dir/registry.json` (JSON pretty-printé).
    pub fn save(&self) -> Result<(), String> {
        let dir = Self::data_dir()?;
        let file = Registry::file_path(dir);
        let f = File::create(&file).map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(&f, self).map_err(|e| e.to_string())
    }

    /// Initialise le singleton global à partir du dossier `path`.
    ///
    /// Stocke `path` comme dossier de données, crée `registry.json` s'il est absent,
    /// puis charge le contenu dans l'instance globale.
    ///
    /// # Erreurs
    /// Si appelé deux fois, ou si le fichier ne peut pas être créé/lu.
    pub fn init(path: &Path) -> Result<(), String> {
        DATA_DIR
            .set(path.to_path_buf())
            .map_err(|_| "Registry::init appelé deux fois".to_string())?;

        let file = Registry::file_path(path);
        if !file.exists() {
            if let Some(parent) = file.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            Registry::empty().save()?;
        }
        let loaded = Registry::load(path)?;
        INSTANCE
            .set(Mutex::new(loaded))
            .map_err(|_| "Registry::init appelé deux fois".to_string())?;
        Ok(())
    }

    /// Retourne le dossier de données enregistré par [`Registry::init`].
    fn data_dir() -> Result<&'static Path, String> {
        DATA_DIR
            .get()
            .map(Path::new)
            .ok_or_else(|| "Registry::init n'a pas été appelé".to_string())
    }

    /// Retourne le verrou sur l'instance globale du registre.
    ///
    /// # Panics
    /// Si [`Registry::init`] n'a pas été appelé, ou si le mutex est empoisonné.
    pub fn get() -> MutexGuard<'static, Registry> {
        INSTANCE
            .get()
            .expect("Registry::init n'a pas été appelé")
            .lock()
            .expect("Verrou empoisonné")
    }

    /// Retourne le chemin du dernier monde ouvert.
    pub fn get_last_world(&self) -> &Path {
        Path::new(&self.last_world)
    }

    /// Définit le chemin du dernier monde ouvert.
    pub fn set_last_world(&mut self, path: &Path) {
        self.last_world = path.to_string_lossy().to_string();
    }

    /// Ajoute un monde à la liste des mondes connus.
    pub fn add_world(&mut self, entry: WorldEntry) {
        self.world_list.push(entry);
    }

    /// Retourne une copie de la liste complète des mondes enregistrés.
    pub fn list(&self) -> Vec<WorldEntry> {
        self.world_list.clone()
    }
}
