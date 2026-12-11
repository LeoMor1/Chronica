use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex, MutexGuard, OnceLock},
    vec,
};

use crate::services::world::world_registry::{self, WorldRegistry};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Registry {
    world_list: Vec<WorldRegistry>,
    last_world: String,
}

static INSTANCE: OnceLock<Mutex<Registry>> = OnceLock::new();

impl Registry {
    fn empty() -> Registry {
        Registry {
            world_list: Vec::new(),
            last_world: "".to_string(),
        }
    }

    fn get_file(path: &Path) -> PathBuf {
        path.join("registry.json")
    }

    fn load(path: &Path) -> Result<Self, String> {
        let dir = Registry::get_file(path);
        if !dir.exists() {
            return Err(format!("Le dossier n'existe pas: {}", dir.display()));
        }
        let json = fs::read_to_string(dir).map_err(|e| e.to_string())?;
        let registry: Self = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        Ok(registry)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let dir = Registry::get_file(path);
        let file = File::create(&dir).map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(&file, self).map_err(|e| e.to_string())
    }

    pub fn init(path: &Path) -> Result<(), String> {
        let dir = Registry::get_file(path);
        if !dir.exists() {
            if let Some(parent) = dir.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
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

    pub fn set_last_wordl(&mut self, path: &Path) {
        self.last_world = path.to_string_lossy().to_string();
    }

    pub fn add_world_registry(&mut self, world_registry: WorldRegistry) {
        self.world_list.push(world_registry.clone());
    }

    pub fn list(&self) -> Vec<WorldRegistry> {
        self.world_list.clone()
    }
}
