use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::utils::text::sanitize;

/// Retourne le chemin du dossier `pages/` sous `root`, en le créant si nécessaire.
fn pages_dir(root: &Path) -> Result<PathBuf, String> {
    let dir = root.join("pages");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// Écrit le contenu `contents` dans le fichier `<slug>.md` correspondant au `title`.
pub fn save_page(root: &Path, title: &str, contents: &str) -> Result<(), String> {
    let path = pages_dir(root)?.join(format!("{}.md", sanitize(title)));
    fs::write(path, contents).map_err(|e| e.to_string())
}

/// Lit et retourne le contenu du fichier `<title>.md`.
pub fn load_page(root: &Path, title: &str) -> Result<String, String> {
    let path = pages_dir(root)?.join(format!("{}.md", title));
    fs::read_to_string(path).map_err(|e| e.to_string())
}

/// Liste les noms de toutes les pages (fichiers `.md` dans `pages/`), triés, sans extension.
pub fn list_pages(root: &Path) -> Result<Vec<String>, String> {
    let dir = pages_dir(root)?;
    let mut names = Vec::new();

    for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let name = entry
            .map_err(|e| e.to_string())?
            .file_name()
            .to_string_lossy()
            .to_string();
        if let Some(stripped) = name.strip_suffix(".md") {
            names.push(stripped.to_string());
        }
    }
    names.sort();
    Ok(names)
}
