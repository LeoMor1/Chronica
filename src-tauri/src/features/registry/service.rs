use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, OnceLock},
};

use serde::{Deserialize, Serialize};

use crate::features::world::entry::WorldEntry;

#[derive(Serialize, Deserialize)]
pub struct Registry {
    world_list: Vec<WorldEntry>,
    last_world: String,
}

static INSTANCE: OnceLock<Mutex<Registry>> = OnceLock::new();

impl Registry {
    fn empty() -> Registry {
        Registry {
            world_list: Vec::new(),
            last_world: String::new(),
        }
    }

    fn file_path(path: &Path) -> PathBuf {
        path.join("registry.json")
    }

    fn load(path: &Path) -> Result<Self, String> {
        let file = Registry::file_path(path);
        if !file.exists() {
            return Err(format!("Le fichier n'existe pas: {}", file.display()));
        }
        let json = fs::read_to_string(file).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let file = Registry::file_path(path);
        let f = File::create(&file).map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(&f, self).map_err(|e| e.to_string())
    }

    pub fn init(path: &Path) -> Result<(), String> {
        let file = Registry::file_path(path);
        if !file.exists() {
            if let Some(parent) = file.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            Registry::empty().save(path)?;
        }
        let loaded = Registry::load(path)?;
        INSTANCE
            .set(Mutex::new(loaded))
            .map_err(|_| "Registry::init appelé deux fois".to_string())?;
        Ok(())
    }

    pub fn get() -> MutexGuard<'static, Registry> {
        INSTANCE
            .get()
            .expect("Registry::init n'a pas été appelé")
            .lock()
            .expect("Verrou empoisonné")
    }

    pub fn get_last_world(&self) -> &Path {
        Path::new(&self.last_world)
    }

    pub fn set_last_world(&mut self, path: &Path) {
        self.last_world = path.to_string_lossy().to_string();
    }

    pub fn add_world(&mut self, entry: WorldEntry) {
        self.world_list.push(entry);
    }

    pub fn list(&self) -> Vec<WorldEntry> {
        self.world_list.clone()
    }
}
